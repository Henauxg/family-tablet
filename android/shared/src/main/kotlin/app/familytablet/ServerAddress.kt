package app.familytablet

import java.net.URI
import java.net.URISyntaxException
import java.net.URL

/** Where the family's server is, such as `https://famille.example`. */
@JvmInline
value class ServerAddress private constructor(val origin: String) {
    fun url(path: String): URL = URI(origin + path).toURL()

    companion object {
        /** Reads what a person typed, or `null`. Without HTTPS, anyone on the way reads the cookie. */
        fun parse(text: String, allowsHttp: Boolean): ServerAddress? {
            val typed = text.trim()
            val uri = try {
                URI(if ("://" in typed) typed else "https://$typed")
            } catch (_: URISyntaxException) {
                return null
            }
            val scheme = uri.scheme?.lowercase()
            val isAllowed = scheme == "https" || (scheme == "http" && allowsHttp)
            if (!isAllowed || uri.host == null || uri.userInfo != null) return null
            val isDefaultPort = uri.port == -1 || uri.port == uri.toURL().defaultPort
            val port = if (isDefaultPort) "" else ":${uri.port}"
            return ServerAddress("$scheme://${uri.host.lowercase()}$port")
        }
    }
}
