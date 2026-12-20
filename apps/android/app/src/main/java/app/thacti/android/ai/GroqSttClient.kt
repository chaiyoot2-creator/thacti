package app.thacti.android.ai

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.IOException

@Serializable
private data class WhisperJsonResponse(val text: String = "")

class GroqSttClient(
    private val http: OkHttpClient,
    private val baseUrl: String = DEFAULT_GROQ_BASE_URL,
) {
    private val json = Json { ignoreUnknownKeys = true }

    suspend fun transcribe(
        apiKey: String,
        wavBytes: ByteArray,
        model: String = "whisper-large-v3-turbo",
        promptHint: String? = null,
    ): Result<String> = withContext(Dispatchers.IO) {
        runCatching {
            val multipart = MultipartBody.Builder()
                .setType(MultipartBody.FORM)
                .addFormDataPart(
                    "file",
                    "audio.wav",
                    wavBytes.toRequestBody("audio/wav".toMediaType()),
                )
                .addFormDataPart("model", model)
                .addFormDataPart("response_format", "json")
                .addFormDataPart("temperature", "0")
                .apply {
                    if (!promptHint.isNullOrBlank()) {
                        addFormDataPart("prompt", promptHint)
                    }
                }
                .build()

            val req = Request.Builder()
                .url("${baseUrl.trimEnd('/')}/audio/transcriptions")
                .header("Authorization", "Bearer ${apiKey.trim()}")
                .post(multipart)
                .build()

            http.newCall(req).execute().use { resp ->
                val body = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) {
                    throw IOException("Groq HTTP ${resp.code}: ${body.take(200)}")
                }
                json.decodeFromString<WhisperJsonResponse>(body).text.trim()
            }
        }
    }

    suspend fun testConnection(apiKey: String): Result<Long> = withContext(Dispatchers.IO) {
        runCatching {
            val started = System.currentTimeMillis()
            val req = Request.Builder()
                .url("${baseUrl.trimEnd('/')}/models")
                .header("Authorization", "Bearer ${apiKey.trim()}")
                .get()
                .build()
            http.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) {
                    throw IOException("HTTP ${resp.code}")
                }
                System.currentTimeMillis() - started
            }
        }
    }

    companion object {
        const val DEFAULT_GROQ_BASE_URL = "https://api.groq.com/openai/v1"
    }
}
