mod commands;
mod orchestrator;
mod tray;
mod windows;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use audio_capture::{PrewarmedRecorder, RecoveryBuffer};
use config_secrets::{ConfigStore, VoiceHistoryEntry};
use directories::BaseDirs;
use secrecy::{ExposeSecret, SecretString};
use sync_bridge::{
    BridgeIncomingEvent, DeviceIdentity, LanBridgeServer, PeerRecord, DEFAULT_BRIDGE_PORT,
};
use tauri::{Emitter, WindowEvent};
use tokio::sync::mpsc;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;
use win_input_bridge::{
    capture_foreground_context, copy_text_to_clipboard, evaluate_privacy_guard, inject_text_safe,
    GlobalHotkeyHook,
};

use crate::commands::AppState;
use crate::orchestrator::{
    spawn_orchestrator, OrchestratorContext, PillPayload, StateChangedPayload, EVENT_PILL_PAYLOAD,
    EVENT_STATE_CHANGED,
};

fn resolve_db_path() -> PathBuf {
    if let Some(base_dirs) = BaseDirs::new() {
        base_dirs.data_local_dir().join("Thacti").join("thacti.db")
    } else {
        PathBuf::from("thacti.db")
    }
}

fn load_or_create_device_identity(store: &ConfigStore) -> (String, Arc<DeviceIdentity>) {
    let device_id = store
        .get_api_key("thacti_device_id")
        .ok()
        .flatten()
        .map(|s| s.expose_secret().to_string())
        .unwrap_or_else(|| {
            let fresh = format!("win-{}", Uuid::now_v7());
            let _ = store.save_api_key("thacti_device_id", &SecretString::from(fresh.clone()));
            fresh
        });

    let identity = store
        .get_api_key("thacti_device_p256")
        .ok()
        .flatten()
        .and_then(|s| DeviceIdentity::from_pkcs8_b64(s.expose_secret()).ok())
        .unwrap_or_else(|| {
            let fresh = DeviceIdentity::generate();
            if let Ok(pkcs8) = fresh.to_pkcs8_b64() {
                let _ = store.save_api_key("thacti_device_p256", &SecretString::from(pkcs8));
            }
            fresh
        });

    (device_id, Arc::new(identity))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(
            "info"
                .parse()
                .unwrap_or_else(|_| tracing_subscriber::filter::Directive::default()),
        ))
        .init();

    let db_path = resolve_db_path();
    let store = match ConfigStore::open(&db_path) {
        Ok(s) => Arc::new(s),
        Err(err) => {
            tracing::error!("Failed to open ConfigStore at {:?}: {}", db_path, err);
            return;
        }
    };

    let http = match reqwest::Client::builder()
        .user_agent("Thacti/0.1.0")
        .connect_timeout(Duration::from_secs(5))
        .build()
    {
        Ok(client) => client,
        Err(err) => {
            tracing::error!("Failed to build HTTP client: {}", err);
            return;
        }
    };

    let recovery = Arc::new(RecoveryBuffer::default());
    let recorder = match PrewarmedRecorder::try_new() {
        Ok(rec) => Some(Arc::new(rec)),
        Err(err) => {
            tracing::warn!("Microphone pre-warm skipped: {}", err);
            None
        }
    };

    let (hotkey_tx, hotkey_rx) = mpsc::unbounded_channel();
    let hotkey_hook = match GlobalHotkeyHook::start(hotkey_tx) {
        Ok(hook) => Some(hook),
        Err(err) => {
            tracing::error!("Failed to install Right Ctrl keyboard hook: {}", err);
            None
        }
    };

    let orch_ctx = Arc::new(OrchestratorContext {
        store: Arc::clone(&store),
        http: http.clone(),
        recorder,
        recovery: Arc::clone(&recovery),
        active_cancel: Mutex::new(None),
        active_foreground: Mutex::new(None),
    });

    let bridge_holder: Arc<Mutex<Option<Arc<LanBridgeServer>>>> = Arc::new(Mutex::new(None));

    let state = AppState {
        store: Arc::clone(&store),
        http,
        recovery: Arc::clone(&recovery),
        bridge: Arc::clone(&bridge_holder),
    };

    let store_bridge = Arc::clone(&store);
    let recovery_bridge = Arc::clone(&recovery);
    let holder_setup = Arc::clone(&bridge_holder);

    let app_result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_settings_window(app);
        }))
        .manage(state)
        .manage(hotkey_hook)
        .setup(move |app| {
            tray::setup_tray(app.handle())?;
            spawn_orchestrator(app.handle().clone(), orch_ctx, hotkey_rx);

            // Boot Serverless Pinned-TLS LAN/Tailscale E2EE Bridge inside Tauri's Tokio runtime
            let app_bridge = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let (device_id, identity) = load_or_create_device_identity(&store_bridge);
                let host_name =
                    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows PC".to_string());
                let initial_peers: Vec<PeerRecord> = store_bridge
                    .list_paired_devices()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|p| PeerRecord {
                        device_id: p.device_id,
                        pub_key_spki_b64: p.pub_key_spki_b64,
                    })
                    .collect();

                let (in_tx, mut in_rx) = mpsc::unbounded_channel();
                match LanBridgeServer::start(
                    device_id,
                    host_name,
                    identity,
                    DEFAULT_BRIDGE_PORT,
                    initial_peers,
                    in_tx,
                ) {
                    Ok(server) => {
                        if let Ok(mut guard) = holder_setup.lock() {
                            *guard = Some(server);
                        }
                        while let Some(ev) = in_rx.recv().await {
                            handle_bridge_event(
                                &app_bridge,
                                &store_bridge,
                                &recovery_bridge,
                                ev,
                            );
                        }
                    }
                    Err(err) => tracing::error!("LAN Bridge startup failed: {}", err),
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "settings"
                && let WindowEvent::CloseRequested { api, .. } = event
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::update_settings,
            commands::save_api_key,
            commands::delete_api_key,
            commands::list_configured_providers,
            commands::test_provider_connection,
            commands::list_recovery_entries,
            commands::search_voice_history,
            commands::list_glossary_terms,
            commands::upsert_glossary_term,
            commands::delete_glossary_term,
            commands::list_blocklist,
            commands::add_blocklist_entry,
            commands::toggle_blocklist_entry,
            commands::delete_blocklist_entry,
            commands::list_snippets,
            commands::upsert_snippet,
            commands::delete_snippet,
            commands::expand_and_copy_snippet,
            commands::list_custom_prompts,
            commands::upsert_custom_prompt,
            commands::delete_custom_prompt,
            commands::bridge_create_pairing_qr,
            commands::list_paired_devices,
            commands::list_connected_device_ids,
            commands::set_device_clipboard_sync,
            commands::delete_paired_device,
            commands::bridge_send_clipboard,
            commands::bridge_sync_prompts,
            commands::capture_screen_ocr_and_qr,
            commands::list_local_actions,
            commands::upsert_local_action,
            commands::delete_local_action,
            commands::run_local_webhook_action,
            commands::copy_to_clipboard,
            commands::hide_window,
            commands::pill_transform_text,
            commands::pill_insert_text,
            commands::pill_undo_last,
            commands::quick_ai_run,
            commands::quick_ai_apply,
        ])
        .run(tauri::generate_context!());

    if let Err(err) = app_result {
        tracing::error!("Thacti application error: {}", err);
    }
}

