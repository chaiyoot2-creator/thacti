use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use futures_util::{SinkExt, StreamExt};
use rcgen::{CertificateParams, KeyPair, SanType};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;

use crate::crypto::{
    derive_shared_aes_key, open_sealed_envelope, parse_peer_public_spki_b64, random_token_hex,
    seal_json_payload, sha256_hex, DeviceIdentity,
};
use crate::protocol::{BridgeMessage, PairingPayload, PairingQrBundle, WireFrame};

pub const DEFAULT_BRIDGE_PORT: u16 = 47821;

#[derive(Debug, Clone)]
pub enum BridgeIncomingEvent {
    PeerPaired {
        device_id: String,
        device_name: String,
        pub_key_spki_b64: String,
    },
    PhoneMicText {
        sender_device_id: String,
        raw_text: String,
        final_text: String,
        latency_ms: u64,
    },
    ClipboardReceived {
        sender_device_id: String,
        text: String,
    },
}

struct ActivePairingToken {
    token: String,
    expires_at: i64,
}

pub struct PeerRecord {
    pub device_id: String,
    pub pub_key_spki_b64: String,
}

pub struct LanBridgeServer {
    device_id: String,
    device_name: String,
    identity: Arc<DeviceIdentity>,
    port: u16,
    tls_cert_sha256: String,
    lan_ip: String,
    tailscale_ip: Option<String>,
    pairing_token: Mutex<Option<ActivePairingToken>>,
    trusted_peers: Arc<Mutex<HashMap<String, String>>>,
    connected_txs: Arc<Mutex<HashMap<String, mpsc::UnboundedSender<String>>>>,
}

impl LanBridgeServer {
    pub fn start(
        device_id: String,
        device_name: String,
        identity: Arc<DeviceIdentity>,
        port: u16,
        initial_peers: Vec<PeerRecord>,
        incoming_tx: mpsc::UnboundedSender<BridgeIncomingEvent>,
    ) -> Result<Arc<Self>, String> {
        let lan_ip = detect_primary_lan_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        let tailscale_ip = detect_tailscale_ip();

        let (tls_acceptor, cert_sha256) = build_pinned_tls_acceptor(&lan_ip, tailscale_ip.as_deref())?;

        let mut peer_map = HashMap::new();
        for p in initial_peers {
            peer_map.insert(p.device_id, p.pub_key_spki_b64);
        }

        let server = Arc::new(Self {
            device_id,
            device_name,
            identity,
            port,
            tls_cert_sha256: cert_sha256,
            lan_ip,
            tailscale_ip,
            pairing_token: Mutex::new(None),
            trusted_peers: Arc::new(Mutex::new(peer_map)),
            connected_txs: Arc::new(Mutex::new(HashMap::new())),
        });

        let srv_clone = Arc::clone(&server);
        tokio::spawn(async move {
            let bind_addr = format!("0.0.0.0:{}", srv_clone.port);
            let listener = match TcpListener::bind(&bind_addr).await {
                Ok(l) => l,
                Err(err) => {
                    tracing::error!("Failed to bind Thacti LAN bridge on {}: {}", bind_addr, err);
                    return;
                }
            };
            tracing::info!(
                "Thacti Serverless E2EE Bridge listening on wss://{}:{} (TLS SHA256={}...)",
                srv_clone.lan_ip,
                srv_clone.port,
                &srv_clone.tls_cert_sha256[..12]
            );

            loop {
                let Ok((tcp, peer_addr)) = listener.accept().await else {
                    continue;
                };
                let acceptor = tls_acceptor.clone();
                let srv = Arc::clone(&srv_clone);
                let tx_in = incoming_tx.clone();
                tokio::spawn(async move {
                    let Ok(tls_stream) = acceptor.accept(tcp).await else {
                        tracing::debug!("TLS handshake rejected from {}", peer_addr);
                        return;
                    };
                    let Ok(ws) = accept_async(tls_stream).await else {
                        return;
                    };
                    srv.handle_ws_connection(ws, tx_in).await;
                });
            }
        });

        Ok(server)
    }

