package app.familytablet

import android.app.Activity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.TextView

/** Asks for what makes the phone ring, one thing at a time, in `setup.xml`. */
class SetupScreen(
    private val screen: Activity,
    private val settings: SavedSettings,
    private val onNext: () -> Unit,
) {
    private val rows = screen.findViewById<ViewGroup>(R.id.setup_rows)

    /** The next thing to ask for. Each one is asked for once. */
    private val next
        get() = PhoneSetting.entries.firstOrNull {
            it.exists && !it.isAllowed(screen) && it.key !in settings.askedSettings
        }

    /** Returns `false` when there is nothing left to ask for. */
    fun update(name: String?): Boolean {
        val wanted = next ?: return false
        screen.findViewById<TextView>(R.id.setup_title).text =
            if (name == null) {
                screen.getString(R.string.setup_title)
            } else {
                screen.getString(R.string.setup_title_with_name, name)
            }
        showRows()
        val allow = screen.findViewById<Button>(R.id.setup_allow)
        allow.setText(wanted.allow)
        allow.setOnClickListener {
            settings.askedSettings += wanted.key
            if (!wanted.ask(screen)) onNext()
        }
        screen.findViewById<View>(R.id.setup_later).setOnClickListener {
            settings.askedSettings += wanted.key
            onNext()
        }
        return true
    }

    private fun showRows() {
        rows.removeAllViews()
        PhoneSetting.entries.filter { it.exists }.forEachIndexed { index, setting ->
            val row = LayoutInflater.from(screen).inflate(R.layout.setup_row, rows, false)
            val isAllowed = setting.isAllowed(screen)
            val mark = row.findViewById<TextView>(R.id.setup_mark)
            mark.text = if (isAllowed) screen.getString(R.string.allowed_mark) else "${index + 1}"
            mark.contentDescription = if (isAllowed) screen.getString(R.string.allowed) else null
            row.findViewById<TextView>(R.id.setup_name).setText(setting.title)
            row.findViewById<TextView>(R.id.setup_reason).setText(setting.reason)
            rows.addView(row)
        }
    }
}
