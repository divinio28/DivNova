package org.divnova.core.data

import java.io.File
import java.util.UUID
import kotlin.io.path.createTempDirectory
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/** Stops an import, a deletion and a recovery after each of their steps. */
class CourseFilesTest {
    private val folder = createTempDirectory("courses").toFile()
    private val files = CourseFiles(folder)
    private val id = UUID.randomUUID().toString()
    private val other = UUID.randomUUID().toString()

    @AfterTest
    fun clean() { folder.deleteRecursively() }

    private fun names() = folder.list().orEmpty().sorted()

    private fun restart(vararg stored: String) = CourseFiles(folder).tidy(stored.toSet())

    @Test
    fun `an import stopped before the course is stored leaves nothing`() {
        files.incoming(id).writeText("half")
        assertEquals(emptyList(), restart(other))
        assertEquals(emptyList(), names())
    }

    @Test
    fun `an import stopped after the course is stored is finished`() {
        files.incoming(id).writeText("course")
        assertEquals(emptyList(), restart(id))
        assertEquals("course", files.file(id).readText())
        assertEquals(listOf(id), names())
    }

    @Test
    fun `a deletion stopped before the library forgets the course is undone`() {
        files.incoming(id).writeText("course")
        files.keep(id)
        files.retire(id)
        assertFalse(files.file(id).exists())
        restart(id)
        assertEquals("course", files.file(id).readText())
    }

    @Test
    fun `a deletion stopped after the library forgot the course is finished`() {
        files.incoming(id).writeText("course")
        files.keep(id)
        files.retire(id)
        assertEquals(emptyList(), restart(other))
        assertEquals(emptyList(), names())
    }

    @Test
    fun `a refused deletion gives the document back`() {
        files.incoming(id).writeText("course")
        files.keep(id)
        files.retire(id)
        files.restore(id)
        assertEquals(listOf(id), names())
    }

    @Test
    fun `a complete document without course is reported, never deleted`() {
        files.incoming(id).writeText("course")
        files.keep(id)
        // Even when the library was lost.
        assertEquals(listOf(id), restart())
        assertEquals(listOf(id), restart(other))
        assertEquals("course", files.file(id).readText())
    }

    @Test
    fun `a document whose reading ended the application is not read again`() {
        files.incoming(id).writeText("trap")
        files.keep(id)
        files.attempt(id)
        assertEquals(emptyList(), restart(other))
        assertEquals(emptyList(), names())
        // Unless the course was stored just before.
        files.incoming(id).writeText("course")
        files.keep(id)
        files.attempt(id)
        restart(id)
        assertEquals(listOf(id), names())
    }

    @Test
    fun `documents in use and unknown files are left alone`() {
        files.incoming(id).writeText("course")
        files.keep(id)
        File(folder, "notes.txt").writeText("not ours")
        File(folder, "$other.txt").writeText("not ours")
        // Leftovers never replace a document in use.
        files.incoming(id).writeText("older")
        assertEquals(emptyList(), restart(id))
        assertEquals("course", files.file(id).readText())
        assertEquals(listOf("$other.txt", id, "notes.txt").sorted(), names())
        assertTrue(CourseFiles(File(folder, "missing")).tidy(emptySet()).isEmpty())
    }
}
