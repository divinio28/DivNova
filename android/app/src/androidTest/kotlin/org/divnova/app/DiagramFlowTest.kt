package org.divnova.app

import android.os.ParcelFileDescriptor
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pinch
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.divnova.core.design.R
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** The three diagram exercises, from the library to the correction, in French and in English. */
@RunWith(AndroidJUnit4::class)
class DiagramFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun text(id: Int) = compose.activity.getString(id)

    private fun shown(matcher: SemanticsMatcher) = compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty()

    private fun waitFor(matcher: SemanticsMatcher) = compose.waitUntil(15_000) { shown(matcher) }

    /** Scrolls to an element of the page, then taps it. */
    private fun tap(tag: String) {
        waitFor(hasTestTag(tag))
        compose.onNodeWithTag(tag).performScrollTo().performClick()
        compose.waitForIdle()
    }

    private fun capture(name: String) {
        compose.waitForIdle()
        val output = InstrumentationRegistry.getInstrumentation().uiAutomation
            .executeShellCommand("screencap -p /sdcard/Download/divnova-$name.png")
        ParcelFileDescriptor.AutoCloseInputStream(output).use { it.readBytes() }
    }

    private fun openDiagrams() {
        val skip = hasText(text(R.string.onboarding_skip))
        val open = hasText(text(R.string.diagram_open))
        compose.waitUntil(15_000) { shown(skip) || shown(open) }
        if (shown(skip)) compose.onAllNodes(skip).onFirst().performClick()
        waitFor(open)
        compose.onAllNodes(open).onFirst().performClick()
        waitFor(hasText(text(R.string.diagram_origin)))
    }

    /** Language of the exercise, whatever the language of the interface. */
    private fun choose(name: String) = compose.onNode(hasText(name)).performScrollTo().performClick()

    private fun leave() {
        compose.onAllNodes(hasContentDescription(text(R.string.back))).onFirst().performClick()
        waitFor(hasText(text(R.string.diagram_origin)))
    }

    @Test
    fun aLearnerDoesTheThreeExercisesInBothLanguages() {
        openDiagrams()
        for ((name, word, language) in listOf(Triple("Français", "classe", "fr"), Triple("English", "class ", "en"))) {
            choose(name)

            // Find the mistake: by touching the drawing, then with the list. Six in a row change the subject.
            tap("diagram-task-FIND_MISTAKE")
            waitFor(hasText(word, substring = true))
            compose.onNodeWithTag("diagram").performScrollTo().performTouchInput {
                pinch(center - Offset(40f, 0f), center - Offset(160f, 0f), center + Offset(40f, 0f), center + Offset(160f, 0f))
            }
            compose.onNodeWithTag("diagram").performTouchInput { click(center) }
            capture("16-uml-find-$language")
            repeat(6) { round ->
                tap("diagram-class-$round".takeIf { shown(hasTestTag(it)) } ?: "diagram-class-0")
                tap("diagram-check")
                waitFor(hasTestTag("diagram-verdict"))
                compose.onNodeWithTag("diagram").performScrollTo()
                if (round == 0) capture("17-uml-find-corrected-$language")
                tap("diagram-solution")
                assertTrue(shown(hasText(text(R.string.diagram_right_shown))))
                tap("diagram-next")
            }
            leave()

            // Complete: one choice for each hole.
            tap("diagram-task-COMPLETE")
            for (hole in 0..2) tap("diagram-hole-$hole-0")
            compose.onNodeWithTag("diagram").performScrollTo()
            capture("18-uml-complete-$language")
            tap("diagram-check")
            waitFor(hasTestTag("diagram-verdict"))
            compose.onNodeWithTag("diagram").performScrollTo()
            capture("19-uml-complete-corrected-$language")
            leave()

            // Build: a link that can exist, then one that cannot.
            tap("diagram-task-BUILD")
            tap("diagram-kind-0")
            tap("diagram-from-0")
            tap("diagram-from-number-0")
            tap("diagram-to-1")
            tap("diagram-to-number-2")
            tap("diagram-add")
            waitFor(hasTestTag("diagram-added-0"))
            tap("diagram-add")
            waitFor(hasTestTag("diagram-refusal"))
            compose.onNodeWithTag("diagram").performScrollTo()
            capture("20-uml-build-$language")
            tap("diagram-check")
            waitFor(hasTestTag("diagram-verdict"))
            capture("21-uml-build-corrected-$language")
            leave()
        }
    }
}
