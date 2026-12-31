package org.divnova.core.engine

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertIs
import kotlin.test.assertNotEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.DiagramLink
import org.divnova.core.engine.ffi.DiagramLinkKind
import org.divnova.core.engine.ffi.DiagramPreview
import org.divnova.core.engine.ffi.DiagramTarget
import org.divnova.core.engine.ffi.DiagramTask
import org.divnova.core.engine.ffi.diagramLinkNames
import org.divnova.core.engine.ffi.diagramNumbers

/** The diagram exercises as the app uses them, with the real Rust library. */
class DiagramEngineTest {
    private val engine = DiagramEngine()

    @Test
    fun `a touched mistake is recognised in both languages`() = runBlocking {
        for (language in CourseLanguage.entries) for (seed in 0uL..11uL) {
            engine.open(DiagramTask.FIND_MISTAKE, language, seed).use { exercise ->
                val scene = exercise.scene()
                // Touch the middle of every class and of every link, as a finger would.
                val touched = scene.boxes.map { scene.targetAt(it.left + it.width / 2, it.top + it.height / 2, 14f) } +
                    scene.lines.map { line ->
                        val (a, b) = line.points[0] to line.points[1]
                        scene.targetAt((a.x + b.x) / 2, (a.y + b.y) / 2, 14f)
                    }
                val classes = scene.boxes.map { DiagramTarget.Class(it.index) }
                val links = scene.lines.map { DiagramTarget.Link(it.index) }
                assertEquals(classes + links, touched)
                val verdicts = touched.map { exercise.checkTarget(it!!) }
                val right = verdicts.single { it.correct }
                assertEquals(1, right.explanations.size)
                assertEquals(1, right.scene.boxes.count { it.wrong } + right.scene.lines.count { it.wrong })
                assertNotEquals(exercise.solution(), scene)
            }
        }
        assertEquals("agrégation", diagramLinkNames(CourseLanguage.FRENCH)[DiagramLinkKind.AGGREGATION.ordinal])
        assertEquals("aggregation", diagramLinkNames(CourseLanguage.ENGLISH)[DiagramLinkKind.AGGREGATION.ordinal])
    }

    @Test
    fun `nothing is found away from the drawing`() = runBlocking {
        engine.open(DiagramTask.BUILD, CourseLanguage.FRENCH, 0uL).use { exercise ->
            assertNull(exercise.scene().targetAt(-500f, -500f, 14f))
            assertTrue(exercise.linkNames().isEmpty())
        }
    }

    @Test
    fun `holes accept one combination only`() = runBlocking {
        engine.open(DiagramTask.COMPLETE, CourseLanguage.ENGLISH, 3uL).use { exercise ->
            assertEquals(3, exercise.holes().size)
            val accepted = (0 until 64).count { n ->
                exercise.checkChoices(listOf(n % 4, n / 4 % 4, n / 16).map { it.toUInt() }).correct
            }
            assertEquals(1, accepted)
        }
    }

    @Test
    fun `a diagram is built link after link`() = runBlocking {
        engine.open(DiagramTask.BUILD, CourseLanguage.FRENCH, 4uL).use { exercise ->
            val names = exercise.classNames()
            val numbers = diagramNumbers()
            fun link(kind: DiagramLinkKind, from: String, to: String, a: String? = null, b: String? = null): DiagramLink {
                fun position(name: String) = names.indexOf(name).also { check(it >= 0) { name } }.toUInt()
                fun number(text: String?) = text?.let { numbers.indexOf(it).toUInt() }
                return DiagramLink(kind, position(from), position(to), number(a), number(b))
            }
            val links = listOf(
                link(DiagramLinkKind.INHERITANCE, "Lion", "Animal"),
                link(DiagramLinkKind.INHERITANCE, "Perroquet", "Animal"),
                link(DiagramLinkKind.REALIZATION, "Perroquet", "Volant"),
                link(DiagramLinkKind.COMPOSITION, "Zoo", "Enclos", "1", "1..*"),
                link(DiagramLinkKind.AGGREGATION, "Enclos", "Animal", "0..1", "*"),
            )
            for (count in 1..links.size) {
                val drawn = assertIs<DiagramPreview.Drawn>(exercise.preview(links.take(count)))
                assertEquals(count, drawn.scene.lines.size)
            }
            assertTrue(exercise.checkLinks(links).correct)
            val partial = exercise.checkLinks(links.drop(1))
            assertEquals(false, partial.correct)
            assertTrue("Lion" in partial.explanations.single())
            val refused = assertIs<DiagramPreview.Refused>(
                exercise.preview(links + link(DiagramLinkKind.INHERITANCE, "Animal", "Lion")),
            )
            assertTrue("hériterait" in refused.reason)
            assertFailsWith<CoreException.Internal> { exercise.preview(listOf(links[0].copy(from = 99u))) }
            Unit
        }
    }
}
