package app.familytablet

/**
 * What opens the app from the back-end, such as `familytablet:https://famille.example#<code>`. The
 * code signs in, once.
 */
data class AppLink(val server: ServerAddress, val code: String?) {
    companion object {
        private const val SCHEME = "familytablet:"
        private val CODE = Regex("[0-9a-f]{64}")

        fun parse(text: String, allowsHttp: Boolean): AppLink? {
            if (!text.startsWith(SCHEME, ignoreCase = true)) return null
            val address = text.drop(SCHEME.length)
            val server = ServerAddress.parse(address.substringBefore('#'), allowsHttp) ?: return null
            return AppLink(server, address.substringAfter('#', "").takeIf(CODE::matches))
        }
    }
}