    pub fn create_pairing_qr(&self) -> Result<PairingQrBundle, String> {
        let token = random_token_hex(16);
        let expires_at = unix_now() + 120; // 2-minute TTL
        if let Ok(mut guard) = self.pairing_token.lock() {
            *guard = Some(ActivePairingToken {
                token: token.clone(),
                expires_at,
            });
        }

        let payload = PairingPayload {
            v: 1,
            device_id: self.device_id.clone(),
            device_name: self.device_name.clone(),
            lan_ip: self.lan_ip.clone(),
            tailscale_ip: self.tailscale_ip.clone(),
            port: self.port,
            tls_cert_sha256: self.tls_cert_sha256.clone(),
            pub_key_spki_b64: self
                .identity
                .public_spki_b64()
                .map_err(|e| e.to_string())?,
            pairing_token: token,
            expires_at,
        };
        payload.to_qr_bundle()
    }

    pub fn revoke_peer(&self, device_id: &str) {
        if let Ok(mut peers) = self.trusted_peers.lock() {
            peers.remove(device_id);
        }
        if let Ok(mut conns) = self.connected_txs.lock() {
            conns.remove(device_id);
        }
    }

    pub fn broadcast_to_peers(&self, message: &BridgeMessage) -> usize {
        let Ok(plain) = serde_json::to_vec(message) else {
            return 0;
        };
        let peers_snapshot: Vec<(String, String)> = self
            .trusted_peers
            .lock()
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();

        let conns_snapshot: HashMap<String, mpsc::UnboundedSender<String>> = self
            .connected_txs
            .lock()
            .map(|m| m.clone())
            .unwrap_or_default();

        let mut sent = 0usize;
        for (peer_id, peer_spki) in peers_snapshot {
            let Some(tx) = conns_snapshot.get(&peer_id) else {
                continue;
            };
            let Ok(peer_pub) = parse_peer_public_spki_b64(&peer_spki) else {
                continue;
            };
            let Ok(aes_key) = derive_shared_aes_key(&self.identity.secret, &peer_pub) else {
                continue;
            };
            let Ok(envelope) = seal_json_payload(&aes_key, &self.device_id, &plain) else {
                continue;
            };
            if let Ok(wire) = serde_json::to_string(&WireFrame::Sealed { envelope })
                && tx.send(wire).is_ok()
            {
                sent += 1;
            }
        }
        sent
    }

    pub fn connected_device_ids(&self) -> Vec<String> {
        self.connected_txs
            .lock()
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default()
    }

