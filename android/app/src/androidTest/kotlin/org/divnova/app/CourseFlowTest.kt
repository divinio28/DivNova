package org.divnova.app

import android.app.Activity
import android.app.Instrumentation.ActivityResult
import android.content.Intent
import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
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
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The path of a learner, with a real PDF: import, plan, lesson, quoted page, notions, question,
 * library, deletion. Only the file picker of Android is replaced.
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
        compose.onAllNodes(matcher).onFirst().performClick()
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

    @Test
    fun aLearnerImportsAndStudiesACourse() {
        val pdf = File(compose.activity.cacheDir, "cours.pdf")
        instrumentation.context.assets.open("cours_latex.pdf").use { input ->
            pdf.outputStream().use { input.copyTo(it) }
        }
        intending(hasAction(Intent.ACTION_OPEN_DOCUMENT))
            .respondWith(ActivityResult(Activity.RESULT_OK, Intent().setData(Uri.fromFile(pdf))))

        skipOnboarding()
        capture("02-library-empty")

        // Import, then the plan of the course opens by itself.
        tap(hasText(text(R.string.library_import)))
        val chapter = hasText("2 La photosynthèse")
        waitFor(chapter)
        capture("03-plan")

        // Lesson.
        tap(chapter)
        waitFor(hasText(text(R.string.lesson_key_points)))
        capture("04-lesson")
        tap(hasText(text(R.string.lesson_next)))
        waitFor(hasText(text(R.string.lesson_new_term)))
        capture("05-lesson-term")

        // The quoted page, as an image then as text.
        tap(hasText(text(R.string.source_page, 1)))
        waitFor(hasContentDescription(text(R.string.reader_page_image, 1)))
        capture("06-reader-page")
        tap(hasContentDescription(text(R.string.reader_show_text)))
        waitFor(hasText("La photosynthèse est le processus", substring = true))
        capture("07-reader-text")
        back()
        back()

        // Notions.
        tap(hasText(text(R.string.course_tab_concepts)))
        tap(hasText("photosynthèse"))
        waitFor(hasText(text(R.string.concept_definitions)))
        capture("08-notion")
        back()

        // Question.
        tap(hasText(text(R.string.course_tab_ask)))
        waitFor(hasSetTextAction())
        compose.onNode(hasSetTextAction()).performTextInput("chlorophylle")
        tap(hasText(text(R.string.ask_action)))
        waitFor(hasText(text(R.string.ask_full)))
        capture("09-question")
        back()

        // Library: the course is kept, can be resumed, then deleted.
        waitFor(hasText(text(R.string.library_resume)))
        capture("10-library")
        tap(hasText(text(R.string.library_resume)))
        waitFor(hasText(text(R.string.lesson_key_points)))
        back()
        back()
        val title = runBlocking { courses.courses.first().single().title }
        tap(hasContentDescription(text(R.string.library_delete, title)))
        tap(hasText(text(R.string.library_delete_confirm)))
        waitFor(hasText(text(R.string.library_empty_title)))
    }

    @Test
    fun aBrokenFileIsExplainedAndNotKept() {
        val broken = File(compose.activity.cacheDir, "broken.pdf").apply { writeText("%PDF-1.7 broken") }
        intending(hasAction(Intent.ACTION_OPEN_DOCUMENT))
            .respondWith(ActivityResult(Activity.RESULT_OK, Intent().setData(Uri.fromFile(broken))))
        skipOnboarding()
        tap(hasText(text(R.string.library_import)))
        waitFor(hasText(text(R.string.error_malformed)))
        capture("11-broken-file")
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
        capture("12-settings-dark")
        compose.onAllNodes(hasText(text(R.string.choice_system))).onFirst().performClick()
        back()
        waitFor(hasText(text(R.string.library_empty_title)))
    }
}
