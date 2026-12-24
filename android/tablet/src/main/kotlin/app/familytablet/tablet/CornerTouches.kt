package app.familytablet.tablet

/** Finds the family's way out: [NEEDED] quick touches in the top left corner, and none elsewhere. */
class CornerTouches(private val cornerSize: Float) {
    private val times = ArrayDeque<Long>()

    /** Whether the touch at [x] and [y] is the last one needed. [time] is in milliseconds. */
    fun isWayOut(x: Float, y: Float, time: Long): Boolean {
        if (x > cornerSize || y > cornerSize) {
            times.clear()
            return false
        }
        times.addLast(time)
        while (time - times.first() > MAX_MILLISECONDS) times.removeFirst()
        if (times.size < NEEDED) return false
        times.clear()
        return true
    }

    private companion object {
        const val NEEDED = 7
        const val MAX_MILLISECONDS = 5_000
    }
}
