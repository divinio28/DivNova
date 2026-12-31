package org.divnova.app

import android.util.Log
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.runBlocking
import org.divnova.core.data.CourseEntity
import org.divnova.core.design.R
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.Quote
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.StepReason
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The whole progression with courses written by real teachers, fetched by
 * scripts/fetch-real-pdfs.sh and never stored in the project. Skipped without them.
 * Their pages are not captured: the log of the checks is public.
 */
@RunWith(AndroidJUnit4::class)
class RealPdfTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)

    @Before
    fun emptyLibrary() = learner.emptyLibrary()

    @After
    fun followThePhoneAgain() = learner.speak("")

    @Test
    fun aFrenchCourse() = follow("fr", "real_fr.pdf")

    @Test
    fun anEnglishCourse() = follow("en", "real_en.pdf")

    private fun follow(language: String, file: String) = with(learner) {
        assumeTrue("$file was not fetched", file in InstrumentationRegistry.getInstrumentation().context.assets.list("").orEmpty())
        speak(language)
        openLibrary()
        val started = System.currentTimeMillis()
        val course = importFile(file)
        val importMs = System.currentTimeMillis() - started
        val notions = runBlocking { courses.progress(course.id) }.notions
        assertTrue("${notions.size} notions", notions.size >= 5)

        // Diagnostic, on the screen.
        tap(hasText(course.title))
        tap(hasText(text(R.string.course_tab_progress)))
        tap(hasTestTag("start-diagnostic"))
        var questions = 0
        while (questions < 15) {
            compose.waitUntil(30_000) { shown(hasTestTag("session-results")) || shown(hasText(text(R.string.exercise_check))) }
            if (shown(hasTestTag("session-results"))) break
            answer("session")
            questions++
            if (questions == 1) openItsPage(course)
            tap(hasText(text(R.string.lesson_next)))
            compose.waitUntil(30_000) { !shown(hasText(text(R.string.exercise_proof))) }
        }
        assertEquals(minOf(12, notions.size), questions)
        tap(hasText(text(R.string.lesson_finish)))
        waitFor(hasTestTag("start-session"))

        runBlocking {
            // Kept, and turned into levels and review dates.
            assertEquals(questions, courses.days(course.id).sumOf { it.total })
            val met = courses.progress(course.id).notions.filter { it.level != MasteryLevel.NOT_STARTED }
            assertTrue(met.size >= questions)
            assertTrue(met.all { it.nextReview != null })
            // What follows starts from the mistakes, explained first.
            val step = courses.nextStep(course.id, SessionMode.ADAPTIVE, null, 0, 1)!!
            if (met.any { it.weak }) {
                assertEquals(StepReason.MISTAKE, step.reason)
                listOfNotNull(step.before?.definition).forEach { exact(course, it) }
            }
            Log.i("DivNovaRealPdf", "$language pages=${course.pageCount} notions=${notions.size} questions=$questions importMs=$importMs")
        }
        println("REAL PDF $language pages=${course.pageCount} notions=${notions.size} questions=$questions importMs=$importMs")
    }

    /** The correction names a page; opening it shows the document. */
    private fun Learner.openItsPage(course: CourseEntity) {
        val page = (1..course.pageCount).map { hasText(text(R.string.source_page, it)) }
            .reduce { all, one -> SemanticsMatcher("a page of the course") { all.matches(it) || one.matches(it) } }
        compose.onNodeWithTag("session").performScrollToNode(page)
        tap(page)
        compose.waitUntil(30_000) { !shown(hasTestTag("session")) }
        tap(hasContentDescription(text(R.string.back)))
        waitFor(hasTestTag("session"))
    }

    private suspend fun Learner.exact(course: CourseEntity, quote: Quote) {
        val text = courses.engine.read(courses.open(course.id)) { pageText(quote.source.page) }!!
        val found = text.substring(quote.source.start.toInt(), quote.source.end.toInt())
        // Words cut at the end of a line are joined in the quotation.
        fun letters(s: String) = s.filter { it.isLetterOrDigit() }
        assertEquals(letters(quote.text), letters(found))
    }
}
