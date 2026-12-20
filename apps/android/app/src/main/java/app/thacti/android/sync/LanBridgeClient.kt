package app.thacti.android.sync

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import java.security.KeyPair
import java.security.MessageDigest
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import java.util.Base64
import java.util.concurrent.TimeUnit
import javax.net.ssl.SSLContext
import javax.net.ssl.X509TrustManager

@Serializable
data class PairingPayloadDto(
    val v: Int = 1,
    val deviceId: String,
    val deviceName: String,
    val lanIp: String,
    val tailscaleIp: String? = null,
    val port: Int,
    val tlsCertSha256: String,
    val pubKeySpkiB64: String,
    val pairingToken: String,
    val expiresAt: Long,
)

@Serializable
data class SyncedPromptDto(
    val id: String,
    val title: String,
    val instruction: String,
)

@Serializable
private data class PairHelloWire(
    val type: String = "pair_hello",
    @SerialName("device_id") val deviceId: String,
    @SerialName("device_name") val deviceName: String,
    @SerialName("pub_key_spki_b64") val pubKeySpkiB64: String,
    @SerialName("pairing_token") val pairingToken: String,
)

@Serializable
private data class SealedWire(
    val type: String = "sealed",
    val envelope: SealedEnvelopeDto,
)

@Serializable
private data class PhoneMicBody(
    val kind: String = "phone_mic_text",
    @SerialName("raw_text") val rawText: String,
    @SerialName("final_text") val finalText: String,
    @SerialName("latency_ms") val latencyMs: Long,
)

@Serializable
private data class ClipboardBody(
    val kind: String = "clipboard_sync",
    val text: String,
)

@Serializable
private data class IncomingWireEnvelope(
    val type: String = "",
    val ok: Boolean = false,
    val message: String = "",
    val envelope: SealedEnvelopeDto? = null,
)

@Serializable
private data class IncomingBridgeMessage(
    val kind: String = "",
    val text: String = "",
    val prompts: List<SyncedPromptDto> = emptyList(),
)

data class BridgeConnectionState(
    val connected: Boolean = false,
    val pcName: String? = null,
    val statusText: String = "ยังไม่เชื่อมต่อ PC",
    val syncedPrompts: List<SyncedPromptDto> = emptyList(),
    val lastClipboardFromPc: String? = null,
)

