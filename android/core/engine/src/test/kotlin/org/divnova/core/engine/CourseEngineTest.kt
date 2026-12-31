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
import org.divnova.core.engine.ffi.ExerciseContent
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.LessonStep
import org.divnova.core.engine.ffi.LinkKind
import org.divnova.core.engine.ffi.PracticeRequest
import org.divnova.core.engine.ffi.WordCoverage
import org.divnova.core.engine.ffi.subjects

/** Runs the real Rust library through the generated bindings, without any double. */
class CourseEngineTest {
    private val engine = CourseEngine()

    private fun fixture(name: String): File =
        generateSequence(File("").absoluteFile) { it.parentFile }
            .map { File(it, "rust/document-parser/tests/fixtures/$name") }
            .first { it.exists() }

    @Test
    fun `recognises the subject in both languages and doubts`() = runBlocking {
        val texts = File(fixture("cours_latex.pdf").parentFile, "../../../divcore/tests/subjects")
        for ((name, expected) in listOf(
            "accounting_fr_1" to "accounting", "technology_en_1" to "technology", "none_fr_1" to null, "none_en_1" to null,
        )) {
            engine.analyze(File(texts, "$name.txt").readText()).use { course ->
                val guess = course.subject("")
                assertEquals(expected, guess.subject, name)
                assertTrue(guess.suggestions.size <= 3 && guess.words.size <= 6)
            }
        }
        assertEquals(15, subjects().size)
    }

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
    fun `a lesson explains, reads the whole chapter and checks`() = runBlocking {
        engine.open(fixture("cours_histoire.pdf")).use { course ->
            val relief = course.chapters().single { it.title == "1.1 Le relief" }
            val steps = course.lesson(relief.index, 1uL)
            assertTrue(steps.first() is LessonStep.Overview)
            val notions = steps.filterIsInstance<LessonStep.Notion>().map { it.lesson }
            val plain = notions.single { it.concept.label == "plaine" }
            assertEquals("une étendue plate", plain.parts?.category)
            assertEquals(listOf("altitude"), plain.needs.map { it.label })
            assertEquals(2u, assertNotNull(plain.check).proof.single().full.source.page)
            val read = steps.filterIsInstance<LessonStep.Reading>().flatMap { it.quotes }
            assertEquals(course.chapterSentences(relief.index), read)
            assertTrue(assertNotNull(steps.last() as? LessonStep.Recap).questions.isNotEmpty())
        }
    }

    @Test
    fun `right answers are accepted and wrong ones refused`() = runBlocking {
        engine.open(fixture("cours_histoire.pdf")).use { course ->
            val set = course.practice(request(count = 100u))
            assertEquals(ExerciseKind.entries.size, set.exercises.map { it.content::class }.toSet().size)
            for (exercise in set.exercises) {
                val (right, wrong) = when (val c = exercise.content) {
                    is ExerciseContent.Choice ->
                        Response.Option(c.correct.toInt()) to Response.Option((c.correct.toInt() + 1) % c.options.size)
                    is ExerciseContent.TrueFalse -> Response.Truth(c.truth) to Response.Truth(!c.truth)
                    is ExerciseContent.FillBlanks -> answers(c.answers)
                    is ExerciseContent.Matching -> answers(c.answers)
                }
                assertTrue(exercise.isComplete(right) && exercise.grade(right).correct)
                assertTrue(!exercise.grade(wrong).correct)
                assertTrue(!exercise.isComplete(null))
                // Every correction can be opened at its page.
                for (clue in exercise.proof) {
                    val source = clue.full.source
                    val page = assertNotNull(course.pageText(source.page))
                    val written = page.substring(source.start.toInt(), source.end.toInt()).replace(Regex("\\s+"), " ")
                    assertEquals(clue.full.text, written)
                }
            }
        }
    }

    private fun answers(right: List<UInt>): Pair<Response, Response> {
        val chosen = right.withIndex().associate { it.index to it.value.toInt() }
        return Response.Pairs(chosen) to Response.Pairs(chosen + mapOf(0 to chosen.getValue(1), 1 to chosen.getValue(0)))
    }

    private fun request(count: UInt, kinds: List<ExerciseKind> = emptyList(), weak: List<String> = emptyList()) =
        PracticeRequest(null, null, kinds, count, weak, emptyList(), 1uL)

    @Test
    fun `a set of problems has a full plan and no invented question`() = runBlocking {
        engine.open(fixture("sujets_examen.pdf")).use { course ->
            assertEquals(15, course.chapters().count { it.title.orEmpty().startsWith("PROBLEME") })
            assertEquals(0u, course.practice(request(count = 10u)).available)
        }
    }

    @Test
    fun `practice follows the wishes and the mistakes of the learner`() = runBlocking {
        engine.open(fixture("cours_histoire.pdf")).use { course ->
            val matching = course.practice(request(count = 5u, kinds = listOf(ExerciseKind.MATCHING)))
            assertTrue(matching.exercises.isNotEmpty())
            assertTrue(matching.exercises.all { it.content is ExerciseContent.Matching })
            val weak = course.practice(request(count = 1u, weak = listOf("barrage")))
            assertTrue("barrage" in weak.exercises.single().notions)
        }
    }

    @Test
    fun `file names become readable titles`() {
        assertEquals("Sujet Cepe Et Correction", titleFromFileName("731536286-Sujet-Cepe-Et-Correction.pdf"))
        assertEquals("NextIdea - Formation 01 - Cours complet", titleFromFileName("NextIdea - Formation 01 - Cours complet.pdf"))
        assertEquals("2024 maths 6e", titleFromFileName("2024_maths_6e.pdf"))
        assertEquals(null, titleFromFileName(".pdf"))
        assertEquals("Mon cours", cleanTitle("  Mon \n cours "))
        assertEquals(null, cleanTitle("   "))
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
        assertEquals(2, engine.interfaceVersion)
        assertTrue(engine.version.isNotEmpty())
    }
}
