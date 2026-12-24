package app.familytablet.tablet

import android.app.Activity
import android.app.AlertDialog
import android.os.Handler
import android.os.Looper
import android.view.View
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import androidx.core.widget.doAfterTextChanged

/**
 * The way out, for the family. Its choices show once a word is typed: nobody does it by accident,
 * and nobody can forget it.
 */
class FamilyScreen(private val screen: Activity, private val choices: Choices) {
    interface Choices {
        val isOwner: Boolean
        val hasPermissions: Boolean

        fun openAndroidSettings()
        fun openPermissions()
        fun openHomeChoice()
        fun changeAddress()
        fun removeLock()
    }

    private val handler = Handler(Looper.getMainLooper())
    private val all = screen.findViewById<View>(R.id.family)
    private val word = screen.findViewById<EditText>(R.id.family_word)

    private var removalQuestion: AlertDialog? = null

    private val isOpen get() = all.visibility == View.VISIBLE

    init {
        screen.findViewById<View>(R.id.back_to_tablet).setOnClickListener { close() }
        word.doAfterTextChanged { typed ->
            val expected = screen.getString(R.string.family_word)
            if (typed.toString().trim().equals(expected, ignoreCase = true)) showChoices()
        }
        onClick(R.id.android_settings, choices::openAndroidSettings)
        onClick(R.id.allow_microphone_and_camera, choices::openPermissions)
        onClick(R.id.choose_home, choices::openHomeChoice)
        onClick(R.id.change_address, choices::changeAddress)
        screen.findViewById<View>(R.id.remove_lock).setOnClickListener { confirmRemoval() }
    }

    fun open() {
        word.text.clear()
        show(R.id.family_question, true)
        show(R.id.family_choices, false)
        all.visibility = View.VISIBLE
        stayOpen()
    }

    fun close() {
        handler.removeCallbacksAndMessages(null)
        hideKeyboard()
        removalQuestion?.dismiss()
        removalQuestion = null
        all.visibility = View.GONE
    }

    /** Someone touches the screen: the minute starts again. */
    fun stayOpen() {
        if (!isOpen) return
        handler.removeCallbacksAndMessages(null)
        handler.postDelayed(::close, OPEN_MILLISECONDS)
    }

    private fun showChoices() {
        hideKeyboard()
        show(R.id.family_question, false)
        show(R.id.family_choices, true)
        show(R.id.allow_microphone_and_camera, !choices.hasPermissions)
        show(R.id.choose_home, !choices.isOwner)
        show(R.id.remove_lock, choices.isOwner)
    }

    private fun confirmRemoval() {
        removalQuestion = AlertDialog.Builder(screen)
            .setTitle(R.string.remove_lock)
            .setMessage(R.string.remove_lock_text)
            .setPositiveButton(R.string.remove_lock) { _, _ ->
                close()
                choices.removeLock()
            }
            .setNegativeButton(R.string.cancel, null)
            .show()
    }

    private fun onClick(button: Int, act: () -> Unit) =
        screen.findViewById<View>(button).setOnClickListener {
            close()
            act()
        }

    private fun show(view: Int, isShown: Boolean) {
        screen.findViewById<View>(view).visibility = if (isShown) View.VISIBLE else View.GONE
    }

    private fun hideKeyboard() {
        word.clearFocus()
        screen.getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(word.windowToken, 0)
    }

    private companion object {
        const val OPEN_MILLISECONDS = 60_000L
    }
}
