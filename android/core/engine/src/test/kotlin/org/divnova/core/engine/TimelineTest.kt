package org.divnova.core.engine

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.OpenDate
import org.divnova.core.engine.ffi.TimeTask
import org.divnova.core.engine.ffi.checkTime

class TimelineTest {
    private val engine = CourseEngine()

    private val history = """
        La Révolution française

        I. La fin de l'Ancien Régime

        Louis XVI devient roi en 1774. Le 14 juillet 1789, les Parisiens prennent la Bastille. La République est proclamée en septembre 1792. Deux ans plus tard, Robespierre est renversé. L'Empire dure de 1804 à 1814. Le roi Louis XVIII revient en 1815.
    """.trimIndent()

    @Test
    fun eventsAreInOrderWithTheirExactSentence(): Unit = runBlocking {
        engine.analyze(history).use { course ->
            val time = engine.read(course) { timeline() }
            assertEquals(
                listOf("en 1774", "Le 14 juillet 1789", "en septembre 1792", "de 1804 à 1814", "en 1815"),
                time.events.map { it.date },
            )
            assertEquals("les Parisiens prennent la Bastille", time.events[1].label)
            // Positions in the page are counted as Kotlin counts characters.
            time.events.forEach { event ->
                val page = course.pageText(event.quote.source.page)!!
                val text = page.substring(event.quote.source.start.toInt(), event.quote.source.end.toInt())
                assertTrue(text.contains(event.date), text)
            }
            assertTrue(time.events[3].period)
            assertEquals(OpenDate.RELATIVE, time.unplaced.single().why)
            assertEquals(2u, time.unplaced.single().after)
        }
    }

    @Test
    fun exercisesAreCorrectedAndRemembered(): Unit = runBlocking {
        engine.analyze(history).use { course ->
            val past = mutableListOf<AttemptRecord>()
            val tasks = mutableSetOf<TimeTask>()
            while (true) {
                val e = engine.read(course) { timeExercise(past, past.size.toUInt(), 0, 5u) } ?: break
                tasks += e.task
                val answer = if (e.task == TimeTask.FIRST) e.answer.take(1) else e.answer
                val verdict = checkTime(e.task, e.answer, answer)!!
                assertTrue(verdict.right)
                if (e.task == TimeTask.ORDER) {
                    val wrong = checkTime(e.task, e.answer, e.answer.reversed())!!
                    assertFalse(wrong.right)
                    assertEquals(e.items.size - 1, wrong.gaps.size)
                }
                assertNull(checkTime(e.task, e.answer, emptyList()))
                past += AttemptRecord(e.id, e.items.map { it.key }, emptyList(), e.activity.kind, e.difficulty, false, past.size * 60_000L)
            }
            assertEquals(TimeTask.entries.toSet(), tasks)
            val levels = engine.read(course) { timeLevels(past) }
            assertEquals(engine.read(course) { timeline() }.events.size, levels.size)
            assertTrue(levels.any { it.ordinal > 1 })
        }
    }

    /** The gap from the formation of the Earth to the dinosaurs does not fit in 32 bits. */
    @Test
    fun geologicalGapsAreNotCut(): Unit = runBlocking {
        engine.analyze("The Earth formed 4.5 billion years ago. The dinosaurs died out 66 million years ago. In 1669, Nicolas Steno described the layers of rock.").use { course ->
            val gaps = engine.read(course) { timeline() }.events.map { approximateYears(it.yearsSincePrevious.toLong()) }
            assertEquals(listOf("0 YEARS", "4.4 BILLIONS", "66 MILLIONS"), gaps.map { "${it.number.toPlainString()} ${it.unit}" })
        }
        assertEquals(listOf("9999", "10000", "13000"), listOf(9_999L, 10_004L, 12_600L).map { approximateYears(it).number.toPlainString() })
        assertEquals(YearUnit.MILLIONS, approximateYears(999_999).unit)
    }

    @Test
    fun aCourseWithoutDatesSaysSo(): Unit = runBlocking {
        engine.analyze("La cellule est l'unité du vivant. Le noyau contient l'ADN.").use { course ->
            val time = engine.read(course) { timeline() }
            assertTrue(time.events.isEmpty() && time.unplaced.isEmpty() && time.sequences.isEmpty() && !time.exercises)
            assertNull(engine.read(course) { timeExercise(emptyList(), 0u, 0, 1u) })
        }
    }
}
