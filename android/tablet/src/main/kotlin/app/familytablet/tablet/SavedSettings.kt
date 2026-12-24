package app.familytablet.tablet

import android.content.Context
import app.familytablet.ServerAddress

/** What the app keeps on the tablet. The connection to the server is in the web view's cookies. */
class SavedSettings(context: Context) {
    private val preferences = context.getSharedPreferences("settings", Context.MODE_PRIVATE)

    var server: ServerAddress?
        get() {
            val text = preferences.getString("server", null) ?: BuildConfig.SERVER
            return ServerAddress.parse(text, BuildConfig.DEBUG)
        }
        set(value) = preferences.edit().putString("server", value?.origin).apply()

    /** The family answers once, at the first setup. */
    var hasAskedPermissions: Boolean
        get() = preferences.getBoolean("asked-permissions", false)
        set(value) = preferences.edit().putBoolean("asked-permissions", value).apply()
}
