package org.divnova.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.divnova.core.engine.CourseEngine
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Needs a device or an emulator: proves that the packaged Rust library loads and works. */
@RunWith(AndroidJUnit4::class)
class EngineOnDeviceTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun count(text: String) = compose.onAllNodesWithText(text).fetchSemanticsNodes().size

    @Test
    fun rustLibraryAnalysesATextFile() = runBlocking {
        val file = File(InstrumentationRegistry.getInstrumentation().targetContext.cacheDir, "course.txt")
        file.writeText("# La cellule\n\nLa cellule est l'unité de base du vivant. Le noyau contient l'ADN.")
        CourseEngine().open(file).use { course ->
            assertEquals("cellule", course.definitions().single().term)
            assertTrue(course.chapters().single().title == "La cellule")
        }
    }

    @Test
    fun rustLibraryReadsAPdfAndCitesItsPages() = runBlocking {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val file = File(instrumentation.targetContext.cacheDir, "course.pdf")
        instrumentation.context.assets.open("cours_latex.pdf").use { input ->
            file.outputStream().use { input.copyTo(it) }
        }
        CourseEngine().open(file).use { course ->
            assertEquals(2u, course.info().pageCount)
            val term = course.definitions().single { it.term == "respiration cellulaire" }
            assertEquals(2u, term.termSource.page)
            assertTrue(course.regions(term.sentence.source).isNotEmpty())
            assertTrue(course.ask("chlorophylle", 3u).passages.isNotEmpty())
            val concept = course.concepts(50u).first { it.label == "photosynthèse" }
            assertTrue(course.concept(concept.index)!!.links.isNotEmpty())
        }
    }

    @Test
    fun firstLaunchLeadsToAnEmptyLibrary() {
        fun text(id: Int) = compose.activity.getString(id)
        compose.waitForIdle()
        if (count(text(R.string.onboarding_skip)) > 0) {
            compose.onNodeWithText(text(R.string.onboarding_skip)).performClick()
        }
        compose.waitUntil(5_000) { count(text(R.string.library_empty_title)) > 0 }
        compose.onNodeWithText(text(R.string.library_import)).assertIsDisplayed()
    }
}
