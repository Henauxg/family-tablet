package app.familytablet.tablet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CornerTouchesTest {
    private val corner = CornerTouches(100f)

    /** The way out shows at which of these touches, or `null`. */
    private fun wayOutAt(times: List<Long>, x: Float = 50f) =
        times.indexOfFirst { corner.isWayOut(x, 50f, it) }.takeIf { it >= 0 }

    @Test
    fun `seven quick touches open the way out once`() {
        val quick = List(13) { it * 300L }
        assertEquals(6, wayOutAt(quick))
        assertFalse(corner.isWayOut(50f, 50f, 2_100L))
    }

    @Test
    fun `slow touches never do`() {
        assertEquals(null, wayOutAt(List(100) { it * 1_000L }))
    }

    @Test
    fun `a touch elsewhere starts again`() {
        repeat(6) { assertFalse(corner.isWayOut(50f, 50f, it * 100L)) }
        assertFalse(corner.isWayOut(101f, 50f, 600L))
        repeat(6) { assertFalse(corner.isWayOut(50f, 50f, 700L + it * 100L)) }
        assertTrue(corner.isWayOut(50f, 50f, 1_300L))
        assertEquals(null, wayOutAt(List(20) { 2_000L + it * 100L }, x = 500f))
    }
}
