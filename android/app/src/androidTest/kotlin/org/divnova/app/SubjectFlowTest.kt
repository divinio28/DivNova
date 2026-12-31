package org.divnova.app

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.runBlocking
import org.divnova.core.data.CourseRepository
import org.divnova.core.design.R
import org.divnova.core.engine.CourseEngine
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** The subject of a course: recognised, doubted, corrected and kept, with the application in French and in English. */
@RunWith(AndroidJUnit4::class)
class SubjectFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)

    @Before
    fun emptyLibrary() = learner.emptyLibrary()

    @After
    fun followThePhoneAgain() = learner.speak("")

    @Test
    fun frenchAndEnglishCoursesAreRecognisedAndOthersAreNot() {
        assertEquals("accounting", learner.import("a.txt", Samples.FRENCH).subject)
        assertEquals("agriculture", learner.import("b.txt", Samples.ENGLISH).subject)
        val recipes = listOf(learner.import("c.txt", Samples.FRENCH_RECIPE), learner.import("d.txt", Samples.ENGLISH_RECIPE))
        recipes.forEach { assertNull(it.subject) }
    }

    @Test
    fun aLearnerCorrectsTheSubjectInFrench() = correct("fr", "Comptabilité", "Économie et gestion", "choisie par vous")

    @Test
    fun aLearnerCorrectsTheSubjectInEnglish() = correct("en", "Accounting", "Economics and management", "chosen by you")

    private fun correct(language: String, recognised: String, corrected: String, chosen: String) = with(learner) {
        speak(language)
        openLibrary()
        val course = import("a.txt", Samples.FRENCH)
        waitFor(hasText(recognised, substring = true))
        capture("22-subject-library-$language")
        tap(hasTestTag("subject"))
        capture("23-subject-list-$language")
        compose.onNodeWithTag("subject-list").performScrollToNode(hasTestTag("subject-economics"))
        tap(hasTestTag("subject-economics"))
        compose.waitUntil(15_000) { !shown(hasTestTag("subject-list")) }
        val choice = hasText("$corrected · $chosen")
        waitFor(choice)

        // Same choice inside the course, and after the screen is built again.
        // Touch the title: the middle of the card is the subject itself.
        compose.onAllNodes(hasText(course.title)).onFirst()
            .performTouchInput { click(Offset(28.dp.toPx(), 28.dp.toPx())) }
        waitFor(hasText(text(R.string.course_tab_understand)))
        waitFor(choice)
        capture("24-subject-course-$language")
        compose.activityRule.scenario.recreate()
        waitFor(choice)

        // Another analysis of the same course does not undo it.
        val again = CourseRepository.create(compose.activity.applicationContext, CourseEngine())
        runBlocking {
            again.open(course.id).close()
            val stored = again.find(course.id)!!
            assertEquals("economics", stored.subject)
            assertEquals("accounting", stored.suggestions.first())
        }

        // Back to the recognised subject.
        tap(hasTestTag("subject"))
        tap(hasText(text(R.string.subject_automatic)))
        waitFor(hasText(recognised, substring = true))
    }

    @Test
    fun aDoubtIsSaidInFrench() = doubt("fr", "Matière non identifiée", "Autre matière")

    @Test
    fun aDoubtIsSaidInEnglish() = doubt("en", "Subject not identified", "Another subject")

    private fun doubt(language: String, unknown: String, other: String) = with(learner) {
        speak(language)
        openLibrary()
        import("c.txt", Samples.FRENCH_RECIPE)
        waitFor(hasText(unknown))
        capture("25-subject-unknown-$language")
        tap(hasTestTag("subject"))
        capture("26-subject-unknown-list-$language")
        compose.onNodeWithTag("subject-list").performScrollToNode(hasTestTag("subject-other"))
        tap(hasTestTag("subject-other"))
        waitFor(hasText(other, substring = true))
    }
}
