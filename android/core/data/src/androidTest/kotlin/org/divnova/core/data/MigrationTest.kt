package org.divnova.core.data

import android.content.Context
import androidx.room.Room
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith

/** Courses imported with the first version must survive the update. */
@RunWith(AndroidJUnit4::class)
class MigrationTest {
    @Test
    fun coursesOfVersionOneAreKept() = runBlocking {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val name = "migration-test.db"
        context.deleteDatabase(name)
        context.openOrCreateDatabase(name, Context.MODE_PRIVATE, null).use { old ->
            old.execSQL(
                "CREATE TABLE `courses` (`id` TEXT NOT NULL, `title` TEXT NOT NULL, `isPdf` INTEGER NOT NULL, " +
                    "`pageCount` INTEGER NOT NULL, `paginated` INTEGER NOT NULL, `importedAt` INTEGER NOT NULL, " +
                    "`lastOpenedAt` INTEGER, `lastChapter` INTEGER, PRIMARY KEY(`id`))",
            )
            old.execSQL("INSERT INTO courses VALUES ('a', 'Mon cours', 1, 12, 1, 1000, NULL, 3)")
            old.version = 1
        }
        val database = Room.databaseBuilder(context, CourseDatabase::class.java, name).addMigrations(*MIGRATIONS).build()
        try {
            assertEquals("Mon cours", database.courses().find("a")?.title)
            database.courses().rename("a", "Géographie")
            assertEquals("Géographie", database.courses().find("a")?.title)
            database.answers().insert(AnswerEntity(0, "a", "x", "relief", false, 1))
            assertEquals(listOf("relief"), historyOf(database.answers().of("a")).weakNotions)
            // An answer older than the progression still counts, against every notion it was about.
            val old = database.answers().of("a").single().toAttempt()
            assertEquals(listOf("relief"), old.missed)
            assertEquals(1, old.difficulty.toInt())
            val skill = SkillEntity("a", 0, "relief", 2, false, 5L)
            database.skills().replace("a", listOf(skill))
            database.skills().replace("a", listOf(skill.copy(level = 3)))
            assertEquals(listOf(3), database.skills().observeAll().first().map { it.level })
            // Calculation and chronology are kept apart, and a course takes its own answers with it.
            for ((area, course) in listOf(Area.MATH to "", Area.TIME to "a", Area.TIME to "b")) {
                database.training().insert(TrainingEntity(0, area.name, course, "x", "k", "", "RECALL", 2, false, 1))
            }
            database.library().deleteCourse("b")
            assertEquals(1, database.training().of("MATH", "").size)
            assertEquals(listOf(1, 0), listOf("a", "b").map { database.training().of("TIME", it).size })
            // The subject is unknown until the course is opened; a choice of the learner is kept over a later analysis.
            assertNull(database.courses().find("a")?.subjectLevel)
            assertNull(database.courses().find("a")?.subject)
            database.courses().chooseSubject("a", "geography")
            database.courses().saveSubject("a", 2, "history,geography", "guerre\nroi")
            assertEquals("geography", database.courses().find("a")?.subject)
            database.courses().chooseSubject("a", null)
            assertEquals("history", database.courses().find("a")?.subject)
            database.courses().saveSubject("a", 0, "history,geography", "")
            assertNull(database.courses().find("a")?.subject)
        } finally {
            database.close()
            context.deleteDatabase(name)
        }
    }
}