class LanBridgeClient(
    private val myDeviceId: String,
    private val myDeviceName: String,
    private val myKeyPair: KeyPair,
) {
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }
    private val _state = MutableStateFlow(BridgeConnectionState())
    val state: StateFlow<BridgeConnectionState> = _state

    private var activeSocket: WebSocket? = null
    private var sharedAesKey: ByteArray? = null

    fun connectWithPairingUri(uri: String): Result<Unit> = runCatching {
        val payload = parsePairingUri(uri)
        val peerPub = ThactiE2eeCrypto.decodePublicSpkiB64(payload.pubKeySpkiB64)
        sharedAesKey = ThactiE2eeCrypto.deriveSharedAesKey(myKeyPair.private, peerPub)

        val pinnedClient = buildPinnedOkHttp(payload.tlsCertSha256)
        val targetHost = payload.lanIp.ifBlank { payload.tailscaleIp.orEmpty() }
        val wsUrl = "wss://$targetHost:${payload.port}/ws"

        disconnect()
        _state.value = _state.value.copy(
            connected = false,
            pcName = payload.deviceName,
            statusText = "กำลังเชื่อมต่อ $wsUrl ...",
        )

        val req = Request.Builder().url(wsUrl).build()
        activeSocket = pinnedClient.newWebSocket(
            req,
            object : WebSocketListener() {
                override fun onOpen(webSocket: WebSocket, response: Response) {
                    val hello = PairHelloWire(
                        deviceId = myDeviceId,
                        deviceName = myDeviceName,
                        pubKeySpkiB64 = ThactiE2eeCrypto.encodePublicSpkiB64(myKeyPair.public),
                        pairingToken = payload.pairingToken,
                    )
                    webSocket.send(json.encodeToString(hello))
                }

                override fun onMessage(webSocket: WebSocket, text: String) {
                    val incoming = runCatching {
                        json.decodeFromString<IncomingWireEnvelope>(text)
                    }.getOrNull() ?: return

                    when (incoming.type) {
                        "pair_ack" -> {
                            _state.value = _state.value.copy(
                                connected = incoming.ok,
                                statusText = if (incoming.ok) {
                                    "เชื่อมต่อ E2EE กับ ${payload.deviceName} แล้ว"
                                } else {
                                    "จับคู่ไม่สำเร็จ: ${incoming.message}"
                                },
                            )
                        }
                        "sealed" -> {
                            val env = incoming.envelope ?: return
                            val key = sharedAesKey ?: return
                            val plain = runCatching {
                                ThactiE2eeCrypto.openEnvelope(key, env)
                            }.getOrNull() ?: return
                            val msg = runCatching {
                                json.decodeFromString<IncomingBridgeMessage>(String(plain, Charsets.UTF_8))
                            }.getOrNull() ?: return

                            when (msg.kind) {
                                "prompts_sync" -> {
                                    _state.value = _state.value.copy(
                                        syncedPrompts = msg.prompts,
                                        statusText = "ซิงก์ ${msg.prompts.size} Prompts จาก PC แล้ว",
                                    )
                                }
                                "clipboard_sync" -> {
                                    _state.value = _state.value.copy(
                                        lastClipboardFromPc = msg.text,
                                        statusText = "รับ Clipboard จาก PC แล้ว",
                                    )
                                }
                            }
                        }
                    }
                }

                override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                    _state.value = _state.value.copy(
                        connected = false,
                        statusText = "ขาดการเชื่อมต่อ: ${t.message ?: "Network error"}",
                    )
                }

                override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                    _state.value = _state.value.copy(
                        connected = false,
                        statusText = "ตัดการเชื่อมต่อจาก PC แล้ว",
                    )
                }
            },
        )
    }

    fun sendPhoneMicText(rawText: String, finalText: String, latencyMs: Long): Boolean {
        val key = sharedAesKey ?: return false
        val ws = activeSocket ?: return false
        val plain = json.encodeToString(PhoneMicBody(rawText = rawText, finalText = finalText, latencyMs = latencyMs))
        val env = ThactiE2eeCrypto.sealPayload(key, myDeviceId, plain.toByteArray(Charsets.UTF_8))
        return ws.send(json.encodeToString(SealedWire(envelope = env)))
    }

    fun sendClipboardToPc(text: String): Boolean {
        val key = sharedAesKey ?: return false
        val ws = activeSocket ?: return false
        val plain = json.encodeToString(ClipboardBody(text = text))
        val env = ThactiE2eeCrypto.sealPayload(key, myDeviceId, plain.toByteArray(Charsets.UTF_8))
        return ws.send(json.encodeToString(SealedWire(envelope = env)))
    }

    fun disconnect() {
        activeSocket?.close(1000, "client disconnect")
        activeSocket = null
    }

    companion object {
        private val parserJson = Json { ignoreUnknownKeys = true }

        fun parsePairingUri(uri: String): PairingPayloadDto {
            val trimmed = uri.trim()
            require(trimmed.startsWith("thacti://pair?d=")) {
                "รูปแบบรหัสจับคู่ไม่ถูกต้อง (ต้องขึ้นต้นด้วย thacti://pair?d=)"
            }
            val encoded = trimmed.removePrefix("thacti://pair?d=")
            val decoded = Base64.getUrlDecoder().decode(encoded)
            return parserJson.decodeFromString<PairingPayloadDto>(String(decoded, Charsets.UTF_8))
        }

        private fun buildPinnedOkHttp(expectedCertSha256Hex: String): OkHttpClient {
            val expected = expectedCertSha256Hex.trim().lowercase()
            val trustManager = object : X509TrustManager {
                override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) = Unit
                override fun getAcceptedIssuers(): Array<X509Certificate> = emptyArray()
                override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
                    val leaf = chain?.firstOrNull()
                        ?: throw CertificateException("No server certificate")
                    val digest = MessageDigest.getInstance("SHA-256").digest(leaf.encoded)
                    val hex = digest.joinToString("") { "%02x".format(it) }
                    if (hex != expected) {
                        throw CertificateException("TLS certificate pin mismatch")
                    }
                }
            }
            val ssl = SSLContext.getInstance("TLS").apply {
                init(null, arrayOf(trustManager), null)
            }
            return OkHttpClient.Builder()
                .sslSocketFactory(ssl.socketFactory, trustManager)
                .hostnameVerifier { _, _ -> true } // Verified strictly by SHA-256 leaf cert pin
                .connectTimeout(6, TimeUnit.SECONDS)
                .readTimeout(0, TimeUnit.SECONDS)
                .build()
        }
    }
}
