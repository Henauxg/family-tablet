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

    data class Member(val id: Int, val name: String)

    /** A session that the web view does not have. */
    class NewSession(val member: Member, val cookies: List<String>)

    private val cookies = CookieManager.getInstance()

    /** Who is signed in, or `null`. */
    fun member(): Member? = orNullIf(HttpURLConnection.HTTP_UNAUTHORIZED) {
        member(request("GET", SESSION))
    }

    /** Uses up the code. The web view keeps its own session until `keep`. */
    fun openSession(code: String): NewSession {
        var answer = ""
        val cookies = send("POST", "$SESSION/from-code", JSONObject().put("code", code), null) {
            answer = it.readBytes().decodeToString()
        }
        return NewSession(member(answer), cookies)
    }

    /** Gives the session to the web view, and ends the one it had. */
    fun keep(session: NewSession) {
        runCatching { request("DELETE", SESSION) }
        store(session.cookies)
    }

    /** Without an answer from the server, the session ends by itself in some months. */
    fun end(session: NewSession) {
        val cookie = session.cookies.joinToString("; ") { it.substringBefore(';') }
        runCatching { send("DELETE", SESSION, null, cookie) {} }
    }

    /** The Firebase project of the family, or `null` when it has none. */
    fun firebaseProject(): JSONObject? = orNullIf(HttpURLConnection.HTTP_NOT_FOUND) {
        JSONObject(request("GET", PHONES))
    }

    fun registerPhone(installationId: String) {
        request("POST", PHONES, JSONObject().put("installation_id", installationId))
    }

    /** Rings on this phone in 10 seconds. */
    fun askForTestRing() {
        request("POST", "$PHONES/test-ring")
    }

    fun tablets() = JSONArray(request("GET", "/api/tablets"))

    fun declineCall(id: Int) {
        request("DELETE", "/api/calls/$id")
    }

    /** The hash of the app that the server has, or `null` when it has none. */
    fun phoneAppHash(): String? = orNullIf(HttpURLConnection.HTTP_NOT_FOUND) {
        JSONObject(request("GET", PHONE_APP)).getString("sha256")
    }

    fun downloadPhoneApp(copy: (InputStream) -> Unit) = request("GET", "$PHONE_APP/file", null, copy)

    private fun member(answer: String): Member {
        val member = JSONObject(answer)
        return Member(member.getInt("id"), member.getString("name"))
    }

    private fun request(method: String, path: String, body: JSONObject? = null): String {
        var answer = ""
        request(method, path, body) { answer = it.readBytes().decodeToString() }
        return answer
    }

    private fun request(method: String, path: String, body: JSONObject?, read: (InputStream) -> Unit) {
        // The server makes the session last longer.
        store(send(method, path, body, cookies.getCookie(server.origin), read))
    }

    private fun store(given: List<String>) {
        given.forEach { cookies.setCookie(server.origin, it) }
        cookies.flush()
    }

    /** Returns the cookies that the server gives. */
    private fun send(
        method: String,
        path: String,
        body: JSONObject?,
        cookie: String?,
        read: (InputStream) -> Unit,
    ): List<String> {
        val connection = server.url(path).openConnection() as HttpURLConnection
        try {
            connection.requestMethod = method
            connection.connectTimeout = TIMEOUT_MILLISECONDS
            connection.readTimeout = TIMEOUT_MILLISECONDS
            connection.instanceFollowRedirects = false
            connection.setRequestProperty("User-Agent", APP_PRODUCT)
            // The server refuses a change that does not come from its own pages.
            connection.setRequestProperty("Origin", server.origin)
            cookie?.let { connection.setRequestProperty("Cookie", it) }
            if (body != null) {
                connection.doOutput = true
                connection.setRequestProperty("Content-Type", "application/json")
                connection.outputStream.use { it.write(body.toString().toByteArray()) }
            }
            val status = connection.responseCode
            if (status !in 200..299) throw RefusedException(status)
            connection.inputStream.use(read)
            return connection.headerFields["Set-Cookie"].orEmpty()
        } finally {
            connection.disconnect()
        }
    }

    private fun <T> orNullIf(status: Int, ask: () -> T): T? = try {
        ask()
    } catch (refusal: RefusedException) {
        if (refusal.status != status) throw refusal
        null
    }

    private companion object {
        const val SESSION = "/api/session"
        const val PHONE_APP = "/api/phone-app"
        const val PHONES = "/api/phones"
        const val TIMEOUT_MILLISECONDS = 8_000
    }
}
