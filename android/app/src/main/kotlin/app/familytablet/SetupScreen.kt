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
    private val onTestRing: () -> Unit,
) {
    private val rows = screen.findViewById<ViewGroup>(R.id.setup_rows)

    /** What a check asked for, or `null` outside a check. */
    private var checked: Set<String>? = null

    val isChecking get() = checked != null

    /** The next thing to ask for. Each one is asked for once, and once more in a check. */
    private val next
        get() = PhoneSetting.entries.firstOrNull {
            it.exists && !it.isAllowed(screen) && it.key !in (checked ?: settings.askedSettings)
        }

    /** Whether `update` has something to show. */
    val isNeeded get() = isChecking || next != null

    /** Shows what is allowed, and asks again for the rest. */
    fun startCheck() {
        checked = emptySet()
    }

    fun endCheck() {
        checked?.let { settings.askedSettings += it }
        checked = null
    }

    /** Returns `false` when there is nothing left to ask for, or to show. */
    fun update(name: String?): Boolean {
        val wanted = next
        if (wanted == null && !isChecking) return false
        screen.findViewById<View>(R.id.setup_steps).visibility = if (isChecking) View.GONE else View.VISIBLE
        screen.findViewById<TextView>(R.id.setup_title).text = when {
            isChecking -> screen.getString(R.string.check_title)
            name == null -> screen.getString(R.string.setup_title)
            else -> screen.getString(R.string.setup_title_with_name, name)
        }
        showRows()
        val allow = screen.findViewById<Button>(R.id.setup_allow)
        val later = screen.findViewById<Button>(R.id.setup_later)
        if (wanted == null) {
            allow.setText(R.string.check_ring)
            allow.setOnClickListener { onTestRing() }
            later.setText(R.string.close)
            later.setOnClickListener {
                endCheck()
                onNext()
            }
        } else {
            allow.setText(wanted.allow)
            allow.setOnClickListener {
                markAsked(wanted)
                if (!wanted.ask(screen)) onNext()
            }
            later.setText(R.string.later)
            later.setOnClickListener {
                markAsked(wanted)
                onNext()
            }
        }
        return true
    }

    private fun markAsked(setting: PhoneSetting) {
        val asked = checked
        if (asked == null) settings.askedSettings += setting.key else checked = asked + setting.key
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
