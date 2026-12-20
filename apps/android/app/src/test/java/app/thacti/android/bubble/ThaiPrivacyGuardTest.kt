package app.thacti.android.bubble

import android.text.InputType
import app.thacti.android.storage.ThaiBanksSeed
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ThaiPrivacyGuardTest {
    private val guard = ThaiPrivacyGuard()

    @Test
    fun blocksAll18ThaiBanksAndPasswordManagers() {
        assertTrue(ThaiBanksSeed.BUILTIN_BLOCKED_PACKAGES.size >= 24)
        for ((pkg, _) in ThaiBanksSeed.BUILTIN_BLOCKED_PACKAGES) {
            val res = guard.evaluate(
                NodePrivacySnapshot(
                    packageName = pkg,
                    isPassword = false,
                    isSensitiveData = false,
                    inputType = InputType.TYPE_CLASS_TEXT,
                    hintOrLabel = "พิมพ์ข้อความ",
                ),
            )
            assertTrue("Expected $pkg to be blocked", res is GuardDecision.Blocked)
        }
    }

    @Test
    fun blocksThaiSensitiveKeywordsAndPasswordInputTypes() {
        val thaiHints = listOf("กรอกรหัสผ่าน", "รหัส OTP 6 หลัก", "เลขบัตรเครดิต", "รหัสพิน")
        for (hint in thaiHints) {
            val res = guard.evaluate(
                NodePrivacySnapshot(
                    packageName = "com.android.chrome",
                    isPassword = false,
                    isSensitiveData = false,
                    inputType = InputType.TYPE_CLASS_TEXT,
                    hintOrLabel = hint,
                ),
            )
            assertTrue("Expected hint '$hint' to be blocked", res is GuardDecision.Blocked)
        }

        assertTrue(
            guard.evaluate(
                NodePrivacySnapshot(
                    packageName = "jp.naver.line.android",
                    isPassword = false,
                    isSensitiveData = false,
                    inputType = InputType.TYPE_CLASS_NUMBER,
                    hintOrLabel = "",
                ),
            ) is GuardDecision.Blocked,
        )

        assertTrue(
            guard.evaluate(
                NodePrivacySnapshot(
                    packageName = "com.android.chrome",
                    isPassword = true,
                    isSensitiveData = false,
                    inputType = InputType.TYPE_CLASS_TEXT,
                    hintOrLabel = "",
                ),
            ) is GuardDecision.Blocked,
        )
    }

    @Test
    fun allowsNormalChatAndBrowserTextFields() {
        val res = guard.evaluate(
            NodePrivacySnapshot(
                packageName = "jp.naver.line.android",
                isPassword = false,
                isSensitiveData = false,
                inputType = InputType.TYPE_CLASS_TEXT,
                hintOrLabel = "Aa",
            ),
        )
        assertEquals(GuardDecision.Allowed, res)
    }
}
