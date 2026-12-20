package app.thacti.android.sync

import kotlinx.serialization.Serializable
import java.security.KeyFactory
import java.security.KeyPair
import java.security.KeyPairGenerator
import java.security.PrivateKey
import java.security.PublicKey
import java.security.SecureRandom
import java.security.spec.ECGenParameterSpec
import java.security.spec.PKCS8EncodedKeySpec
import java.security.spec.X509EncodedKeySpec
import java.util.Base64
import javax.crypto.Cipher
import javax.crypto.KeyAgreement
import javax.crypto.Mac
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

@Serializable
data class SealedEnvelopeDto(
    val v: String,
    val senderDeviceId: String,
    val nonceB64: String,
    val ciphertextB64: String,
)

/**
 * Bit-for-bit compatible with Rust `sync-bridge::crypto`:
 * - Key agreement: NIST P-256 (`secp256r1`) ECDH using X.509 SPKI DER Base64
 * - KDF: RFC 5869 HKDF-HMAC-SHA256 (zero salt, info = "thacti-e2ee-v1", 32-byte OKM)
 * - AEAD: AES-256-GCM (96-bit nonce, 128-bit tag, AAD = senderDeviceId UTF-8)
 */
object ThactiE2eeCrypto {
    private val E2EE_INFO = "thacti-e2ee-v1".toByteArray(Charsets.UTF_8)
    private val secureRandom = SecureRandom()

    fun generateP256KeyPair(): KeyPair {
        val gen = KeyPairGenerator.getInstance("EC")
        gen.initialize(ECGenParameterSpec("secp256r1"))
        return gen.generateKeyPair()
    }

    fun encodePublicSpkiB64(publicKey: PublicKey): String =
        Base64.getEncoder().encodeToString(publicKey.encoded)

    fun encodePrivatePkcs8B64(privateKey: PrivateKey): String =
        Base64.getEncoder().encodeToString(privateKey.encoded)

    fun decodePublicSpkiB64(spkiB64: String): PublicKey {
        val bytes = Base64.getDecoder().decode(spkiB64.trim())
        return KeyFactory.getInstance("EC").generatePublic(X509EncodedKeySpec(bytes))
    }

    fun decodePrivatePkcs8B64(pkcs8B64: String): PrivateKey {
        val bytes = Base64.getDecoder().decode(pkcs8B64.trim())
        return KeyFactory.getInstance("EC").generatePrivate(PKCS8EncodedKeySpec(bytes))
    }

    fun deriveSharedAesKey(myPrivate: PrivateKey, peerPublic: PublicKey): ByteArray {
        val agreement = KeyAgreement.getInstance("ECDH")
        agreement.init(myPrivate)
        agreement.doPhase(peerPublic, true)
        val sharedSecret = agreement.generateSecret()
        return hkdfSha256(ikm = sharedSecret, info = E2EE_INFO, length = 32)
    }

    /** RFC 5869 HKDF-HMAC-SHA256 with empty salt (32 zero bytes). */
    fun hkdfSha256(ikm: ByteArray, info: ByteArray, length: Int): ByteArray {
        val zeroSalt = ByteArray(32)
        val prk = hmacSha256(zeroSalt, ikm)
        val okm = ByteArray(length)
        var t = ByteArray(0)
        var offset = 0
        var counter: Byte = 1
        while (offset < length) {
            val mac = Mac.getInstance("HmacSHA256")
            mac.init(SecretKeySpec(prk, "HmacSHA256"))
            mac.update(t)
            mac.update(info)
            mac.update(counter)
            t = mac.doFinal()
            val toCopy = minOf(t.size, length - offset)
            System.arraycopy(t, 0, okm, offset, toCopy)
            offset += toCopy
            counter++
        }
        return okm
    }

    private fun hmacSha256(key: ByteArray, data: ByteArray): ByteArray {
        val mac = Mac.getInstance("HmacSHA256")
        mac.init(SecretKeySpec(key, "HmacSHA256"))
        return mac.doFinal(data)
    }

    fun sealPayload(
        aesKey: ByteArray,
        senderDeviceId: String,
        plaintext: ByteArray,
    ): SealedEnvelopeDto {
        val nonce = ByteArray(12).also { secureRandom.nextBytes(it) }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(
            Cipher.ENCRYPT_MODE,
            SecretKeySpec(aesKey, "AES"),
            GCMParameterSpec(128, nonce),
        )
        cipher.updateAAD(senderDeviceId.toByteArray(Charsets.UTF_8))
        val ct = cipher.doFinal(plaintext)
        return SealedEnvelopeDto(
            v = "thacti-e2ee-v1",
            senderDeviceId = senderDeviceId,
            nonceB64 = Base64.getEncoder().encodeToString(nonce),
            ciphertextB64 = Base64.getEncoder().encodeToString(ct),
        )
    }

    fun openEnvelope(aesKey: ByteArray, envelope: SealedEnvelopeDto): ByteArray {
        val nonce = Base64.getDecoder().decode(envelope.nonceB64)
        require(nonce.size == 12) { "Invalid GCM nonce length" }
        val ct = Base64.getDecoder().decode(envelope.ciphertextB64)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(
            Cipher.DECRYPT_MODE,
            SecretKeySpec(aesKey, "AES"),
            GCMParameterSpec(128, nonce),
        )
        cipher.updateAAD(envelope.senderDeviceId.toByteArray(Charsets.UTF_8))
        return cipher.doFinal(ct)
    }
}
