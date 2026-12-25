package app.familytablet

import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.nio.BufferUnderflowException
import java.nio.ByteBuffer
import java.nio.ByteOrder

/**
 * What the server writes in the app's file for the person who downloads it: see `installer` in
 * `phone_app.rs`. It is beside the signature, which does not cover it, so anyone can change it.
 */
data class InstallerNote(val link: String, val plainFileHash: String) {
    companion object {
        private const val ID = 0x66616d69
        private const val ZIP_END = 0x06054b50
        private const val ZIP_END_BYTES = 22
        private const val LIST_OFFSET_AT = 16
        private const val BLOCK_END_BYTES = 24
        private const val LENGTH_BYTES = 8
        private const val MAX_BLOCK_BYTES = 1L shl 20
        private val BLOCK_MARK = "APK Sig Block 42".toByteArray()

        /** Returns `null` for a file that does not come from the server's page. */
        fun read(apk: File): InstallerNote? = try {
            RandomAccessFile(apk, "r").use(::entry)?.let(::parse)
        } catch (_: IOException) {
            null
        } catch (_: BufferUnderflowException) {
            null
        }

        private fun parse(text: String): InstallerNote? {
            val lines = text.lines()
            return if (lines.size == 2) InstallerNote(lines[0], lines[1]) else null
        }

        private fun entry(apk: RandomAccessFile): String? {
            val end = apk.part(apk.length() - ZIP_END_BYTES, ZIP_END_BYTES)
            if (end.getInt(0) != ZIP_END) return null
            val listOffset = end.getInt(LIST_OFFSET_AT).toLong() and 0xffffffffL
            val blockEnd = apk.part(listOffset - BLOCK_END_BYTES, BLOCK_END_BYTES)
            val length = blockEnd.getLong()
            val mark = ByteArray(BLOCK_MARK.size).also(blockEnd::get)
            if (!mark.contentEquals(BLOCK_MARK) || length !in BLOCK_END_BYTES..MAX_BLOCK_BYTES) return null

            val entries = apk.part(listOffset - length, (length - BLOCK_END_BYTES).toInt())
            while (entries.remaining() >= LENGTH_BYTES) {
                val entryLength = entries.getLong()
                if (entryLength !in Int.SIZE_BYTES..entries.remaining()) return null
                val value = ByteArray(entryLength.toInt() - Int.SIZE_BYTES)
                val id = entries.getInt()
                entries.get(value)
                if (id == ID) return value.decodeToString()
            }
            return null
        }

        private fun RandomAccessFile.part(start: Long, length: Int): ByteBuffer {
            if (start < 0) throw IOException("the file is too short")
            seek(start)
            val bytes = ByteArray(length).also(::readFully)
            return ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
        }
    }
}
