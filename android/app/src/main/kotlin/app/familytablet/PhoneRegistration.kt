package app.familytablet

import android.content.Context
import com.google.android.gms.tasks.Task
import com.google.android.gms.tasks.Tasks
import com.google.firebase.installations.FirebaseInstallations
import com.google.firebase.messaging.FirebaseMessaging
import java.util.concurrent.TimeUnit

/** Makes the calls of the family ring on this phone. */
class PhoneRegistration(private val context: Context, private val server: ServerAddress) {
    /**
     * Blocks, and throws when the server or Firebase does not answer. It returns `false` when the
     * family has no Firebase project.
     */
    fun register(): Boolean {
        val client = ServerClient(server)
        SavedSettings(context).saveTablets(client.tablets())
        val project = client.firebaseProject() ?: return false
        FirebaseConnection.connect(context, project)
        await(FirebaseMessaging.getInstance().register())
        client.registerPhone(await(FirebaseInstallations.getInstance().id))
        return true
    }

    private fun <T> await(task: Task<T>): T = Tasks.await(task, 30, TimeUnit.SECONDS)
}
