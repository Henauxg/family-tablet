package app.familytablet.tablet

import android.Manifest
import android.webkit.PermissionRequest

/** What the page can ask for, and the permission that the app needs for it. */
private val PERMISSIONS = mapOf(
    PermissionRequest.RESOURCE_AUDIO_CAPTURE to Manifest.permission.RECORD_AUDIO,
    PermissionRequest.RESOURCE_VIDEO_CAPTURE to Manifest.permission.CAMERA,
)

val NEEDED_PERMISSIONS = PERMISSIONS.values.toList()

/** Whether the server's page gets what it asks for. It gets all of it, or nothing. */
fun mayUse(resources: List<String>, isAllowed: (permission: String) -> Boolean) =
    resources.isNotEmpty() && resources.all { PERMISSIONS[it]?.let(isAllowed) ?: false }
