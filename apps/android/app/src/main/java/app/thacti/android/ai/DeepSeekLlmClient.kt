package app.thacti.android.ai

import app.thacti.android.storage.ThaiParticleProfile
import app.thacti.android.storage.ThaiRegisterPreset
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.IOException

@Serializable
private data class ChatMessageDto(val role: String, val content: String)

@Serializable
private data class ChatRequestDto(
    val model: String,
    val temperature: Float,
    @SerialName("max_tokens") val maxTokens: Int,
    val messages: List<ChatMessageDto>,
)

@Serializable
private data class ChatResponseDto(val choices: List<ChatChoiceDto> = emptyList())

@Serializable
private data class ChatChoiceDto(val message: ChatChoiceMessageDto? = null)

@Serializable
private data class ChatChoiceMessageDto(val content: String? = null)

class DeepSeekLlmClient(
    private val http: OkHttpClient,
    private val baseUrl: String = DEFAULT_DEEPSEEK_BASE_URL,
) {
    private val json = Json { ignoreUnknownKeys = true }

    suspend fun transform(
        apiKey: String,
        inputText: String,
        mode: TransformMode,
        model: String = "deepseek-chat",
        particle: ThaiParticleProfile = ThaiParticleProfile.KRAB,
        defaultRegister: ThaiRegisterPreset = ThaiRegisterPreset.POLITE,
        keepEnglishTerms: Boolean = true,
        glossaryTerms: List<String> = emptyList(),
    ): Result<String> = withContext(Dispatchers.IO) {
        runCatching {
            val sysPrompt = ThaiPromptEngine.buildSystemPrompt(
                mode = mode,
                inputText = inputText,
                particle = particle,
                defaultRegister = defaultRegister,
                keepEnglishTerms = keepEnglishTerms,
                glossaryTerms = glossaryTerms,
            )
            val payload = ChatRequestDto(
                model = model,
                temperature = 0.15f,
                maxTokens = 2048,
                messages = listOf(
                    ChatMessageDto("system", sysPrompt),
                    ChatMessageDto("user", inputText),
                ),
            )
            val bodyJson = json.encodeToString(payload)
            val req = Request.Builder()
                .url("${baseUrl.trimEnd('/')}/chat/completions")
                .header("Authorization", "Bearer ${apiKey.trim()}")
                .post(bodyJson.toRequestBody("application/json; charset=utf-8".toMediaType()))
                .build()

            http.newCall(req).execute().use { resp ->
                val rawBody = resp.body?.string().orEmpty()
                if (!resp.isSuccessful) {
                    throw IOException("DeepSeek HTTP ${resp.code}: ${rawBody.take(200)}")
                }
                val parsed = json.decodeFromString<ChatResponseDto>(rawBody)
                val content = parsed.choices.firstOrNull()?.message?.content
                    ?: throw IOException("Empty choices from DeepSeek")
                ThaiPromptEngine.cleanLlmOutput(content)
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
        const val DEFAULT_DEEPSEEK_BASE_URL = "https://api.deepseek.com/v1"
    }
}
