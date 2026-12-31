package org.divnova.app

import android.app.Activity
import android.app.Instrumentation.ActivityResult
import android.content.Intent
import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.test.espresso.intent.Intents
import androidx.test.espresso.intent.Intents.intending
import androidx.test.espresso.intent.matcher.IntentMatchers.hasAction
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The path of a learner, with real PDF files: import, plan, lesson, quoted page, exercises, notions,
 * question, renaming, deletion. Only the file picker of Android is replaced.
 */
@RunWith(AndroidJUnit4::class)
class CourseFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val courses get() = (compose.activity.application as DivNovaApplication).container.courses

    @Before
    fun prepare() {
        runBlocking { courses.courses.first().forEach { courses.delete(it.id) } }
        Intents.init()
    }

    @After
    fun release() = Intents.release()

    private fun text(id: Int, vararg arguments: Any) = compose.activity.getString(id, *arguments)

    private fun waitFor(matcher: SemanticsMatcher) = compose.waitUntil(15_000) {
        compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty()
    }

    private fun tap(matcher: SemanticsMatcher) {
        waitFor(matcher)
        val node = compose.onAllNodes(matcher).onFirst()
        // Tabs and long cards may be partly outside a small screen.
        runCatching { node.performScrollTo() }
        node.performClick()
    }

    private fun back() = tap(hasContentDescription(text(R.string.back)))

    /** Kept on the device after the app is removed, so that CI can collect it. */
    private fun capture(name: String) {
        compose.waitForIdle()
        val output = instrumentation.uiAutomation.executeShellCommand("screencap -p /sdcard/Download/divnova-$name.png")
        ParcelFileDescriptor.AutoCloseInputStream(output).use { it.readBytes() }
    }

    private fun skipOnboarding() {
        val skip = hasText(text(R.string.onboarding_skip))
        val empty = hasText(text(R.string.library_empty_title))
        compose.waitUntil(15_000) {
            listOf(skip, empty).any { compose.onAllNodes(it).fetchSemanticsNodes().isNotEmpty() }
        }
        if (compose.onAllNodes(skip).fetchSemanticsNodes().isNotEmpty()) {
            capture("01-onboarding")
            tap(skip)
        }
        waitFor(empty)
    }

    private fun import(asset: String) {
        val pdf = File(compose.activity.cacheDir, asset)
        instrumentation.context.assets.open(asset).use { input -> pdf.outputStream().use { input.copyTo(it) } }
        intending(hasAction(Intent.ACTION_OPEN_DOCUMENT))
            .respondWith(ActivityResult(Activity.RESULT_OK, Intent().setData(Uri.fromFile(pdf))))
        skipOnboarding()
        tap(hasText(text(R.string.library_import)))
    }

    /** Brings an element of a long screen into view. */
    private fun reveal(matcher: SemanticsMatcher) {
        waitFor(hasScrollToNodeAction())
        compose.onNode(hasScrollToNodeAction()).performScrollToNode(matcher)
    }

    private fun shown(matcher: SemanticsMatcher) = compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty()

    /** Picks the first option, checks it, and returns once the correction is there. */
    private fun answerFirstOption() {
        reveal(hasTestTag("option-0"))
        tap(hasTestTag("option-0"))
        val check = hasText(text(R.string.exercise_check))
        reveal(check)
        tap(check)
        waitFor(hasText(text(R.string.exercise_proof)))
    }

    @Test
    fun aLearnerUnderstandsAndPractises() {
        import("cours_histoire.pdf")

        // Plan: chapters on two lines, sub-chapters, no printed table of contents.
        val chapter = hasText("1.1 Le relief")
        waitFor(chapter)
        assertTrue(shown(hasText("Chapitre 1", substring = true)))
        assertFalse(shown(hasText("Table des matières")))
        capture("03-plan")

        // Understand: the notions, then one of them with its question.
        tap(chapter)
        waitFor(hasText(text(R.string.lesson_overview)))
        capture("04-lesson-overview")
        tap(hasText(text(R.string.lesson_next)))
        waitFor(hasText(text(R.string.concept_definitions)))
        capture("05-lesson-notion")
        answerFirstOption()
        capture("06-lesson-correction")
        val page = hasText(text(R.string.source_page, 2))
        reveal(page)
        tap(page)
        waitFor(hasContentDescription(text(R.string.reader_page_image, 2)))
        capture("07-reader-page")
        tap(hasContentDescription(text(R.string.reader_show_text)))
        waitFor(hasText("Le relief est", substring = true))
        back()
        back()

        // Practise: five multiple-choice questions, then the result.
        tap(hasText(text(R.string.course_tab_practice)))
        tap(hasText(text(R.string.kind_choice), substring = true))
        tap(hasText("5"))
        capture("08-practice-setup")
        reveal(hasTestTag("practice-start"))
        tap(hasTestTag("practice-start"))
        for (i in 1..5) {
            waitFor(hasText(text(R.string.practice_position, i, 5)))
            answerFirstOption()
            if (i == 1) capture("09-practice-correction")
            tap(hasText(text(if (i == 5) R.string.practice_results else R.string.lesson_next)))
        }
        val review = hasText(text(R.string.practice_review))
        val perfect = hasText(text(R.string.practice_all_right))
        compose.waitUntil(15_000) { shown(review) || shown(perfect) }
        capture("10-practice-result")
        val missed = shown(review)
        back()
        if (missed) {
            // The mistakes were kept and are offered again.
            waitFor(hasScrollToNodeAction())
            waitFor(hasText(text(R.string.practice_kinds)))
            reveal(hasText(text(R.string.practice_mistakes)))
        }

        // Notions and questions.
        tap(hasText(text(R.string.course_tab_concepts)))
        tap(hasText("relief"))
        waitFor(hasText(text(R.string.concept_definitions)))
        back()
        tap(hasText(text(R.string.course_tab_ask)))
        waitFor(hasSetTextAction())
        compose.onNode(hasSetTextAction()).performTextInput("érosion")
        tap(hasText(text(R.string.ask_action)))
        waitFor(hasText(text(R.string.ask_full)))
        back()

        // Library: readable title, renaming, resuming, deletion.
        val title = runBlocking { courses.courses.first().single().title }
        tap(hasContentDescription(text(R.string.library_rename, title)))
        waitFor(hasSetTextAction())
        compose.onNode(hasSetTextAction()).performTextReplacement("Ma géographie")
        tap(hasText(text(R.string.library_rename_confirm)))
        waitFor(hasText("Ma géographie"))
        capture("11-library")
        tap(hasText(text(R.string.library_resume)))
        waitFor(hasText(text(R.string.lesson_overview)))
        back()
        back()
        tap(hasContentDescription(text(R.string.library_delete, "Ma géographie")))
        tap(hasText(text(R.string.library_delete_confirm)))
        waitFor(hasText(text(R.string.library_empty_title)))
    }

    @Test
    fun aSetOfProblemsHasItsPlanAndNoDoubtfulQuestion() {
        import("sujets_examen.pdf")
        waitFor(hasText("SUJET 1"))
        for (n in 1..5) assertTrue("PROBLEME $n", shown(hasText("PROBLEME $n")))
        capture("12-exam-plan")
        tap(hasText(text(R.string.course_tab_practice)))
        waitFor(hasText(text(R.string.practice_none_title)))
        capture("13-exam-practice")
    }

    @Test
    fun aBrokenFileIsExplainedAndNotKept() {
        val broken = File(compose.activity.cacheDir, "broken.pdf").apply { writeText("%PDF-1.7 broken") }
        intending(hasAction(Intent.ACTION_OPEN_DOCUMENT))
            .respondWith(ActivityResult(Activity.RESULT_OK, Intent().setData(Uri.fromFile(broken))))
        skipOnboarding()
        tap(hasText(text(R.string.library_import)))
        waitFor(hasText(text(R.string.error_malformed)))
        capture("14-broken-file")
        tap(hasText(text(R.string.close)))
        waitFor(hasText(text(R.string.library_empty_title)))
    }

    @Test
    fun theThemeCanBeChanged() {
        skipOnboarding()
        tap(hasContentDescription(text(R.string.settings_title)))
        tap(hasText(text(R.string.theme_dark)))
        waitFor(hasText(text(R.string.settings_language)))
        compose.onNode(hasText(text(R.string.settings_theme))).assertIsDisplayed()
        capture("15-settings-dark")
        compose.onAllNodes(hasText(text(R.string.choice_system))).onFirst().performClick()
        back()
        waitFor(hasText(text(R.string.library_empty_title)))
    }
}
