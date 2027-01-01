package org.divnova.app

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.performScrollToNode
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.divnova.core.design.R
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** A formula that may be misread is shown as printed in the course, in both languages. */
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
    fun inFrench() = compare("fr", "formules_fr.pdf", "1 Mouvement")

    @Test
    fun inEnglish() = compare("en", "formulas_en.pdf", "1 Statistics")

    private fun compare(language: String, file: String, chapter: String) = with(learner) {
        speak(language)
        openLibrary()
        openCourse(importFile(file))
        tap(hasText(chapter))
        waitFor(hasText(text(R.string.lesson_overview)))

        // The lesson quotes the sentence, with the formula drawn from the file.
        val note = hasText(text(R.string.formula_to_check))
        var steps = 0
        while (!found(note)) {
            check(++steps < 12) { "the formula is nowhere in the lesson" }
            tap(hasText(text(R.string.lesson_next)))
            compose.waitForIdle()
        }
        waitFor(hasTestTag("original"))
        capture("32-formula-$language")

        // The text of the page says that it may be wrong.
        tap(hasText(text(R.string.source_page, 1)))
        tap(hasContentDescription(text(R.string.reader_show_text)))
        waitFor(hasText(text(R.string.formulas_to_check)))
        capture("33-formula-text-$language")
    }

    /** Looks for an element in the whole list of the step on the screen. */
    private fun Learner.found(matcher: SemanticsMatcher): Boolean {
        if (shown(hasScrollToNodeAction())) {
            runCatching { compose.onNode(hasScrollToNodeAction()).performScrollToNode(matcher) }
        }
        return shown(matcher)
    }
}
