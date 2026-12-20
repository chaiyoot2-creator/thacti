package app.thacti.android.ai

import app.thacti.android.storage.ThaiParticleProfile
import app.thacti.android.storage.ThaiRegisterPreset
import kotlinx.coroutines.test.runTest
import okhttp3.OkHttpClient
import okhttp3.mockwebserver.MockResponse
import okhttp3.mockwebserver.MockWebServer
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ThaiPromptEngineAndRouterTest {
    @Test
    fun matchesWindowsPhase1ThaiEnRoutingAndPromptContracts() {
        assertEquals(
            TranslateDirection.THAI_TO_ENGLISH,
            ThaiPromptEngine.resolveAutoTranslateDirection("ช่วย deploy production เย็นนี้"),
        )
        assertEquals(
            TranslateDirection.ENGLISH_TO_THAI,
            ThaiPromptEngine.resolveAutoTranslateDirection("Please review the PR before merge"),
        )

        val terms = (1..60).map { "Term$it" }
        val prompt = ThaiPromptEngine.buildSystemPrompt(
            mode = TransformMode.TinglishDictation,
            inputText = "ทดสอบ",
            particle = ThaiParticleProfile.KA,
            defaultRegister = ThaiRegisterPreset.POLITE,
            keepEnglishTerms = true,
            glossaryTerms = terms,
        )
        assertTrue(prompt.contains("ใช้ 'คะ'"))
        assertTrue(prompt.contains("ใช้ 'ค่ะ'"))
        assertTrue(prompt.contains("Tinglish Rule"))
        assertTrue(prompt.contains("Term50"))
        assertFalse(prompt.contains("Term51"))

        assertEquals(
            "ช่วย deploy เย็นนี้ครับ",
            ThaiPromptEngine.cleanLlmOutput("นี่คือข้อความที่ปรับปรุงแล้ว:\n\"ช่วย deploy เย็นนี้ครับ\""),
        )

        val thToZh = ThaiPromptEngine.buildSystemPrompt(
            mode = TransformMode.Translate("th_zh_cn"),
            inputText = "สวัสดีครับ ขอใบเสนอราคา",
            particle = ThaiParticleProfile.KRAB,
            defaultRegister = ThaiRegisterPreset.POLITE,
            keepEnglishTerms = true,
            glossaryTerms = emptyList(),
        )
        assertTrue(thToZh.contains("简体中文"))

        val zhToTh = ThaiPromptEngine.buildSystemPrompt(
            mode = TransformMode.Translate("th_zh_cn"),
            inputText = "你好，请发报价单",
            particle = ThaiParticleProfile.KRAB,
            defaultRegister = ThaiRegisterPreset.POLITE,
            keepEnglishTerms = true,
            glossaryTerms = emptyList(),
        )
        assertTrue(zhToTh.contains("แปลข้อความต้นฉบับเป็นภาษาไทย"))

        val customFr = ThaiPromptEngine.buildSystemPrompt(
            mode = TransformMode.Translate("any_to_target", "ภาษาฝรั่งเศส"),
            inputText = "ขอบคุณครับ",
            particle = ThaiParticleProfile.KRAB,
            defaultRegister = ThaiRegisterPreset.POLITE,
            keepEnglishTerms = true,
            glossaryTerms = emptyList(),
        )
        assertTrue(customFr.contains("ภาษาฝรั่งเศส"))
    }

    @Test
    fun transcribesViaGroqAndPolishesViaDeepSeekMockServer() = runTest {
        val server = MockWebServer()
        server.start()
        try {
            server.enqueue(
                MockResponse()
                    .setResponseCode(200)
                    .setBody("""{"text":"  เอ่อ ช่วย deploy production เย็นนี้  "}"""),
            )
            server.enqueue(
                MockResponse()
                    .setResponseCode(200)
                    .setBody("""{"choices":[{"message":{"content":"\"ช่วย deploy production เย็นนี้ครับ\""}}]}"""),
            )

            val http = OkHttpClient()
            val baseUrl = server.url("/v1").toString()
            val groq = GroqSttClient(http, baseUrl)
            val deepSeek = DeepSeekLlmClient(http, baseUrl)

            val sttRes = groq.transcribe("gsk_test", byteArrayOf(1, 2, 3, 4))
            assertTrue(sttRes.isSuccess)
            assertEquals("เอ่อ ช่วย deploy production เย็นนี้", sttRes.getOrThrow())

            val llmRes = deepSeek.transform(
                apiKey = "sk-test",
                inputText = sttRes.getOrThrow(),
                mode = TransformMode.TinglishDictation,
            )
            assertTrue(llmRes.isSuccess)
            assertEquals("ช่วย deploy production เย็นนี้ครับ", llmRes.getOrThrow())
        } finally {
            server.shutdown()
        }
    }
}
