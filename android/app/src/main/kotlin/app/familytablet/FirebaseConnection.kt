package app.familytablet

import android.content.Context
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions
import org.json.JSONObject

/** Connects the app to the Firebase project of its family. */
object FirebaseConnection {
    /** Connects to the project of the last time, so that the phone rings after a restart. */
    fun restore(context: Context) {
        SavedSettings(context).firebaseProject?.let { connect(context, it) }
    }

    @Synchronized
    fun connect(context: Context, project: JSONObject) {
        val options = FirebaseOptions.Builder()
            .setProjectId(project.getString("project_id"))
            .setApplicationId(project.getString("app_id"))
            .setApiKey(project.getString("api_key"))
            .setGcmSenderId(project.getString("sender_id"))
            .build()
        val current = FirebaseApp.getApps(context).firstOrNull()
        if (current?.options != options) {
            current?.delete()
            FirebaseApp.initializeApp(context, options)
            SavedSettings(context).firebaseProject = project
        }
    }
}
