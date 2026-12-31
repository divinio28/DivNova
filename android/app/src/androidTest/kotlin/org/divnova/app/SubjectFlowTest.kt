package org.divnova.app

import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeTimeoutException
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.data.CourseEntity
import org.divnova.core.data.CourseRepository
import org.divnova.core.design.R
import org.divnova.core.engine.CourseEngine
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** The subject of a course: recognised in French and in English, doubted, corrected, and kept. */
@RunWith(AndroidJUnit4::class)
class SubjectFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val courses get() = (compose.activity.application as DivNovaApplication).container.courses

    private fun text(id: Int) = compose.activity.getString(id)

    private fun shown(matcher: SemanticsMatcher) = compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty()

    private fun waitFor(matcher: SemanticsMatcher) = try {
        compose.waitUntil(15_000) { shown(matcher) }
    } catch (late: ComposeTimeoutException) {
        // Says what was on the screen instead: the screenshots are not always at hand.
        val texts = compose.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Text)).fetchSemanticsNodes()
            .map { node -> node.config[SemanticsProperties.Text].joinToString(" / ") }
        throw AssertionError("${matcher.description} not found; shown: $texts", late)
    }

    private fun tap(matcher: SemanticsMatcher) {
        waitFor(matcher)
        compose.onAllNodes(matcher).onFirst().performClick()
    }

    private fun capture(name: String) {
        compose.waitForIdle()
        val output = InstrumentationRegistry.getInstrumentation().uiAutomation
            .executeShellCommand("screencap -p /sdcard/Download/divnova-$name.png")
        ParcelFileDescriptor.AutoCloseInputStream(output).use { it.readBytes() }
    }

    private fun import(name: String, content: String): CourseEntity = runBlocking {
        val file = File(compose.activity.cacheDir, name).apply { writeText(content) }
        courses.find(courses.import(Uri.fromFile(file)).id)!!
    }

    @Before
    fun emptyLibrary() = runBlocking { courses.courses.first().forEach { courses.delete(it.id) } }

    @Test
    fun frenchAndEnglishCoursesAreRecognisedAndOthersAreNot() {
        assertEquals("accounting", import("a.txt", FRENCH).subject)
        assertEquals("agriculture", import("b.txt", ENGLISH).subject)
        val recipes = listOf(import("c.txt", FRENCH_RECIPE), import("d.txt", ENGLISH_RECIPE))
        recipes.forEach { assertNull(it.subject) }
    }

    @Test
    fun aLearnerCorrectsTheSubjectAndItIsKept() {
        val (id, title) = import("a.txt", FRENCH).let { it.id to it.title }
        tapSkip()
        waitFor(hasText(text(R.string.subject_accounting), substring = true))
        capture("22-subject-library")
        tap(hasTestTag("subject"))
        capture("23-subject-list")
        compose.onNodeWithTag("subject-list").performScrollToNode(hasTestTag("subject-economics"))
        tap(hasTestTag("subject-economics"))
        val corrected = hasText(text(R.string.subject_economics), substring = true)
        compose.waitUntil(15_000) { !shown(hasTestTag("subject-list")) }
        waitFor(corrected)

        // Same choice inside the course, and after the screen is built again.
        // Touch the title: the middle of the card is the subject itself.
        compose.onAllNodes(hasText(title)).onFirst().performTouchInput { click(Offset(28.dp.toPx(), 28.dp.toPx())) }
        waitFor(hasText(text(R.string.course_tab_understand)))
        waitFor(corrected)
        capture("24-subject-course")
        compose.activityRule.scenario.recreate()
        waitFor(corrected)

        // A new start of the application analyses the course again: the choice stays.
        val restarted = CourseRepository.create(compose.activity.applicationContext, CourseEngine())
        runBlocking {
            restarted.open(id).close()
            val stored = restarted.find(id)!!
            assertEquals("economics", stored.subject)
            assertEquals("accounting", stored.suggestions.first())
        }

        // Back to the recognised subject.
        tap(hasTestTag("subject"))
        tap(hasText(text(R.string.subject_automatic)))
        waitFor(hasText(text(R.string.subject_accounting), substring = true))
        tap(hasContentDescription(text(R.string.back)))
    }

    @Test
    fun aDoubtIsSaidAndTheLearnerDecides() {
        import("c.txt", FRENCH_RECIPE)
        tapSkip()
        waitFor(hasText(text(R.string.subject_unknown)))
        capture("25-subject-unknown")
        tap(hasTestTag("subject"))
        compose.onNodeWithTag("subject-list").performScrollToNode(hasTestTag("subject-other"))
        tap(hasTestTag("subject-other"))
        waitFor(hasText(text(R.string.subject_other), substring = true))
    }

    private fun tapSkip() {
        val skip = hasText(text(R.string.onboarding_skip))
        val library = hasText(text(R.string.library_title))
        compose.waitUntil(15_000) { shown(skip) || shown(library) }
        if (shown(skip)) tap(skip)
        waitFor(library)
    }

    private companion object {
        const val FRENCH = "# Enregistrer une vente\n\nUne vente à crédit s'enregistre au journal. On débite le compte " +
            "Clients du montant toutes taxes comprises, on crédite le compte Ventes de marchandises et le compte TVA " +
            "collectée. Les écritures sont reportées au grand livre, puis la balance vérifie que le total des débits " +
            "égale celui des crédits. En fin d'exercice, le comptable calcule les dotations aux amortissements et " +
            "établit le bilan et le compte de résultat. Les capitaux propres et les dettes figurent au passif."
        const val ENGLISH = "# Growing irrigated rice\n\nRice is grown in paddy fields. The seedlings are transplanted in rows " +
            "after three weeks. Ploughing and harrowing loosen the soil. Manure and compost improve fertility, while " +
            "nitrogen fertiliser supports tillering. Weeding removes unwanted plants. The farmer monitors irrigation and " +
            "drains the plot ten days before harvest. Crop rotation with a legume limits pests. The yield reaches four " +
            "tonnes per hectare."
        const val FRENCH_RECIPE = "# Gâteau au yaourt\n\nPréchauffez le four à 180 degrés. Versez le yaourt dans un saladier, " +
            "ajoutez deux pots de sucre, trois œufs et mélangez avec un fouet. Beurrez le moule et versez la pâte. " +
            "Enfournez pendant trente-cinq minutes. Laissez refroidir avant de démouler."
        const val ENGLISH_RECIPE = "# Yoghurt cake\n\nPreheat the oven to 180 degrees. Pour the yoghurt into a bowl, add two pots " +
            "of sugar and three eggs, and whisk. Butter the tin and pour in the batter. Bake for thirty-five minutes. " +
            "Let it cool before turning it out."
    }
}
