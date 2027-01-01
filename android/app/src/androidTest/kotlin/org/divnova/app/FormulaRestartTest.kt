package org.divnova.app

import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.security.MessageDigest
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.data.CourseEntity
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeNotNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The printed formulas are still there after the application was stopped and started again.
 * Run in two halves by scripts/device-check.sh, like [RestartTest].
 */
@RunWith(AndroidJUnit4::class)
class FormulaRestartTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)
    private val language = InstrumentationRegistry.getArguments().getString("restart")
    private val chapter get() = if (language == "fr") "1 Mouvement" else "1 Statistics"
    private val note get() = File(compose.activity.filesDir, "formula-restart-test")

    @Test
    fun before() {
        assumeNotNull(language)
        with(learner) {
            emptyLibrary()
            speak(language!!)
            openLibrary()
            val course = importFile(if (language == "fr") "formules_fr.pdf" else "formulas_en.pdf")
            note.writeText(digest(course))
            openCourse(course)
            findPrintedFormula(chapter)
        }
    }

    @Test
    fun after() {
        assumeNotNull(language)
        with(learner) {
            // Nothing is imported again: the file kept by the application is the one of the learner.
            val course = runBlocking { courses.courses.first() }.single()
            assertEquals(note.readText(), digest(course))
            note.delete()
            waitFor(hasText(course.title))
            openCourse(course)
            findPrintedFormula(chapter)
            capture("34-formula-after-restart-$language")
        }
    }

    private fun digest(course: CourseEntity): String =
        MessageDigest.getInstance("SHA-256").digest(learner.courses.file(course.id).readBytes()).joinToString("") { "%02x".format(it) }
}
