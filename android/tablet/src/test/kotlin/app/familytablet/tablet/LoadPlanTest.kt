package app.familytablet.tablet

import java.time.LocalDateTime
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LoadPlanTest {
    @Test
    fun `without the server, the kept page comes at once, then the server again after a pause`() {
        val plan = LoadPlan()
        val loads = List(5) { plan.next() }
        assertEquals(
            listOf(Source.SERVER, Source.CACHE, Source.SERVER, Source.CACHE, Source.SERVER),
            loads.map(Load::source),
        )
        assertEquals(listOf(0L, 0L, 10_000L, 0L, 10_000L), loads.map(Load::delayMilliseconds))
    }

    @Test
    fun `a page that worked is loaded from the server first`() {
        val plan = LoadPlan()
        repeat(2) { plan.next() }
        plan.onPageWorks()
        assertEquals(Load(Source.SERVER, 1_000), plan.next())
        assertEquals(Load(Source.CACHE, 0), plan.next())
    }

    @Test
    fun `a page is loaded again once a night`() {
        val evening = LocalDateTime.of(2026, 3, 1, 21, 30)
        assertFalse(isReloadDue(evening, evening.plusHours(2)))
        assertTrue(isReloadDue(evening, LocalDateTime.of(2026, 3, 2, 4, 0)))
        assertFalse(isReloadDue(LocalDateTime.of(2026, 3, 2, 4, 0), LocalDateTime.of(2026, 3, 2, 4, 1)))
        // A tablet without internet at night keeps its page during the day.
        assertFalse(isReloadDue(evening, LocalDateTime.of(2026, 3, 2, 5, 0)))
    }
}
