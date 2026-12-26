package app.familytablet.tablet

/** The word that opens the way out. The app takes it in any of its languages, whichever it shows. */
object WayOutWord {
    private val WORDS = setOf("family", "famille", "familie", "familia", "famiglia")

    fun matches(typed: String): Boolean = typed.trim().lowercase() in WORDS
}
