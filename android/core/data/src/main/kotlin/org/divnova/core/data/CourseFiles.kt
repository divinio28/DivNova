package org.divnova.core.data

import java.io.File
import java.io.IOException
import java.util.UUID

/**
 * Documents of the library, one file for each course, named after it. A file being imported
 * or deleted has another ending, so that an interruption at any moment leaves something that
 * [tidy] understands. What it does not understand is never deleted here.
 */
class CourseFiles(private val folder: File) {

    fun file(id: String): File = File(folder, id)

    /** Where the document is copied and read before the course exists. */
    fun incoming(id: String): File {
        folder.mkdirs()
        return File(folder, id + INCOMING)
    }

    /** The course is stored: its document takes its place. */
    fun keep(id: String) = move(File(folder, id + INCOMING), file(id))

    /** The course is about to be removed from the library. */
    fun retire(id: String) {
        if (file(id).exists()) move(file(id), File(folder, id + RETIRED))
    }

    /** The course is still in the library after all. */
    fun restore(id: String) {
        val retired = File(folder, id + RETIRED)
        if (retired.exists() && !file(id).exists()) move(retired, file(id))
    }

    /** Removes what an import or a deletion left. */
    fun drop(id: String) {
        listOf(INCOMING, RETIRED, TRIED).forEach { File(folder, id + it).delete() }
    }

    /**
     * Puts the folder in order after an interruption. [stored] holds the courses of the library.
     * Returns the documents that belong to no course although their copy was complete:
     * they may be the only trace of a course, so the caller must read them before deciding.
     */
    fun tidy(stored: Set<String>): List<String> {
        val unknown = mutableListOf<String>()
        for (found in folder.listFiles().orEmpty().sortedBy { it.name }) {
            val id = found.name.substringBefore('.')
            if (!isCourse(id) || !found.isFile) continue
            when (found.name.removePrefix(id)) {
                // Stored, then interrupted before its document took its place.
                INCOMING -> if (id in stored && !file(id).exists()) keep(id) else found.delete()
                // Interrupted before the library forgot the course, or just after.
                RETIRED -> if (id in stored && !file(id).exists()) restore(id) else found.delete()
                // Reading it ended the application last time.
                TRIED -> if (id in stored && !file(id).exists()) move(found, file(id)) else found.delete()
                "" -> if (id !in stored) unknown += id
            }
        }
        return unknown
    }

    /** Document found by [tidy], about to be read. If that ends the application, it is not read again. */
    fun attempt(id: String): File = File(folder, id + TRIED).also { move(file(id), it) }

    /** The document found is a course again. */
    fun adopt(id: String) = move(File(folder, id + TRIED), file(id))

    private fun move(from: File, to: File) {
        if (!from.renameTo(to)) throw IOException("cannot move a document")
    }

    private fun isCourse(name: String) = runCatching { UUID.fromString(name).toString() == name }.getOrDefault(false)

    private companion object {
        const val INCOMING = ".part"
        const val RETIRED = ".gone"
        const val TRIED = ".try"
    }
}
