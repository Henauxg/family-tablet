package app.familytablet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AppLinkTest {
    private val code = "0123456789abcdef".repeat(4)

    private fun parse(text: String) = AppLink.parse(text, allowsHttp = false)

    @Test
    fun `a link gives the server and the code`() {
        val link = parse("familytablet:https://famille.example#$code")
        assertEquals("https://famille.example", link?.server?.origin)
        assertEquals(code, link?.code)
    }

    @Test
    fun `a link without a good code gives the server only`() {
        for (end in listOf("", "#", "#abc", "#$code$code", "#${code.uppercase()}")) {
            val link = parse("familytablet:https://famille.example$end")
            assertEquals("https://famille.example", link?.server?.origin)
            assertNull(link?.code)
        }
    }

    @Test
    fun `another link gives nothing`() {
        for (text in listOf("", "familytablet:", "familytablet:http://famille.example#$code", "https://famille.example#$code")) {
            assertNull(parse(text))
        }
    }
}
