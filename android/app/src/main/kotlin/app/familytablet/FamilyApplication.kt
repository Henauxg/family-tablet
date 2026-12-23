package app.familytablet

import android.app.Application
import android.webkit.WebView

class FamilyApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        WebView.setWebContentsDebuggingEnabled(BuildConfig.DEBUG)
        RingingNotification.createChannel(this)
        OngoingCallService.createChannel(this)
        FirebaseConnection.restore(this)
        UpdateJob.schedule(this)
    }
}
