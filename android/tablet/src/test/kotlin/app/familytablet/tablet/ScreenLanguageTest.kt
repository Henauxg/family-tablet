package app.familytablet.tablet

import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ScreenLanguageTest {
    @Test
    fun `the page names the language that the family chose`() {
        assertEquals(Locale.ITALIAN, ScreenLanguage.fromMessage("language:it")?.locale)
        val automatic = ScreenLanguage.fromMessage("language:automatic")
        assertEquals(ScreenLanguage.ANDROID, automatic)
        assertNull(automatic?.locale)
    }

    @Test
    fun `anything else changes nothing`() {
        for (message in listOf("it", "language:", "language:Italian", "language:it ", "call-ended")) {
            assertNull(message, ScreenLanguage.fromMessage(message))
        }
    }
}
