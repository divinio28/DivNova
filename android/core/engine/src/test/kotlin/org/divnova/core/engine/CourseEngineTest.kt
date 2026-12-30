package org.divnova.core.engine

import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNotNull
import kotlin.test.assertTrue
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.ffi.BlockType
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.LinkKind
import org.divnova.core.engine.ffi.WordCoverage

/** Runs the real Rust library through the generated bindings, without any double. */
class CourseEngineTest {
    private val engine = CourseEngine()

    private fun fixture(name: String): File =
        generateSequence(File("").absoluteFile) { it.parentFile }
            .map { File(it, "rust/document-parser/tests/fixtures/$name") }
            .first { it.exists() }

    @Test
    fun `reads a PDF and cites its pages`() = runBlocking {
        engine.open(fixture("cours_latex.pdf")).use { course ->
            assertEquals(2u, course.info().pageCount)
            assertEquals(CourseLanguage.FRENCH, course.info().language)
            val term = course.definitions().single { it.term == "respiration cellulaire" }
            assertEquals(2u, term.termSource.page)
            // Offsets are directly usable on Kotlin strings.
            val page = assertNotNull(course.pageText(2u))
            assertEquals(term.term, page.substring(term.termSource.start.toInt(), term.termSource.end.toInt()))
            assertTrue(course.regions(term.sentence.source).all { it.left < it.right && it.bottom <= 1f })
            assertTrue(assertNotNull(course.page(1u)).blocks.any { it.kind is BlockType.FormulaCandidate })
        }
    }

    @Test
    fun `offsets survive characters outside the basic plane`() = runBlocking {
        engine.analyze("😀 On note 𝑥 ici. La cellule est l'unité du vivant.").use { course ->
            val source = course.definitions().single().termSource
            assertEquals("cellule", course.pageText(1u)!!.substring(source.start.toInt(), source.end.toInt()))
        }
    }

    @Test
    fun `concept sheets carry links and their evidence`() = runBlocking {
        engine.open(fixture("cours_latex.pdf")).use { course ->
            val item = course.concepts(50u).first { it.label == "photosynthèse" }
            val sheet = assertNotNull(course.concept(item.index))
            val link = sheet.links.first { it.kind == LinkKind.REQUIRES }
            assertEquals("chlorophylle", link.toLabel)
            assertEquals("La photosynthèse nécessite la chlorophylle.", link.evidence.text)
        }
    }

    @Test
    fun `questions are answered with passages or with nothing`() = runBlocking {
        engine.open(fixture("two_columns_en.pdf")).use { course ->
            val answer = course.ask("What is pressure?", 3u)
            assertEquals(WordCoverage.FULL, answer.coverage)
            assertEquals("Pressure is the force applied on each unit of area.", answer.passages.first().text)
            assertEquals(WordCoverage.NONE, course.ask("mitochondria", 3u).coverage)
        }
    }

    @Test
    fun `a lesson keeps the whole chapter in order`() = runBlocking {
        engine.open(fixture("cours_latex.pdf")).use { course ->
            for (chapter in course.chapters()) {
                val steps = course.lesson(chapter.index)
                val read = steps.filterIsInstance<LessonStep.Reading>().flatMap { it.quotes }
                assertEquals(course.chapterSentences(chapter.index), read)
            }
            val photosynthesis = course.chapters().first { it.title == "2 La photosynthèse" }
            val steps = course.lesson(photosynthesis.index)
            assertTrue(steps.first() is LessonStep.KeyPoints)
            assertTrue(steps.any { it is LessonStep.NewTerm && it.definition.term == "chlorophylle" })
        }
    }

    @Test
    fun `failures are typed`() = runBlocking<Unit> {
        val broken = File.createTempFile("broken", ".pdf").apply { writeText("%PDF-1.7 broken"); deleteOnExit() }
        assertFailsWith<CoreException.Malformed> { engine.open(broken) }
        assertFailsWith<CoreException.NoText> { engine.analyze("   ") }
        assertFailsWith<CoreException.Io> { engine.open(File("/nowhere.pdf")) }
    }

    @Test
    fun `one course can be read from several coroutines`() = runBlocking<Unit> {
        engine.open(fixture("cours_latex.pdf")).use { course ->
            val answers = List(32) { async { engine.read(course) { ask("noyau", 5u) } } }.awaitAll()
            assertEquals(1, answers.toSet().size)
        }
    }

    @Test
    fun `versions are exposed`() {
        assertEquals(1, engine.interfaceVersion)
        assertTrue(engine.version.isNotEmpty())
    }
}
