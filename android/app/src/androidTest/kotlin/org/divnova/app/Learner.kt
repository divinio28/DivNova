package org.divnova.app

import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.appcompat.app.AppCompatDelegate
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeTimeoutException
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.AndroidComposeTestRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import androidx.core.os.LocaleListCompat
import androidx.test.espresso.Espresso
import androidx.test.ext.junit.rules.ActivityScenarioRule
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.data.CourseEntity
import org.divnova.core.design.R

/** What a learner does with the application, for the tests of whole journeys. */
class Learner(private val compose: AndroidComposeTestRule<ActivityScenarioRule<MainActivity>, MainActivity>) {
    private val container get() = (compose.activity.application as DivNovaApplication).container
    val courses get() = container.courses
    val math get() = container.math
    val diagrams get() = container.diagrams

    fun text(id: Int, vararg values: Any): String = compose.activity.getString(id, *values)

    fun shown(matcher: SemanticsMatcher) = compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty()

    fun waitFor(matcher: SemanticsMatcher) = try {
        compose.waitUntil(15_000) { shown(matcher) }
    } catch (late: ComposeTimeoutException) {
        // Says what was on the screen instead: the screenshots are not always at hand.
        val texts = compose.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.Text)).fetchSemanticsNodes()
            .map { node -> node.config[SemanticsProperties.Text].joinToString(" / ") }
        throw AssertionError("${matcher.description} not found; shown: $texts", late)
    }

    fun tap(matcher: SemanticsMatcher) {
        waitFor(matcher)
        val node = compose.onAllNodes(matcher).onFirst()
        // Tabs and long cards may be partly outside a small screen.
        runCatching { node.performScrollTo() }
        node.performClick()
    }

    /**
     * Writes an answer, then closes the keyboard. While it opens, the page moves, and a touch
     * aimed at a button lands beside it. The text is checked first: a field that loses what
     * is typed must not pass for a missed touch.
     */
    fun write(tag: String, text: String) {
        waitFor(hasTestTag(tag))
        compose.onNodeWithTag(tag).performTextInput(text)
        waitFor(hasTestTag(tag) and hasText(text))
        Espresso.closeSoftKeyboard()
        compose.waitForIdle()
    }

    /** Opens a course from the library. The middle of its card is the subject, so the title is touched. */
    fun openCourse(course: CourseEntity) {
        waitFor(hasText(course.title))
        compose.onAllNodes(hasText(course.title)).onFirst().performTouchInput { click(Offset(28.dp.toPx(), 28.dp.toPx())) }
        waitFor(hasText(text(R.string.course_tab_understand)))
    }

    /** Shows the application in a language, "fr" or "en". An empty tag follows the phone again. */
    fun speak(language: String) {
        val wanted = LocaleListCompat.forLanguageTags(language)
        compose.activityRule.scenario.onActivity { AppCompatDelegate.setApplicationLocales(wanted) }
        if (language.isEmpty()) return
        compose.waitUntil(15_000) { compose.activity.resources.configuration.locales[0].language == language }
        compose.waitForIdle()
    }

    fun openLibrary() {
        val skip = hasText(text(R.string.onboarding_skip))
        val library = hasText(text(R.string.library_title))
        compose.waitUntil(15_000) { shown(skip) || shown(library) }
        if (shown(skip)) tap(skip)
        waitFor(library)
    }

    fun import(name: String, content: String): CourseEntity = import(name, content.encodeToByteArray())

    private fun import(name: String, content: ByteArray): CourseEntity = runBlocking {
        val file = File(compose.activity.cacheDir, name).apply { writeBytes(content) }
        courses.find(courses.import(Uri.fromFile(file)).id)!!
    }

    /** Imports one of the course files used by the tests of the engine. */
    fun importFile(asset: String): CourseEntity {
        val content = InstrumentationRegistry.getInstrumentation().context.assets.open(asset).use { it.readBytes() }
        return import(asset, content)
    }

    /** Answers the exercise on the screen, right or wrong, whatever its kind, and checks it. */
    fun answer(list: String) {
        val check = hasText(text(R.string.exercise_check))
        fun reveal(matcher: SemanticsMatcher) {
            waitFor(hasTestTag(list))
            compose.onNodeWithTag(list).performScrollToNode(matcher)
        }
        waitFor(check)
        when {
            shown(hasTestTag("option-0")) -> { reveal(hasTestTag("option-0")); tap(hasTestTag("option-0")) }
            shown(hasTestTag("recall")) -> write("recall", "licorne")
            shown(hasTestTag("bank-0")) -> repeat(4) { word ->
                if (shown(hasTestTag("bank-$word"))) tap(hasTestTag("bank-$word"))
            }
            else -> repeat(4) { term ->
                val pair = hasTestTag("match-$term-$term")
                if (shown(pair)) tap(pair)
            }
        }
        compose.waitForIdle()
        reveal(check)
        tap(check)
        waitFor(hasText(text(R.string.exercise_proof)))
    }

    /** Goes through the lesson of a chapter until a formula that may be misread, shown as printed. */
    fun findPrintedFormula(chapter: String) {
        tap(hasText(chapter))
        waitFor(hasText(text(R.string.lesson_overview)))
        val note = hasText(text(R.string.formula_to_check))
        fun found(): Boolean {
            runCatching { compose.onNode(hasScrollToNodeAction()).performScrollToNode(note) }
            return shown(note)
        }
        var steps = 0
        while (!found()) {
            check(++steps < 12) { "the formula is nowhere in the lesson" }
            tap(hasText(text(R.string.lesson_next)))
            compose.waitForIdle()
        }
        waitFor(hasTestTag("original"))
        runCatching { compose.onAllNodes(hasTestTag("original")).onFirst().performScrollTo() }
        // The picture really holds something printed: dark signs on a white page.
        val pixels = compose.onAllNodes(hasTestTag("original")).onFirst().captureToImage().toPixelMap()
        var dark = 0
        var white = 0
        for (x in 0 until pixels.width) for (y in 0 until pixels.height) {
            val light = pixels[x, y].luminance()
            if (light < 0.2f) dark++ else if (light > 0.9f) white++
        }
        check(dark > 50 && white > dark) { "no formula in the picture: $dark dark, $white white of ${pixels.width}x${pixels.height}" }
    }

    fun emptyLibrary() = runBlocking { courses.courses.first().forEach { courses.delete(it.id) } }

    fun capture(name: String) {
        compose.waitForIdle()
        // The tree is ready before the first image reaches the screen, on a slow phone.
        Thread.sleep(1_000)
        val output = InstrumentationRegistry.getInstrumentation().uiAutomation
            .executeShellCommand("screencap -p /sdcard/Download/divnova-$name.png")
        ParcelFileDescriptor.AutoCloseInputStream(output).use { it.readBytes() }
    }
}

/** Two courses whose subject is clear, and two texts that belong to none. */
object Samples {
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
