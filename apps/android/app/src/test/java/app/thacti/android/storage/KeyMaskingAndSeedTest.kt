package app.thacti.android.storage

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyMaskingAndSeedTest {
    @Test
    fun masksGroqAndDeepSeekKeysSafely() {
        assertEquals("gsk_...9876", KeyMasker.maskApiKey("gsk_1234567890abcdef9876"))
        assertEquals("sk-...a9f2", KeyMasker.maskApiKey("sk-abcdef1234567890a9f2"))
        assertEquals("••••••", KeyMasker.maskApiKey("short"))
    }

    @Test
    fun evictsExpiredEntriesFromRecoveryBuffer() {
        var now = 1_000L
        val buffer = RecoveryBuffer(ttlMs = 15_000L, clockMs = { now })
        buffer.push("r1", "raw", "final", "jp.naver.line.android")
        assertEquals(1, buffer.list().size)

        now = 20_000L
        assertTrue(buffer.list().isEmpty())
    }
}
