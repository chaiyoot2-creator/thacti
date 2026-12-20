package app.thacti.android.sync

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.Base64
import javax.crypto.AEADBadTagException

class ThactiE2eeCryptoTest {
    @Test
    fun p256EcdhHkdfAesGcmRoundtripsAndRejectsTamperedAad() {
        val win = ThactiE2eeCrypto.generateP256KeyPair()
        val android = ThactiE2eeCrypto.generateP256KeyPair()

        val winPubDecoded = ThactiE2eeCrypto.decodePublicSpkiB64(
            ThactiE2eeCrypto.encodePublicSpkiB64(win.public),
        )
        val andPubDecoded = ThactiE2eeCrypto.decodePublicSpkiB64(
            ThactiE2eeCrypto.encodePublicSpkiB64(android.public),
        )

        val keyWin = ThactiE2eeCrypto.deriveSharedAesKey(win.private, andPubDecoded)
        val keyAnd = ThactiE2eeCrypto.deriveSharedAesKey(android.private, winPubDecoded)
        assertArrayEquals(keyWin, keyAnd)

        val plain = "สวัสดีจาก Android Phone Mic ครับ!".toByteArray(Charsets.UTF_8)
        val env = ThactiE2eeCrypto.sealPayload(keyAnd, "and-1", plain)
        val opened = ThactiE2eeCrypto.openEnvelope(keyWin, env)
        assertArrayEquals(plain, opened)

        // Tampered sender AAD must throw AEADBadTagException
        var failed = false
        try {
            ThactiE2eeCrypto.openEnvelope(keyWin, env.copy(senderDeviceId = "evil"))
        } catch (_: AEADBadTagException) {
            failed = true
        }
        assertTrue("Expected tampered AAD to fail GCM authentication", failed)
    }

    @Test
    fun parsesThactiPairingUriFromWindowsQr() {
        val rawJson = """{"v":1,"deviceId":"win-1","deviceName":"MyPC","lanIp":"192.168.1.42","tailscaleIp":"100.64.0.10","port":47821,"tlsCertSha256":"abcd","pubKeySpkiB64":"MFkw","pairingToken":"tok","expiresAt":1900000000}"""
        val b64 = Base64.getUrlEncoder().withoutPadding().encodeToString(rawJson.toByteArray(Charsets.UTF_8))
        val parsed = LanBridgeClient.parsePairingUri("thacti://pair?d=$b64")
        assertEquals("win-1", parsed.deviceId)
        assertEquals("192.168.1.42", parsed.lanIp)
        assertEquals("100.64.0.10", parsed.tailscaleIp)
        assertEquals(47821, parsed.port)
    }
}
