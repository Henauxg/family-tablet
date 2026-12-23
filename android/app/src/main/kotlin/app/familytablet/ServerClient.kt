package app.familytablet

import android.webkit.CookieManager
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import org.json.JSONArray
import org.json.JSONObject

/** Speaks to the family's server with the session of the web view. Each function blocks. */
class ServerClient(private val server: ServerAddress) {
    class RefusedException(val status: Int) : IOException("the server answered $status")

    fun isFamilyTablet(): Boolean = request("GET", "/health") == "ok"

    /** The Firebase project of the family, or `null` when it has none. */
    fun firebaseProject(): JSONObject? = orNullIfMissing { JSONObject(request("GET", PHONES)) }

    fun registerPhone(installationId: String) {
        request("POST", PHONES, JSONObject().put("installation_id", installationId))
    }

    fun tablets() = JSONArray(request("GET", "/api/tablets"))

    fun declineCall(id: Int) {
        request("DELETE", "/api/calls/$id")
    }

    /** The hash of the app that the server has, or `null` when it has none. */
    fun phoneAppHash(): String? = orNullIfMissing {
        JSONObject(request("GET", PHONE_APP)).getString("sha256")
    }

    fun downloadPhoneApp(copy: (InputStream) -> Unit) = request("GET", "$PHONE_APP/file", null, copy)

    private fun request(method: String, path: String, body: JSONObject? = null): String {
        var answer = ""
        request(method, path, body) { answer = it.readBytes().decodeToString() }
        return answer
    }

    private fun request(method: String, path: String, body: JSONObject?, read: (InputStream) -> Unit) {
        val cookies = CookieManager.getInstance()
        val connection = server.url(path).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = method
            connection.connectTimeout = TIMEOUT_MILLISECONDS
            connection.readTimeout = TIMEOUT_MILLISECONDS
            connection.instanceFollowRedirects = false
            // The server refuses a change that does not come from its own pages.
            connection.setRequestProperty("Origin", server.origin)
            cookies.getCookie(server.origin)?.let { connection.setRequestProperty("Cookie", it) }
            if (body != null) {
                connection.doOutput = true
                connection.setRequestProperty("Content-Type", "application/json")
                connection.outputStream.use { it.write(body.toString().toByteArray()) }
            }
            val status = connection.responseCode
            if (status !in 200..299) throw RefusedException(status)
            // The server makes the session last longer.
            connection.headerFields["Set-Cookie"]?.forEach { cookies.setCookie(server.origin, it) }
            cookies.flush()
            connection.inputStream.use(read)
        } finally {
            connection.disconnect()
        }
    }

    private fun <T> orNullIfMissing(ask: () -> T): T? = try {
        ask()
    } catch (refusal: RefusedException) {
        if (refusal.status != HttpURLConnection.HTTP_NOT_FOUND) throw refusal
        null
    }

    private companion object {
        const val PHONE_APP = "/api/phone-app"
        const val PHONES = "/api/phones"
        const val TIMEOUT_MILLISECONDS = 8_000
    }
}
