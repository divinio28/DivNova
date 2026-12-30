package org.divnova.core.data

import android.content.Context
import androidx.room.Room
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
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
        val database = Room.databaseBuilder(context, CourseDatabase::class.java, name).addMigrations(ADD_ANSWERS).build()
        try {
            assertEquals("Mon cours", database.courses().find("a")?.title)
            database.courses().rename("a", "Géographie")
            assertEquals("Géographie", database.courses().find("a")?.title)
            database.answers().insert(AnswerEntity(0, "a", "x", "relief", false, 1))
            assertEquals(listOf("relief"), historyOf(database.answers().of("a")).weakNotions)
        } finally {
            database.close()
            context.deleteDatabase(name)
        }
    }
}
