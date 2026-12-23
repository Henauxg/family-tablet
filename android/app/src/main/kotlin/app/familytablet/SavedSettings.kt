package app.familytablet

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

/** What the app keeps on the phone. The session is in the web view's cookies. */
class SavedSettings(private val context: Context) {
    private val preferences = context.getSharedPreferences("settings", Context.MODE_PRIVATE)

    var server: ServerAddress?
        get() = ServerAddress.parse(text("server") ?: BuildConfig.SERVER, BuildConfig.DEBUG)
        set(value) = save("server", value?.origin)

    /** The family's Firebase project, as the server gives it. */
    var firebaseProject: JSONObject?
        get() = text("firebase")?.let(::JSONObject)
        set(value) = save("firebase", value?.toString())

    /** The hash of a version that Android refused to install. */
    var refusedUpdate: String?
        get() = text("refused-update")
        set(value) = save("refused-update", value)

    /** Android's settings that the app already asked for once. */
    var askedSettings: Set<String>
        get() = preferences.getStringSet("asked", null).orEmpty()
        set(value) = preferences.edit().putStringSet("asked", value).apply()

    /** Keeps the names in the server's list of tablets. */
    fun saveTablets(tablets: JSONArray) {
        val names = JSONObject()
        for (index in 0 until tablets.length()) {
            val tablet = tablets.getJSONObject(index)
            if (!tablet.isNull("name")) names.put(tablet.getInt("id").toString(), tablet.getString("name"))
        }
        save("tablets", names.toString())
    }

    fun tabletTitle(tablet: Int): String {
        val names = text("tablets")?.let(::JSONObject)
        return names?.optString(tablet.toString())?.takeIf { it.isNotEmpty() }
            ?: context.getString(R.string.tablet_without_name, tablet)
    }

    private fun text(name: String): String? = preferences.getString(name, null)

    private fun save(name: String, value: String?) =
        preferences.edit().putString(name, value).apply()
}
