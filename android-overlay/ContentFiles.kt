package app.moodist.player

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import java.io.File
import java.util.UUID

/**
 * Bridges the content:// URIs returned by the Android system pickers to real
 * files, so the Rust side can import sounds and save notes.
 */
object ContentFiles {
    @JvmStatic
    fun copyToCache(context: Context, uriString: String): String? {
        return try {
            val uri = Uri.parse(uriString)
            val resolver = context.contentResolver
            val name = displayName(context, uri) ?: "import"
            val extension = name.substringAfterLast('.', "").lowercase().ifEmpty {
                extensionFromMime(resolver.getType(uri))
            }
            val destination = File(context.cacheDir, "import-${UUID.randomUUID()}.$extension")

            resolver.openInputStream(uri)?.use { input ->
                destination.outputStream().use { output -> input.copyTo(output) }
            } ?: return null

            destination.absolutePath
        } catch (error: Exception) {
            null
        }
    }

    @JvmStatic
    fun writeText(context: Context, uriString: String, contents: String): Boolean {
        return try {
            val stream = context.contentResolver.openOutputStream(Uri.parse(uriString))
                ?: return false
            stream.use { output -> output.write(contents.toByteArray(Charsets.UTF_8)) }
            true
        } catch (error: Exception) {
            false
        }
    }

    private fun displayName(context: Context, uri: Uri): String? {
        context.contentResolver
            .query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) return cursor.getString(0)
            }
        return uri.lastPathSegment
    }

    private fun extensionFromMime(mime: String?): String = when (mime) {
        "audio/mpeg" -> "mp3"
        "audio/mp4", "audio/aac", "audio/x-m4a" -> "m4a"
        "audio/wav", "audio/x-wav" -> "wav"
        "audio/ogg" -> "ogg"
        "audio/flac", "audio/x-flac" -> "flac"
        else -> "mp3"
    }
}
