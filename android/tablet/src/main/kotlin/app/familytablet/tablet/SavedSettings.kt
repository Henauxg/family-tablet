package app.familytablet.tablet

import android.content.Context
import app.familytablet.ServerAddress

/** What the app keeps on the tablet. The connection to the server is in the web view's cookies. */
class SavedSettings(context: Context) {
    private val preferences by lazy { context.getSharedPreferences("settings", Context.MODE_PRIVATE) }

    /** Android opens this one at once after a restart, and the other one some seconds later. */
    private val earlyPreferences =
        context.createDeviceProtectedStorageContext().getSharedPreferences("early-settings", Context.MODE_PRIVATE)

    var server: ServerAddress?
        get() = preferences.getString("server", null)?.let { ServerAddress.parse(it, BuildConfig.DEBUG) }
        set(value) = preferences.edit().putString("server", value?.origin).apply()

    /** The family answers once, at the first setup. */
    var hasAskedPermissions: Boolean
        get() = preferences.getBoolean("asked-permissions", false)
        set(value) = preferences.edit().putBoolean("asked-permissions", value).apply()

    var language: ScreenLanguage
        get() = earlyPreferences.getString("language", null)?.let(ScreenLanguage::fromCode) ?: ScreenLanguage.ANDROID
        set(value) = earlyPreferences.edit().putString("language", value.code).apply()
}
