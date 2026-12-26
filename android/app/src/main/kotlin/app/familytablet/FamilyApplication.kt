package app.familytablet

import android.app.Application
import android.content.res.Configuration
import android.webkit.WebView

class FamilyApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        WebView.setWebContentsDebuggingEnabled(BuildConfig.DEBUG)
        createChannels()
        FirebaseConnection.restore(this)
        UpdateJob.schedule(this)
    }

    /** Android's settings show the channels' names, which follow the phone's language. */
    override fun onConfigurationChanged(configuration: Configuration) {
        super.onConfigurationChanged(configuration)
        createChannels()
    }

    private fun createChannels() {
        RingingNotification.createChannel(this)
        OngoingCallService.createChannel(this)
    }
}
