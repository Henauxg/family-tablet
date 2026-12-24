package app.familytablet

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.util.Log
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread

/** Takes the family's new version of the app from the server, once a day. */
class UpdateJob : JobService() {
    override fun onStartJob(parameters: JobParameters): Boolean {
        // Android stops the app to replace it.
        if (MainActivity.isInFront(this) || OngoingCallService.isRunning) {
            jobFinished(parameters, true)
            return true
        }
        thread {
            val result = runCatching { AppUpdate(applicationContext).install() }
            result.onFailure { Log.w("FamilyTablet", "the app is not updated", it) }
            jobFinished(parameters, result.isFailure)
        }
        return true
    }

    override fun onStopJob(parameters: JobParameters) = true

    companion object {
        private const val ID = 1

        fun schedule(context: Context) {
            val scheduler = context.getSystemService(JobScheduler::class.java)
            if (scheduler.getPendingJob(ID) != null) return
            val job = JobInfo.Builder(ID, ComponentName(context, UpdateJob::class.java))
                .setPeriodic(TimeUnit.DAYS.toMillis(1))
                .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                .build()
            scheduler.schedule(job)
        }
    }
}
