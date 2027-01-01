package org.divnova.app

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.divnova.core.engine.ffi.MasteryLevel
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** The timeline of a course, what it leaves open, then exercises answered by touching and dragging. */
@RunWith(AndroidJUnit4::class)
class TimeFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)

    @Before
    fun emptyLibrary() = learner.emptyLibrary()

    @After
    fun followThePhoneAgain() = learner.speak("")

    @Test
    fun aLearnerOrdersEventsInFrench() = study("fr", FRENCH, "les Parisiens prennent la Bastille", R.string.time_relative)

    @Test
    fun aLearnerOrdersEventsInEnglish() = study("en", ENGLISH, "Nicolas Steno described the layers of rock", R.string.time_limit)

    private fun study(language: String, content: String, event: String, open: Int) = with(learner) {
        speak(language)
        openLibrary()
        val course = import("chronologie-$language.txt", content)
        openCourse(course)
        tap(hasText(text(R.string.course_tab_time)))
        waitFor(hasTestTag("time-line"))
        capture("60-timeline-$language")
        val list = compose.onNodeWithTag("timeline")
        list.performScrollToNode(hasText(event, substring = true))
        tap(hasText(event, substring = true))
        waitFor(hasText(text(R.string.source_document)))
        capture("61-timeline-event-$language")
        // What the course does not settle is said, not guessed.
        list.performScrollToNode(hasText(text(open), substring = true))
        capture("62-timeline-open-$language")
        list.performScrollToNode(hasTestTag("time-practise"))
        tap(hasTestTag("time-practise"))

        val seen = mutableSetOf<String>()
        var exercises = 0
        val next = hasText(text(R.string.lesson_next))
        while (exercises < 9) {
            compose.waitUntil(15_000) { shown(hasTestTag("time-exercise")) || shown(hasTestTag("time-results")) }
            if (shown(hasTestTag("time-results"))) break
            compose.waitUntil(15_000) {
                listOf("time-choice-0", "time-order", "time-date-0-0").any { shown(hasTestTag(it)) }
            }
            val kind = when {
                shown(hasTestTag("time-choice-0")) -> "first"
                shown(hasTestTag("time-order")) -> "order"
                else -> "dates"
            }
            if (seen.add(kind)) capture("63-time-$kind-$language")
            when (kind) {
                "first" -> tap(hasTestTag("time-choice-0"))
                "order" -> dragDown()
                else -> repeat(4) { item ->
                    // Three or four events; the last one may be below the screen.
                    if (item < 3 || runCatching { reveal("time-date-3-3") }.isSuccess) {
                        reveal("time-date-$item-$item")
                        tap(hasTestTag("time-date-$item-$item"))
                    }
                }
            }
            compose.onNodeWithTag("time-exercise").performScrollToNode(hasText(text(R.string.exercise_check)))
            tap(hasText(text(R.string.exercise_check)))
            waitFor(hasText(text(R.string.time_solution)))
            compose.onNodeWithTag("time-exercise").performScrollToNode(hasTestTag("time-verdict"))
            if (kind == "order" && seen.add("corrected")) capture("64-time-correction-$language")
            compose.onNodeWithTag("time-exercise").performScrollToNode(next)
            tap(next)
            exercises++
            compose.waitUntil(15_000) { !shown(hasText(text(R.string.time_solution))) }
        }
        assertTrue("$seen after $exercises", "first" in seen && exercises >= 3)
        tap(hasContentDescription(text(R.string.back)))
        waitFor(hasTestTag("timeline"))
        val (_, levels) = runBlocking { courses.timeline(course.id) }
        assertTrue(levels.any { it != MasteryLevel.NOT_STARTED })
    }

    private fun reveal(tag: String) = compose.onNodeWithTag("time-exercise").performScrollToNode(hasTestTag(tag))

    /** Drags the first card under the second one, and checks that they changed places. */
    private fun dragDown() {
        val tops = (0..5).filter { learner.shown(hasTestTag("time-item-$it")) }.associateWith { top(it) }
        val (first, second) = tops.entries.sortedBy { it.value }.map { it.key }
        val distance = top(second) - top(first)
        compose.onNodeWithTag("time-handle-$first").performTouchInput {
            down(center)
            repeat(12) { moveBy(Offset(0f, distance / 10f)) }
            up()
        }
        compose.waitForIdle()
        assertTrue("the card did not move", top(first) > top(second))
    }

    private fun top(item: Int) = compose.onNodeWithTag("time-item-$item").fetchSemanticsNode().positionInRoot.y

    companion object {
        /** Made up for the tests, like the other courses. */
        const val FRENCH = "# La Révolution française\n\nAvant 1789, la société est divisée en trois ordres. " +
            "Louis XVI devient roi en 1774. Les états généraux s'ouvrent le 5 mai 1789 à Versailles. " +
            "Le 14 juillet 1789, les Parisiens prennent la Bastille. La République est proclamée en septembre 1792. " +
            "Deux ans plus tard, Robespierre est renversé. L'Empire dure de 1804 à 1814. " +
            "Le Code civil est promulgué le 21 mars 1804. Louis XVIII revient au pouvoir en 1815."
        const val ENGLISH = "# The study of the Earth\n\nThe Earth formed 4.5 billion years ago. " +
            "The dinosaurs died out 66 million years ago. In 1669, Nicolas Steno described the layers of rock. " +
            "James Hutton presented his theory in 1785. Before 1896, nobody could measure the age of a rock. " +
            "Henri Becquerel discovered radioactivity in 1896. Arthur Holmes published a time scale in 1913."
    }
}
