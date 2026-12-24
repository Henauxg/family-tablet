package app.familytablet.tablet

import android.Manifest
import android.webkit.PermissionRequest
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PagePermissionsTest {
    private val microphone = PermissionRequest.RESOURCE_AUDIO_CAPTURE
    private val camera = PermissionRequest.RESOURCE_VIDEO_CAPTURE

    @Test
    fun `the page uses the microphone and the camera that the app has`() {
        for (wanted in listOf(listOf(microphone), listOf(camera), listOf(microphone, camera))) {
            assertTrue(mayUse(wanted) { true })
            assertFalse(mayUse(wanted) { false })
        }
        val onlyMicrophone = { permission: String -> permission == Manifest.permission.RECORD_AUDIO }
        assertTrue(mayUse(listOf(microphone), onlyMicrophone))
        assertFalse(mayUse(listOf(microphone, camera), onlyMicrophone))
    }

    @Test
    fun `the page gets nothing else`() {
        for (wanted in listOf(
            emptyList(),
            listOf(PermissionRequest.RESOURCE_PROTECTED_MEDIA_ID),
            listOf(microphone, PermissionRequest.RESOURCE_MIDI_SYSEX),
        )) {
            assertFalse(mayUse(wanted) { true })
        }
    }
}