fn handle_bridge_event<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    store: &Arc<ConfigStore>,
    recovery: &Arc<RecoveryBuffer>,
    ev: BridgeIncomingEvent,
) {
    match ev {
        BridgeIncomingEvent::PeerPaired {
            device_id,
            device_name,
            pub_key_spki_b64,
        } => {
            let _ = store.upsert_paired_device(&device_id, &device_name, &pub_key_spki_b64);
            let _ = app.emit(
                EVENT_STATE_CHANGED,
                StateChangedPayload {
                    state: "idle".to_string(),
                    message: Some(format!("จับคู่มือถือ '{device_name}' แบบ E2EE สำเร็จ")),
                },
            );
        }
        BridgeIncomingEvent::PhoneMicText {
            sender_device_id: _,
            raw_text,
            final_text,
            latency_ms,
        } => {
            let fg = capture_foreground_context();
            let blocklist = store.list_blocklist().unwrap_or_default();
            let history_id = Uuid::now_v7().to_string();
            let mut injected = false;

            if evaluate_privacy_guard(&fg, &blocklist).is_ok() {
                injected = inject_text_safe(&final_text, &fg.process_name).is_ok();
            }

            recovery.push(
                history_id.clone(),
                raw_text.clone(),
                final_text.clone(),
                Some("PhoneMic".to_string()),
            );

            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
                .unwrap_or(0);
            let _ = store.insert_voice_history(&VoiceHistoryEntry {
                id: history_id.clone(),
                created_at: now,
                source_app: Some("PhoneMic".to_string()),
                stt_provider: "phone-mic".to_string(),
                llm_provider: Some("deepseek".to_string()),
                mode: "phone_mic".to_string(),
                register_preset: None,
                raw_transcript: raw_text.clone(),
                final_text: final_text.clone(),
                injected,
                latency_ms: i64::try_from(latency_ms).ok(),
            });

            windows::show_pill(app);
            let _ = app.emit(
                EVENT_PILL_PAYLOAD,
                PillPayload {
                    history_id,
                    raw_text,
                    final_text,
                    target_app: fg.process_name,
                    injected,
                    latency_ms,
                },
            );
        }
        BridgeIncomingEvent::ClipboardReceived {
            sender_device_id,
            text,
        } => {
            let allowed = store
                .list_paired_devices()
                .unwrap_or_default()
                .into_iter()
                .any(|d| d.device_id == sender_device_id && d.clipboard_sync_enabled);
            if allowed {
                let _ = copy_text_to_clipboard(&text);
                let _ = app.emit(
                    EVENT_STATE_CHANGED,
                    StateChangedPayload {
                        state: "idle".to_string(),
                        message: Some("รับ Clipboard จากมือถือผ่าน E2EE แล้ว".to_string()),
                    },
                );
            }
        }
    }
}
