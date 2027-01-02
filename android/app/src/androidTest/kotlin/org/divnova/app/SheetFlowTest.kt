package org.divnova.app

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** An exam paper: its own questions are done, compared with its own solutions, and remembered. */
@RunWith(AndroidJUnit4::class)
class SheetFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)

    @Before
    fun emptyLibrary() = learner.emptyLibrary()

    @After
    fun followThePhoneAgain() = learner.speak("")

    @Test
    fun anExamIsDoneInFrench() = exam("fr", "sujet.txt", FRENCH, "540000", "Il baisse")

    @Test
    fun anExamIsDoneInEnglish() = exam("en", "paper.txt", ENGLISH, "540000", "It falls")

    private fun reveal(matcher: SemanticsMatcher) {
        learner.waitFor(hasTestTag("sheet-exercise"))
        compose.onNodeWithTag("sheet-exercise").performScrollToNode(matcher)
    }

    private fun press(tag: String) {
        reveal(hasTestTag(tag))
        learner.tap(hasTestTag(tag))
        compose.waitForIdle()
    }

    /** The same exercise with other numbers: done twice, then back to the one of the document. */
    private fun variant(language: String) = with(learner) {
        press("sheet-vary")
        waitFor(hasTestTag("variant-statement"))
        capture("85-variant-$language")
        write("variant-answer", "1")
        compose.onNodeWithTag("sheet-variant").performScrollToNode(hasTestTag("variant-reveal"))
        tap(hasTestTag("variant-reveal"))
        waitFor(hasTestTag("variant-solution"))
        compose.onNodeWithTag("sheet-variant").performScrollToNode(hasTestTag("variant-wrong"))
        capture("86-variant-solution-$language")
        tap(hasTestTag("variant-wrong"))
        waitFor(hasText(text(R.string.sheet_marked_again)))
        compose.onNodeWithTag("sheet-variant").performScrollToNode(hasTestTag("variant-again"))
        tap(hasTestTag("variant-again"))
        waitFor(hasTestTag("variant-give-up"))
        tap(hasContentDescription(text(R.string.back)))
        waitFor(hasTestTag("sheet-exercise"))
    }

    private fun exam(language: String, file: String, content: String, number: String, solution: String) = with(learner) {
        speak(language)
        openLibrary()
        val course = import(file, content)
        openCourse(course)
        tap(hasText(text(R.string.course_tab_practice)))
        waitFor(hasTestTag("sheet-open"))
        capture("80-sheet-offer-$language")
        tap(hasTestTag("sheet-open"))
        waitFor(hasTestTag("sheet-0"))
        capture("81-sheet-list-$language")

        // A number equal to the one of the solution is right, whatever its spaces.
        tap(hasTestTag("sheet-0"))
        reveal(hasTestTag("sheet-answer"))
        write("sheet-answer", number)
        press("sheet-reveal")
        waitFor(hasText(text(R.string.exercise_correct)))
        reveal(hasTestTag("sheet-next"))
        capture("82-sheet-number-$language")
        variant(language)
        press("sheet-next")

        // Words are compared by the learner, with the solution of the document.
        reveal(hasTestTag("sheet-answer"))
        write("sheet-answer", "?")
        press("sheet-reveal")
        reveal(hasText(solution, substring = true))
        waitFor(hasText(text(R.string.sheet_compare)))
        capture("83-sheet-compare-$language")
        press("sheet-wrong")
        waitFor(hasText(text(R.string.sheet_marked_again)))
        press("sheet-next")

        // A wrong choice is recognised.
        press("sheet-option-0")
        press("sheet-reveal")
        waitFor(hasText(text(R.string.sheet_marked_again)))
        press("sheet-next")

        // Without a solution, nothing is marked.
        reveal(hasTestTag("sheet-answer"))
        write("sheet-answer", "?")
        press("sheet-reveal")
        waitFor(hasText(text(R.string.sheet_no_solution_text)))
        assertTrue(!shown(hasTestTag("sheet-right")))
        press("sheet-next")
        waitFor(hasTestTag("sheet-list"))
        capture("84-sheet-done-$language")
        val states = runBlocking { courses.worksheet(course.id) }.map { it.second }
        assertEquals(listOf(true, false, false, null), states)

        // The list still knows it when the screen is built again.
        compose.activityRule.scenario.recreate()
        waitFor(hasText(text(R.string.sheet_done)))
        assertTrue(shown(hasText(text(R.string.sheet_again))))
        tap(hasContentDescription(text(R.string.back)))
        waitFor(hasTestTag("sheet-open"))
    }

    private companion object {
        const val FRENCH = "Problème : Un marchand achète 12 sacs à 45 000 ariary le sac.\n\n" +
            "Question 1 : Calcule le prix des 12 sacs.\n\nQuestion 2 : Que devient ce prix si un sac est offert ?\n\n" +
            "Question 3 : Quel sac est vide ? (a) le premier (b) le dernier\n\nQuestion 4 : Pourquoi ce prix est-il élevé ?\n\n" +
            "Corrigé\n\nRéponse 1 : 12 × 45 000 = 540 000 ariary.\n\nRéponse 2 : Il baisse de 45 000 ariary.\n\nRéponse 3 : (b) le dernier\n"
        const val ENGLISH = "Problem: A merchant buys 12 bags for 45 000 ariary each.\n\n" +
            "Question 1: Calculate the price of the 12 bags.\n\nQuestion 2: What does the price become if one bag is free?\n\n" +
            "Question 3: Which bag is empty? (a) the first (b) the last\n\nQuestion 4: Why is this price high?\n\n" +
            "Solutions\n\nAnswer 1: 12 × 45 000 = 540 000 ariary.\n\nAnswer 2: It falls by 45 000 ariary.\n\nAnswer 3: (b) the last\n"
    }
}
