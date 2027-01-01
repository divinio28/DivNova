package org.divnova.app

import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.Verdict
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.TimeVerdict
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeNotNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * What a learner did is still there after the application was stopped and started again.
 * scripts/device-check.sh runs `before`, kills the application, then runs `after`, so the
 * two halves are in different processes. Skipped in an ordinary run of the tests.
 */
@RunWith(AndroidJUnit4::class)
class RestartTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)
    private val language = InstrumentationRegistry.getArguments().getString("restart")
    private val choice get() = hasText(if (language == "fr") "Droit · choisie par vous" else "Law · chosen by you")

    @Test
    fun before() {
        assumeNotNull(language)
        with(learner) {
            emptyLibrary()
            speak(language!!)
            openLibrary()
            runBlocking {
                val dated = import("dates.txt", TimeFlowTest.FRENCH)
                val time = courses.nextTimeExercise(dated.id, 0, 1)!!
                courses.recordTimeAnswer(dated.id, time, TimeVerdict(true, emptyList(), emptyList()))
            }
            // The course imported last is shown first: it is the one that gets a subject.
            val course = importFile("digestion_fr.txt")
            runBlocking {
                val step = courses.nextStep(course.id, SessionMode.DIAGNOSTIC, null, 0, 1)!!
                courses.recordAnswer(course.id, step.exercise, Verdict(1, 1), diagnostic = true)
                courses.progress(course.id)
                // One wrong answer in calculation, one right answer about time.
                val exercise = math.next(null, SessionMode.ADAPTIVE, 0, 1, CourseLanguage.FRENCH)!!.exercise
                math.record(exercise, correct = false, diagnostic = false)
                // And one about a diagram.
                val diagram = diagrams.next("uml.composition", SessionMode.ADAPTIVE, 0, 1, CourseLanguage.FRENCH)!!.exercise
                diagrams.record(diagram.activity(), correct = true, missed = emptyList(), diagnostic = false)
                diagram.close()
            }
            tap(hasTestTag("subject"))
            compose.onNodeWithTag("subject-list").performScrollToNode(hasTestTag("subject-law"))
            tap(hasTestTag("subject-law"))
            waitFor(choice)
        }
    }

    @Test
    fun after() {
        assumeNotNull(language)
        // Nothing is set again: neither the language nor the course.
        learner.waitFor(choice)
        // The answer given before still counts.
        runBlocking {
            val all = learner.courses.courses.first()
            assertEquals(2, all.size)
            val course = all.single { it.chosenSubject != null }
            assertEquals(1, learner.courses.progress(course.id).notions.count { it.right > 0u })
            assertEquals(1, learner.math.skills(CourseLanguage.FRENCH).first().count { it.wrong > 0u })
            val drawn = learner.diagrams.skills(CourseLanguage.FRENCH).first()
            // Everything the stored answer practised, and nothing else, was answered right.
            val practised = learner.diagrams.answers().flatMap { it.skills.lines() }.toSet()
            assertTrue("uml.composition" in practised)
            assertEquals(practised, drawn.filter { it.right > 0u && it.wrong == 0u }.map { it.id }.toSet())
            val (_, levels) = learner.courses.timeline(all.single { it.id != course.id }.id)
            assertEquals(2, levels.count { it != MasteryLevel.NOT_STARTED })
        }
        learner.capture("30-after-restart-$language")
    }
}
