package org.divnova.app

import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** A diagnostic, a session that follows from it, then progress by notion and by subject, in both languages. */
@RunWith(AndroidJUnit4::class)
class ProgressFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)

    @Before
    fun emptyLibrary() = learner.emptyLibrary()

    @After
    fun followThePhoneAgain() = learner.speak("")

    @Test
    fun aLearnerProgressesInFrench() = study("fr", "digestion_fr.txt", "markets_en.txt", "Découverte", "Pas encore vu")

    @Test
    fun aLearnerProgressesInEnglish() = study("en", "markets_en.txt", "digestion_fr.txt", "Discovery", "Not met yet")

    private fun study(language: String, file: String, untouched: String, discovery: String, notMet: String) = with(learner) {
        speak(language)
        openLibrary()
        importFile(untouched)
        val course = importFile(file)
        // Two subjects, so that one can move without the other.
        runBlocking {
            courses.courses.first().forEach { courses.chooseSubject(it.id, if (it.id == course.id) "computing" else "mathematics") }
        }
        tap(hasText(text(R.string.progress_title)))
        waitFor(hasTestTag("subjects"))
        waitFor(hasText(notMet))
        tap(hasText(course.title))

        // Diagnostic: the questions follow the answers, and nothing is explained first.
        tap(hasText(text(R.string.course_tab_progress)))
        waitFor(hasText(text(R.string.progress_start_title)))
        capture("40-progress-start-$language")
        tap(hasTestTag("start-diagnostic"))
        var questions = 0
        while (questions < 15) {
            compose.waitUntil(15_000) {
                shown(hasTestTag("session-results")) || shown(hasText(text(R.string.practice_position, questions + 1, 12), substring = false)) ||
                    shown(hasText(text(R.string.exercise_check)))
            }
            if (shown(hasTestTag("session-results"))) break
            waitFor(hasText(text(R.string.reason_diagnostic)))
            answer("session")
            questions++
            if (questions == 1) capture("41-diagnostic-correction-$language")
            tap(hasText(text(R.string.lesson_next)))
            compose.waitUntil(15_000) { !shown(hasText(text(R.string.exercise_proof))) }
        }
        assertTrue("$questions questions", questions in 5..12)
        capture("42-diagnostic-results-$language")
        tap(hasText(text(R.string.lesson_finish)))

        // The state of the course, from the answers.
        waitFor(hasTestTag("start-session"))
        waitFor(hasText(discovery, substring = true))
        capture("43-progress-$language")

        // The session starts with what was missed, with what to know first.
        tap(hasTestTag("start-session"))
        compose.waitUntil(15_000) { shown(hasText(text(R.string.reason_mistake))) || shown(hasText(text(R.string.reason_deepen))) }
        capture("44-session-$language")
        if (shown(hasText(text(R.string.session_ready)))) tap(hasText(text(R.string.session_ready)))
        answer("session")
        capture("45-session-correction-$language")
        tap(hasContentDescription(text(R.string.back)))

        // History, and the same state after the screen is built again.
        compose.activityRule.scenario.recreate()
        waitFor(hasTestTag("progress"))
        compose.onNodeWithTag("progress").performScrollToNode(hasText(text(R.string.progress_history)))
        capture("46-progress-history-$language")
        tap(hasContentDescription(text(R.string.back)))

        // One subject has moved, the other has not.
        waitFor(hasTestTag("subjects"))
        capture("47-subjects-$language")
        val skills = runBlocking { courses.skills.first() }
        assertTrue(skills.isNotEmpty() && skills.all { it.courseId == course.id })
        assertEquals(questions + 1, runBlocking { courses.days(course.id) }.sumOf { it.total })
        waitFor(hasText(notMet))
    }
}
