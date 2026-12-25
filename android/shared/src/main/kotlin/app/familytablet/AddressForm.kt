package app.familytablet

import android.app.Activity
import android.view.View
import android.widget.EditText
import android.widget.TextView
import app.familytablet.shared.R
import kotlin.concurrent.thread

/** Asks for the address in `address_form.xml`, until the family's server answers there. */
class AddressForm(
    private val screen: Activity,
    private val allowsHttp: Boolean,
    private val onCancel: (() -> Unit)? = null,
    private val onProblem: () -> Unit = {},
    private val onServer: (ServerAddress) -> Unit,
) {
    private val button = screen.findViewById<View>(R.id.save_address)
    private val cancel = screen.findViewById<View>(R.id.cancel_address)
    private val field = screen.findViewById<EditText>(R.id.address)
    private val problem = screen.findViewById<TextView>(R.id.address_problem)

    init {
        button.setOnClickListener { check() }
        cancel.setOnClickListener { onCancel?.invoke() }
        field.setOnEditorActionListener { _, _, _ -> check(); true }
    }

    /** With an address already there, the family can also leave without a change. */
    fun fill(server: ServerAddress) {
        field.setText(server.origin)
        problem.visibility = View.GONE
        cancel.visibility = if (onCancel == null) View.GONE else View.VISIBLE
    }

    fun use(server: ServerAddress) {
        fill(server)
        check()
    }

    private fun check() {
        val server = ServerAddress.parse(field.text.toString(), allowsHttp)
            ?: return explain(R.string.address_invalid)
        problem.visibility = View.GONE
        button.isEnabled = false
        thread {
            val answers = server.answers()
            screen.runOnUiThread {
                button.isEnabled = true
                if (answers) onServer(server) else explain(R.string.address_silent)
            }
        }
    }

    private fun explain(text: Int) {
        problem.setText(text)
        problem.visibility = View.VISIBLE
        onProblem()
    }
}
