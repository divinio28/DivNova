package org.divnova.app

import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.divnova.core.engine.ffi.Course
import org.divnova.core.engine.ffi.ExerciseItem
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.PracticeRequest
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.proof
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** A formula that may be misread is shown as printed and never asked about, in both languages. */
@RunWith(AndroidJUnit4::class)
class FormulaFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)

    @Before
    fun emptyLibrary() = learner.emptyLibrary()

    @After
    fun followThePhoneAgain() = learner.speak("")

    @Test
    fun printedFormulasInFrench() = compare("fr", "formules_fr.pdf", "1 Mouvement")

    @Test
    fun printedFormulasInEnglish() = compare("en", "formulas_en.pdf", "1 Statistics")

    /** A fraction, a fraction in brackets with a power, and a power in letters. */
    @Test
    fun nothingIsAskedAboutFrenchFormulas() =
        blocked("formules_fr.pdf", mapOf("vitesse moyenne" to "d/t", "puissance" to "E/t", "atténuation" to "e−kx"), "trajectoire")

    @Test
    fun nothingIsAskedAboutEnglishFormulas() =
        blocked("formulas_en.pdf", mapOf("arithmetic mean" to "S/n", "interest is" to "r/n", "discount factor" to "e−rt"), "A sample")

    /** Fractions drawn as Word does, and a formula whose signs have no text. */
    @Test
    fun formulasOfWordAreReadOrMarked() = runBlocking {
        val course = learner.courses.open(learner.importFile("like_word.pdf").id)
        val quotes = course.quotes()
        assertTrue(quotes.any { "d/t" in it.text && it.originals.isNotEmpty() })
        assertTrue(quotes.any { "\uFFFD" in it.text && it.originals.isNotEmpty() })
    }

    private fun compare(language: String, file: String, chapter: String) = with(learner) {
        speak(language)
        openLibrary()
        openCourse(importFile(file))
        // The lesson quotes the sentence, with the formula drawn from the file.
        findPrintedFormula(chapter)
        capture("32-formula-$language")

        // The text of the page says that it may be wrong.
        tap(hasText(text(R.string.source_page, 1)))
        tap(hasContentDescription(text(R.string.reader_show_text)))
        waitFor(hasText(text(R.string.formulas_to_check)))
        capture("33-formula-text-$language")
    }

    private fun Course.quotes() = chapters().flatMap { chapterSentences(it.index) }

    private fun blocked(file: String, risky: Map<String, String>, plain: String) = runBlocking {
        val id = learner.importFile(file).id
        val course = learner.courses.open(id)
        val quotes = course.quotes()
        for ((words, formula) in risky) {
            val quote = quotes.first { words in it.text }
            assertTrue(quote.text, formula in quote.text && quote.originals.isNotEmpty())
        }
        assertTrue(quotes.first { plain in it.text }.originals.isEmpty())

        val asked = mutableListOf<ExerciseItem>()
        for (seed in 1L..10L) {
            for (kind in ExerciseKind.entries) {
                val request = PracticeRequest(null, null, listOf(kind), 50u, emptyList(), emptyList(), seed.toULong())
                asked += course.practice(request).exercises
            }
            for (mode in SessionMode.entries) {
                learner.courses.nextStep(id, mode, null, 0, seed)?.let { asked += it.exercise }
            }
        }
        val proofs = asked.flatMap { it.proof }.map { it.full }
        assertTrue("no question at all", proofs.any { plain in it.text })
        assertEquals(emptyList<String>(), proofs.filter { it.originals.isNotEmpty() }.map { it.text })
        for (words in risky.keys) assertTrue(words, proofs.none { words in it.text })
    }
}
