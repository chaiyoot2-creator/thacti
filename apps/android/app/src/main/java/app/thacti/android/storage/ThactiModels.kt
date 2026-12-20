package app.thacti.android.storage

import kotlinx.serialization.Serializable

@Serializable
enum class ThaiParticleProfile { KRAB, KA, NONE }

@Serializable
enum class ThaiRegisterPreset { CASUAL, POLITE, FORMAL, CONCISE }

@Serializable
data class AppSettings(
    val sttProvider: String = "groq",
    val sttModel: String = "whisper-large-v3-turbo",
    val llmProvider: String = "deepseek",
    val llmModel: String = "deepseek-chat",
    val thaiParticle: ThaiParticleProfile = ThaiParticleProfile.KRAB,
    val defaultRegister: ThaiRegisterPreset = ThaiRegisterPreset.POLITE,
    val keepEnglishTerms: Boolean = true,
    val bubbleEnabled: Boolean = true,
    val translationPair: String = "th_en",
    val customTargetLanguage: String = "จีนตัวย่อ (Simplified Chinese)",
)

data class ConfiguredProvider(
    val providerId: String,
    val keyHint: String,
    val updatedAt: Long,
)
