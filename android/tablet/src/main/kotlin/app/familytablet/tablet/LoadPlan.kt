package app.familytablet.tablet

import java.time.LocalDateTime
import java.time.LocalTime

/** Where the page comes from. */
enum class Source {
    SERVER,

    /** What the web view kept: the page then shows the clock and the last messages. */
    CACHE,
}

data class Load(val source: Source, val delayMilliseconds: Long)

/** Decides how to load the page again after each failure. It never gives up. */
class LoadPlan {
    private var next = Load(Source.SERVER, 0)

    fun next(): Load {
        val load = next
        next = when (load.source) {
            Source.SERVER -> Load(Source.CACHE, 0)
            Source.CACHE -> Load(Source.SERVER, PAUSE_MILLISECONDS)
        }
        return load
    }

    fun onPageWorks() {
        next = Load(Source.SERVER, RESTART_MILLISECONDS)
    }

    private companion object {
        const val PAUSE_MILLISECONDS = 10_000L
        /** A new web view is lost too while the last one's process is still ending. */
        const val RESTART_MILLISECONDS = 1_000L
    }
}

private const val RELOAD_HOUR = 4

/** Whether to load a page that works again, for the server's new version: once a night. */
fun isReloadDue(loadedAt: LocalDateTime, now: LocalDateTime): Boolean {
    val reloadTime = now.toLocalDate().atTime(LocalTime.of(RELOAD_HOUR, 0))
    return now.hour == RELOAD_HOUR && loadedAt < reloadTime
}
