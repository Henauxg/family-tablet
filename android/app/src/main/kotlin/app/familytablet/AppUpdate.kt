package app.familytablet

import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.os.Build
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.security.MessageDigest

/**
 * Replaces the app with the version that the server has. Android checks that both are signed with
 * the same key, so a server cannot install anything else.
 */
class AppUpdate(private val context: Context) {
    /**
     * Blocks. It returns `false` when the app is up to date, or may not install anything. A version
     * that was refused once is tried again only when the person asks. It calls [onFound] before the
     * download.
     */
    fun install(isAsked: Boolean = false, onFound: () -> Unit = {}): Boolean {
        val settings = SavedSettings(context)
        val client = ServerClient(settings.server ?: return false)
        val hash = client.phoneAppHash() ?: return false
        if (hash == installedHash() || (hash == settings.refusedUpdate && !isAsked)) return false
        if (!context.packageManager.canRequestPackageInstalls()) return false
        onFound()

        val installer = context.packageManager.packageInstaller
        val parameters =
            PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        parameters.setAppPackageName(context.packageName)
        if (Build.VERSION.SDK_INT >= 31) {
            parameters.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
        }
        val id = installer.createSession(parameters)
        try {
            installer.openSession(id).use { session ->
                session.openWrite("app", 0, -1).use { file ->
                    client.downloadPhoneApp { download ->
                        if (copy(download, file) != hash) throw IOException("the file is not whole")
                    }
                    session.fsync(file)
                }
                session.commit(result(hash, isAsked).intentSender)
            }
            return true
        } catch (error: IOException) {
            installer.abandonSession(id)
            throw error
        }
    }

    /** The server gives the hash of its file without the note. */
    private fun installedHash(): String {
        val file = File(context.applicationInfo.sourceDir)
        return InstallerNote.read(file)?.plainFileHash ?: file.inputStream().use { copy(it, null) }
    }

    /** Returns the hash of what it reads. */
    private fun copy(from: InputStream, to: OutputStream?): String {
        val digest = MessageDigest.getInstance("SHA-256")
        val buffer = ByteArray(1 shl 16)
        while (true) {
            val count = from.read(buffer)
            if (count < 0) break
            digest.update(buffer, 0, count)
            to?.write(buffer, 0, count)
        }
        return digest.digest().joinToString("") { "%02x".format(it) }
    }

    private fun result(hash: String, isAsked: Boolean): PendingIntent {
        val intent = Intent(context, UpdateReceiver::class.java)
            .setAction(hash)
            .putExtra(UpdateReceiver.IS_ASKED, isAsked)
        // Android writes the result in it.
        val mutable = if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
        return PendingIntent.getBroadcast(context, 0, intent, mutable or PendingIntent.FLAG_UPDATE_CURRENT)
    }
}
