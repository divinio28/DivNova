package org.divnova.core.engine

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.Course

/** What a learner did stays attached to its notion, in both languages, with the real engine. */
class NotionsTest {
    private val engine = CourseEngine()

    private val texts = listOf(
        // The plural is more frequent in the first version of each course, the singular in the second.
        Triple("cellule", "cellules", listOf(
            "Les cellules sont petites. Les cellules se divisent. La cellule est l'unité de base du vivant.",
            "La cellule est petite. La cellule est l'unité de base du vivant. Le tissu est un ensemble de cellules.",
        )),
        Triple("market", "markets", listOf(
            "The markets are open. The markets grow. A market is a place where goods are sold.",
            "The market is open. A market is a place where goods are sold. A tax is an amount paid to the state.",
        )),
    )

    /** Same as storing: a new notion gets the next number. */
    private fun stored(notions: List<Notion>): List<Notion> {
        var next = notions.maxOf { it.id }
        return notions.map { if (it.id == 0L) it.copy(id = ++next) else it }
    }

    private fun attempt(label: String) = AttemptRecord("x", listOf(label), emptyList(), null, 1u, false, 1)

    private fun Course.right(label: String) = progress(listOf(attempt(label)), 2).notions.sumOf { it.right.toInt() }

    @Test
    fun `a notion keeps its identity when its label changes`() = runBlocking {
        for ((_, plural, versions) in texts) {
            val (before, after) = versions.map { engine.analyze(it) }
            val first = stored(before.notionsAfter(emptyList()))
            assertTrue(first.all { it.current && it.id > 0 })
            val old = first[assertNotNull(before.placeOf(plural, first))]

            val second = stored(after.notionsAfter(first))
            val now = second.single { it.id == old.id }
            assertTrue(now.current)
            assertTrue(second.any { it.id > first.size }, "a new notion gets a new identity")
            assertEquals(second.size, second.map { it.id }.toSet().size)
            assertTrue(second.map { it.id }.containsAll(first.map { it.id }), "nothing known is left out")
            before.close()
            after.close()
        }
    }

    @Test
    fun `progress follows a notion renamed by a new analysis`() = runBlocking {
        for ((name, _, versions) in texts) {
            engine.analyze(versions[1]).use { course ->
                // What an older engine would have stored: another label and other stems.
                val renamed = stored(course.notionsAfter(emptyList())).map { it.copy(label = "x" + it.label, stems = "x" + it.stems) }
                val target = renamed.single { it.label == "x$name" }
                assertEquals(0, course.right(target.label), "lost when only the label counts")
                val labels = course.notionsAfter(renamed).associate { it.id to it.label }
                assertEquals(listOf(name), labelsNow(listOf(target.label), listOf(target.id), labels))
                assertEquals(1, course.right(labels.getValue(target.id)))
            }
        }
    }

    @Test
    fun `an old label finds its notion in another form, or nothing`() = runBlocking {
        for ((name, plural, versions) in texts) {
            engine.analyze(versions[1]).use { course ->
                val notions = course.notionsAfter(emptyList())
                assertEquals(name, notions[assertNotNull(course.placeOf(plural, notions))].label)
                assertNull(course.placeOf("licorne", notions))
            }
        }
    }

    @Test
    fun `labels stored with an answer are the last resort`() {
        val labels = mapOf(1L to "cellule")
        assertEquals(listOf("cellule"), labelsNow(listOf("cellules"), listOf(1), labels))
        assertEquals(listOf("noyau"), labelsNow(listOf("noyau"), listOf(7), labels))
        assertEquals(listOf("noyau"), labelsNow(listOf("noyau"), null, labels))
        // Lists that do not match say nothing sure.
        assertEquals(listOf("a", "b"), labelsNow(listOf("a", "b"), listOf(1), labels))
    }
}
