package app.thacti.android.audio

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.nio.ByteBuffer
import java.nio.ByteOrder

class WavEncoderTest {
    @Test
    fun encodesValid16kMonoPcm16WavHeader() {
        val samples = ShortArray(16_000) { i -> ((i % 100) * 100).toShort() }
        val wav = WavEncoder.encodePcm16ToWav(samples)

        assertEquals(44 + 16_000 * 2, wav.size)
        assertEquals("RIFF", String(wav, 0, 4, Charsets.US_ASCII))
        assertEquals("WAVE", String(wav, 8, 4, Charsets.US_ASCII))
        assertEquals("fmt ", String(wav, 12, 4, Charsets.US_ASCII))
        assertEquals("data", String(wav, 36, 4, Charsets.US_ASCII))

        val buf = ByteBuffer.wrap(wav).order(ByteOrder.LITTLE_ENDIAN)
        assertEquals(1.toShort(), buf.getShort(22)) // Mono
        assertEquals(16_000, buf.getInt(24)) // 16 kHz
        assertEquals(16.toShort(), buf.getShort(34)) // 16-bit
        assertEquals(32_000, buf.getInt(40)) // Data byte size
    }

    @Test
    fun computesSixBandLevelsForSilenceAndSignal() {
        val silence = ShortArray(600) { 0 }
        assertTrue(WavEncoder.computeSixBandLevels(silence).all { it == 0f })

        val loud = ShortArray(600) { 8000 }
        assertTrue(WavEncoder.computeSixBandLevels(loud).all { it > 0.5f && it <= 1.0f })
    }
}
