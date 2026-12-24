package app.familytablet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ServerAddressTest {
    private fun origin(text: String, allowsHttp: Boolean = false) =
        ServerAddress.parse(text, allowsHttp)?.origin

    @Test
    fun `an address is read however it is typed`() {
        for (text in listOf("famille.example", " https://Famille.example/ ", "https://famille.example:443/tablette?a=1")) {
            assertEquals("https://famille.example", origin(text))
        }
        assertEquals("https://famille.example:8443", origin("famille.example:8443"))
        assertEquals(
            "https://famille.example/api/phones",
            ServerAddress.parse("famille.example", false)?.url("/api/phones").toString(),
        )
    }

    @Test
    fun `an address without HTTPS is for tests only`() {
        assertNull(origin("http://localhost:3000"))
        assertEquals("http://localhost:3000", origin("http://localhost:3000", allowsHttp = true))
    }

    @Test
    fun `other texts are refused`() {
        val texts = listOf(
            "", "   ", "deux mots", "ftp://famille.example", "https://", "https://a@famille.example",
            "/://x", "famille.example/https://x",
        )
        for (text in texts) {
            assertNull(text, origin(text))
        }
    }
}
