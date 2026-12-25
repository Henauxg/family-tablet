package app.familytablet

import java.io.IOException
import java.net.HttpURLConnection

private const val TIMEOUT_MILLISECONDS = 8_000

/** Whether the family's server is there now. Blocks. */
fun ServerAddress.answers(): Boolean {
    val connection = url("/health").openConnection() as HttpURLConnection
    return try {
        connection.connectTimeout = TIMEOUT_MILLISECONDS
        connection.readTimeout = TIMEOUT_MILLISECONDS
        connection.instanceFollowRedirects = false
        connection.setRequestProperty("User-Agent", APP_PRODUCT)
        connection.responseCode == HttpURLConnection.HTTP_OK &&
            connection.inputStream.use { it.readBytes().decodeToString() } == "ok"
    } catch (_: IOException) {
        false
    } finally {
        connection.disconnect()
    }
}
