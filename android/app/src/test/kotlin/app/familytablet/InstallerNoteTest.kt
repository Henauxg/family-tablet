package app.familytablet

import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class InstallerNoteTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val signature = 0x7109871a to "signature"
    private val note = 0x66616d69 to "familytablet:https://famille.example#abc\n0123"

    private fun buffer(size: Int) = ByteBuffer.allocate(size).order(ByteOrder.LITTLE_ENDIAN)

    private fun apk(vararg entries: Pair<Int, String>, lengthError: Long = 0): ByteArray {
        val block = entries.map { (id, value) ->
            buffer(12 + value.length).putLong(4L + value.length).putInt(id).put(value.toByteArray()).array()
        }.fold(ByteArray(0), ByteArray::plus)
        val length = buffer(8).putLong(block.size + 24 + lengthError).array()
        val beforeList = "contents".toByteArray() + length + block + length + "APK Sig Block 42".toByteArray()
        val end = buffer(22).putInt(0x06054b50).putInt(16, beforeList.size).array()
        return beforeList + "list".toByteArray() + end
    }

    private fun read(bytes: ByteArray): InstallerNote? {
        val file: File = folder.newFile()
        file.writeBytes(bytes)
        return InstallerNote.read(file)
    }

    @Test
    fun `the note is found beside the signature`() {
        val expected = InstallerNote("familytablet:https://famille.example#abc", "0123")
        assertEquals(expected, read(apk(signature, note, 0x42726577 to "padding")))
    }

    @Test
    fun `another file has no note`() {
        val files = listOf(
            ByteArray(0),
            ByteArray(100),
            apk(),
            apk(signature),
            apk(note.first to "one line"),
            apk(signature, note, lengthError = 1),
            apk(signature, note, lengthError = 1000),
            apk(signature, note, lengthError = -1000),
            apk(signature, note).drop(1).toByteArray(),
        )
        for ((index, file) in files.withIndex()) {
            assertNull("file $index", read(file))
        }
    }
}
