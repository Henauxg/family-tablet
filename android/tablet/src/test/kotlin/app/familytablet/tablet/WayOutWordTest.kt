package app.familytablet.tablet

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class WayOutWordTest {
    @Test
    fun `the word opens the way out in every language`() {
        for (word in listOf("family", "famille", "Familie", " FAMILIA ", "Famiglia ")) {
            assertTrue(word, WayOutWord.matches(word))
        }
    }

    @Test
    fun `another word does not`() {
        for (word in listOf("", "fami", "la famille", "families")) {
            assertFalse(word, WayOutWord.matches(word))
        }
    }
}
