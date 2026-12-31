package org.divnova.app

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.divnova.core.engine.MathEngine
import org.divnova.core.engine.ffi.CourseLanguage
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** An example, a mistake, its explanation, a similar exercise solved, and a problem in several questions. */
@RunWith(AndroidJUnit4::class)
class MathFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)

    @Before
    fun emptyLibrary() = learner.emptyLibrary()

    @After
    fun followThePhoneAgain() = learner.speak("")

    @Test
    fun aLearnerCalculatesInFrench() = calculate("fr", "Équations avec fractions")

    @Test
    fun aLearnerCalculatesInEnglish() = calculate("en", "Equations with fractions")

    private fun reveal(list: String, matcher: SemanticsMatcher) {
        learner.waitFor(hasTestTag(list))
        compose.onNodeWithTag(list).performScrollToNode(matcher)
    }

    private fun calculate(language: String, skill: String) = with(learner) {
        speak(language)
        openLibrary()
        tap(hasText(text(R.string.math_open)))
        waitFor(hasTestTag("math-skills"))
        capture("50-math-skills-$language")
        val before = runBlocking { math.answers().size }

        // A skill never met starts with a solved example.
        reveal("math-skills", hasText(skill))
        tap(hasText(skill))
        compose.waitUntil(15_000) { shown(hasText(text(R.string.math_example))) || shown(hasTestTag("math-answer")) }
        if (shown(hasText(text(R.string.math_example)))) {
            capture("51-math-example-$language")
            reveal("math-exercise", hasText(text(R.string.math_example_ready)))
            tap(hasText(text(R.string.math_example_ready)))
        }

        // A mistake is explained, and counts once.
        waitFor(hasTestTag("math-answer"))
        compose.onNodeWithTag("math-answer").performTextInput("123456")
        tap(hasText(text(R.string.math_check)))
        waitFor(hasText(text(R.string.math_wrong)))
        capture("52-math-mistake-$language")
        reveal("math-exercise", hasText(text(R.string.math_show_solution)))
        tap(hasText(text(R.string.math_show_solution)))
        waitFor(hasText(text(R.string.math_steps)))
        capture("53-math-solution-$language")
        val missed = runBlocking { math.answers() }
        assertEquals(before + 1, missed.size)
        assertTrue(missed.last().missed.isNotEmpty())

        // The similar exercise is known from the one before: its solution can be typed.
        reveal("math-exercise", hasText(text(R.string.math_similar)))
        tap(hasText(text(R.string.math_similar)))
        waitFor(hasText(text(R.string.math_reason_similar)))
        val similar = runBlocking { MathEngine().similar(missed.last().exerciseId) }!!
        compose.onNodeWithTag("math-answer").performTextInput(similar.parts.single().solution)
        tap(hasText(text(R.string.math_check)))
        waitFor(hasText(text(R.string.math_right)))
        capture("54-math-right-$language")
        val answers = runBlocking { math.answers() }
        assertEquals(before + 2, answers.size)
        assertEquals("", answers.last().missed)

        // Nothing is lost when the screen is built again, then the level shows on the list.
        compose.activityRule.scenario.recreate()
        waitFor(hasText(text(R.string.math_right)))
        tap(hasContentDescription(text(R.string.back)))
        val state = runBlocking { math.skills(if (language == "fr") CourseLanguage.FRENCH else CourseLanguage.ENGLISH).first() }
            .single { it.name == skill }
        assertTrue(state.right >= 1u && state.wrong >= 1u)
        reveal("math-skills", hasText(text(R.string.progress_answers, state.right.toInt(), (state.right + state.wrong).toInt())))
        capture("55-math-levels-$language")

        // A problem asks one question at a time.
        reveal("math-skills", hasTestTag("skill-problem.sharing"))
        tap(hasTestTag("skill-problem.sharing"))
        compose.waitUntil(15_000) { shown(hasText(text(R.string.math_example))) || shown(hasTestTag("math-answer")) }
        if (shown(hasText(text(R.string.math_example)))) {
            reveal("math-exercise", hasText(text(R.string.math_example_ready)))
            tap(hasText(text(R.string.math_example_ready)))
        }
        waitFor(hasText(text(R.string.math_question, 1, 2)))
        assertTrue(!shown(hasText(text(R.string.math_question, 2, 2))))
        reveal("math-exercise", hasText(text(R.string.math_show_solution)))
        tap(hasText(text(R.string.math_show_solution)))
        reveal("math-exercise", hasText(text(R.string.math_question, 2, 2)))
        capture("56-math-problem-$language")
        tap(hasContentDescription(text(R.string.back)))
        waitFor(hasTestTag("math-skills"))
    }
}