    async fn handle_ws_connection<S>(
        &self,
        ws: tokio_tungstenite::WebSocketStream<S>,
        incoming_tx: mpsc::UnboundedSender<BridgeIncomingEvent>,
    ) where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
    {
        let (mut sink, mut stream) = ws.split();
        let (out_tx, mut out_rx) = mpsc::unbounded_channel::<String>();

        let write_task = tokio::spawn(async move {
            while let Some(text) = out_rx.recv().await {
                if sink.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        });

        let mut authenticated_peer: Option<String> = None;

        while let Some(Ok(msg)) = stream.next().await {
            let Message::Text(text) = msg else {
                continue;
            };
            let Ok(frame) = serde_json::from_str::<WireFrame>(&text) else {
                continue;
            };

            match frame {
                WireFrame::PairHello {
                    device_id,
                    device_name,
                    pub_key_spki_b64,
                    pairing_token,
                } => {
                    let already_trusted = self
                        .trusted_peers
                        .lock()
                        .map(|m| m.get(&device_id) == Some(&pub_key_spki_b64))
                        .unwrap_or(false);

                    let token_valid = if already_trusted {
                        true
                    } else {
                        self.consume_pairing_token(&pairing_token)
                    };

                    if token_valid && parse_peer_public_spki_b64(&pub_key_spki_b64).is_ok() {
                        if let Ok(mut peers) = self.trusted_peers.lock() {
                            peers.insert(device_id.clone(), pub_key_spki_b64.clone());
                        }
                        if let Ok(mut conns) = self.connected_txs.lock() {
                            conns.insert(device_id.clone(), out_tx.clone());
                        }
                        authenticated_peer = Some(device_id.clone());

                        let _ = incoming_tx.send(BridgeIncomingEvent::PeerPaired {
                            device_id,
                            device_name,
                            pub_key_spki_b64,
                        });
                        if let Ok(ack) = serde_json::to_string(&WireFrame::PairAck {
                            ok: true,
                            device_id: self.device_id.clone(),
                            device_name: self.device_name.clone(),
                            message: "จับคู่ E2EE สำเร็จ".to_string(),
                        }) {
                            let _ = out_tx.send(ack);
                        }
                    } else if let Ok(ack) = serde_json::to_string(&WireFrame::PairAck {
                        ok: false,
                        device_id: self.device_id.clone(),
                        device_name: self.device_name.clone(),
                        message: "Pairing Token ไม่ถูกต้องหรือหมดอายุ".to_string(),
                    }) {
                        let _ = out_tx.send(ack);
                    }
                }
                WireFrame::Sealed { envelope } => {
                    let peer_id = envelope.sender_device_id.clone();
                    let peer_spki = self
                        .trusted_peers
                        .lock()
                        .ok()
                        .and_then(|m| m.get(&peer_id).cloned());
                    let Some(spki) = peer_spki else {
                        continue;
                    };
                    let Ok(peer_pub) = parse_peer_public_spki_b64(&spki) else {
                        continue;
                    };
                    let Ok(aes_key) = derive_shared_aes_key(&self.identity.secret, &peer_pub)
                    else {
                        continue;
                    };
                    let Ok(plain) = open_sealed_envelope(&aes_key, &envelope) else {
                        tracing::warn!("Rejected tampered E2EE packet from {}", peer_id);
                        continue;
                    };
                    if let Ok(mut conns) = self.connected_txs.lock() {
                        conns.insert(peer_id.clone(), out_tx.clone());
                    }
                    authenticated_peer = Some(peer_id.clone());

                    if let Ok(bridge_msg) = serde_json::from_slice::<BridgeMessage>(&plain) {
                        match bridge_msg {
                            BridgeMessage::PhoneMicText {
                                raw_text,
                                final_text,
                                latency_ms,
                            } => {
                                let _ = incoming_tx.send(BridgeIncomingEvent::PhoneMicText {
                                    sender_device_id: peer_id,
                                    raw_text,
                                    final_text,
                                    latency_ms,
                                });
                            }
                            BridgeMessage::ClipboardSync { text } => {
                                let _ = incoming_tx.send(BridgeIncomingEvent::ClipboardReceived {
                                    sender_device_id: peer_id,
                                    text,
                                });
                            }
                            _ => {}
                        }
                    }
                }
                WireFrame::PairAck { .. } => {}
            }
        }

        if let Some(peer_id) = authenticated_peer
            && let Ok(mut conns) = self.connected_txs.lock()
        {
            conns.remove(&peer_id);
        }
        write_task.abort();
    }

    fn consume_pairing_token(&self, token: &str) -> bool {
        let Ok(mut guard) = self.pairing_token.lock() else {
            return false;
        };
        if let Some(active) = guard.as_ref()
            && active.token == token
            && unix_now() <= active.expires_at
        {
            *guard = None;
            return true;
        }
        false
    }
}

fn build_pinned_tls_acceptor(
    lan_ip: &str,
    tailscale_ip: Option<&str>,
) -> Result<(TlsAcceptor, String), String> {
    let mut params = CertificateParams::new(vec!["thacti.local".to_string()])
        .map_err(|e| e.to_string())?;
    if let Ok(ip) = lan_ip.parse::<IpAddr>() {
        params.subject_alt_names.push(SanType::IpAddress(ip));
    }
    if let Some(ts) = tailscale_ip
        && let Ok(ip) = ts.parse::<IpAddr>()
    {
        params.subject_alt_names.push(SanType::IpAddress(ip));
    }
    params
        .subject_alt_names
        .push(SanType::IpAddress(IpAddr::V4(Ipv4Addr::LOCALHOST)));

    let key_pair = KeyPair::generate().map_err(|e| e.to_string())?;
    let cert = params.self_signed(&key_pair).map_err(|e| e.to_string())?;
    let cert_der_bytes = cert.der().to_vec();
    let cert_sha256 = sha256_hex(&cert_der_bytes);

    let certs = vec![CertificateDer::from(cert_der_bytes)];
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));

    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| e.to_string())?;

    Ok((TlsAcceptor::from(Arc::new(config)), cert_sha256))
}

fn detect_primary_lan_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(v4) if !v4.is_loopback() => Some(v4.to_string()),
        _ => None,
    }
}

fn detect_tailscale_ip() -> Option<String> {
    // Check if primary or Tailscale CGNAT (100.64.0.0/10) is bound via UDP route probe to Tailscale MagicDNS
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("100.100.100.100:53").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            if octets[0] == 100 && (64..=127).contains(&octets[1]) {
                Some(v4.to_string())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .unwrap_or(0)
}
