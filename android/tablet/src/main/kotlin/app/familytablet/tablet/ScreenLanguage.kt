package app.familytablet.tablet

import java.util.Locale

/** The language of the app's own screens: the one that the family chose in the back-end, or Android's. */
@JvmInline
value class ScreenLanguage private constructor(val code: String) {
    /** `null` to follow Android. */
    val locale: Locale? get() = if (this == ANDROID) null else Locale.forLanguageTag(code)

    companion object {
        val ANDROID = ScreenLanguage("automatic")
        private const val MESSAGE_START = "language:"
        private val LANGUAGE_CODE = Regex("[a-z]{2}")

        fun fromCode(code: String): ScreenLanguage? =
            if (code == ANDROID.code || LANGUAGE_CODE.matches(code)) ScreenLanguage(code) else null

        /** Reads what the page says: see `tablet_app.rs`. */
        fun fromMessage(message: String): ScreenLanguage? =
            if (message.startsWith(MESSAGE_START)) fromCode(message.removePrefix(MESSAGE_START)) else null
    }
}
