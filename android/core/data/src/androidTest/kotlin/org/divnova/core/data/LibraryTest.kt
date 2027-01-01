package org.divnova.core.data

import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.net.Uri
import androidx.room.Room
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.CourseEngine
import org.divnova.core.engine.Verdict
import org.divnova.core.engine.ffi.SessionMode
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** What a learner did is never lost: updates, changes of label, interrupted deletions and imports. */
@RunWith(AndroidJUnit4::class)
class LibraryTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val name = "library-test.db"
    private val folder = File(context.filesDir, "library-test")
    private var database: CourseDatabase? = null

    private val french = "La cellule est petite. La cellule est l'unité de base du vivant. Le tissu est un ensemble de " +
        "cellules. Le noyau est la partie qui contient l'ADN. Le noyau règle le tissu. L'organe est un groupe de tissus."
    private val english = "The market is open. A market is a place where goods are sold. A tax is an amount paid to the " +
        "state. The tax rises. A price is the amount paid for a good. The price changes. A budget is a plan for spending."

    @Before
    @After
    fun clean() {
        database?.close()
        database = null
        context.deleteDatabase(name)
        folder.deleteRecursively()
    }

    /** The application as it is after a start: nothing in memory. */
    private fun start(): CourseRepository {
        database?.close()
        val db = Room.databaseBuilder(context, CourseDatabase::class.java, name).addMigrations(*MIGRATIONS).build()
        database = db
        return CourseRepository(
            context, db.courses(), db.answers(), db.skills(), db.training(), db.library(), CourseEngine(), CourseFiles(folder),
        )
    }

    private val db get() = database!!

    private fun sql(block: SQLiteDatabase.() -> Unit) {
        database?.close()
        database = null
        context.openOrCreateDatabase(name, Context.MODE_PRIVATE, null).use(block)
    }

    private fun count(table: String, where: String = "1"): Int {
        var n = -1
        context.openOrCreateDatabase(name, Context.MODE_PRIVATE, null).use { raw ->
            raw.rawQuery("SELECT COUNT(*) FROM $table WHERE $where", null).use { it.moveToFirst(); n = it.getInt(0) }
        }
        return n
    }

    private suspend fun CourseRepository.add(text: String): CourseEntity {
        val file = File(context.cacheDir, "course.txt").apply { writeText(text) }
        return import(Uri.fromFile(file))
    }

    /** Database of the last version without identities, as the phones that have it hold it. */
    private fun version5(id: String, answers: List<String>) = sql {
        execSQL(
            "CREATE TABLE `courses` (`id` TEXT NOT NULL, `title` TEXT NOT NULL, `isPdf` INTEGER NOT NULL, `pageCount` INTEGER " +
                "NOT NULL, `paginated` INTEGER NOT NULL, `importedAt` INTEGER NOT NULL, `lastOpenedAt` INTEGER, `lastChapter` " +
                "INTEGER, `subjectLevel` INTEGER, `subjectSuggestions` TEXT, `subjectWords` TEXT, `chosenSubject` TEXT, PRIMARY KEY(`id`))",
        )
        execSQL(
            "CREATE TABLE `answers` (`id` INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, `courseId` TEXT NOT NULL, `exerciseId` " +
                "TEXT NOT NULL, `notions` TEXT NOT NULL, `correct` INTEGER NOT NULL, `answeredAt` INTEGER NOT NULL, `missed` TEXT, " +
                "`kind` TEXT, `difficulty` INTEGER, `diagnostic` INTEGER)",
        )
        execSQL("CREATE INDEX `index_answers_courseId` ON `answers` (`courseId`)")
        execSQL(
            "CREATE TABLE `skills` (`courseId` TEXT NOT NULL, `position` INTEGER NOT NULL, `notion` TEXT NOT NULL, `level` " +
                "INTEGER NOT NULL, `weak` INTEGER NOT NULL, `nextReview` INTEGER, PRIMARY KEY(`courseId`, `position`))",
        )
        execSQL(
            "CREATE TABLE `training` (`id` INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, `area` TEXT NOT NULL, `courseId` TEXT NOT " +
                "NULL, `exerciseId` TEXT NOT NULL, `skills` TEXT NOT NULL, `missed` TEXT NOT NULL, `kind` TEXT NOT NULL, " +
                "`difficulty` INTEGER NOT NULL, `diagnostic` INTEGER NOT NULL, `answeredAt` INTEGER NOT NULL)",
        )
        execSQL("CREATE INDEX `index_training_area_courseId` ON `training` (`area`, `courseId`)")
        execSQL("INSERT INTO courses VALUES ('$id', 'Ancien', 0, 1, 0, 1000, NULL, NULL, 0, '', '', 'history')")
        answers.forEach(::execSQL)
        version = 5
    }

    /** A wrong then a right answer about a notion written in another form, and one about a notion that is gone. */
    private fun keepsAnswersOfVersion5(text: String, plural: String, singular: String) = runBlocking {
        val id = UUID.randomUUID().toString()
        folder.mkdirs()
        File(folder, id).writeText(text)
        version5(
            id,
            listOf(
                "INSERT INTO answers VALUES (1, '$id', 'e1', '$plural', 0, 1000, NULL, NULL, NULL, NULL)",
                "INSERT INTO answers VALUES (2, '$id', 'e2', '$plural', 1, 2000, '', 'RECALL', 3, 0)",
                "INSERT INTO answers VALUES (3, '$id', 'e3', 'licorne', 0, 3000, 'licorne', 'CHOICE', 1, 1)",
                "INSERT INTO training VALUES (1, 'MATH', '', 'm1', 'fraction.add', '', 'RECALL', 2, 0, 4000)",
            ),
        )
        val skill = start().progress(id).notions.single { it.notion == singular }
        assertEquals(1u to 1u, skill.right to skill.wrong)
        assertEquals("history", db.courses().find(id)!!.subject)
        assertNotNull(db.courses().find(id)!!.engineVersion)
        // Every answer is still there, with what it said, and now has an identity.
        val answers = db.answers().of(id)
        assertEquals(listOf(plural, plural, "licorne"), answers.map { it.notions })
        assertTrue(answers.all { it.notionIds != null })
        assertNull(answers[0].missedIds)
        assertEquals(listOf("licorne"), db.library().notions(id).filter { !it.current }.map { it.label })
        assertEquals(1, db.training().of("MATH", "").size)
        assertEquals(1, start().history(id).weakNotions.size)
    }

    @Test
    fun frenchAnswersOfVersion5AreKept() = keepsAnswersOfVersion5(french, "cellules", "cellule")

    @Test
    fun englishAnswersOfVersion5AreKept() = keepsAnswersOfVersion5(english, "markets", "market")

    private fun survivesARename(text: String) = runBlocking {
        val first = start()
        val course = first.add(text)
        for (answered in 0..2) {
            val step = first.nextStep(course.id, SessionMode.DIAGNOSTIC, null, answered, 1) ?: break
            val right = answered != 1
            first.recordAnswer(course.id, step.exercise, Verdict(if (right) 1 else 0, 1, if (right) emptyList() else step.exercise.notions))
        }
        fun state(progress: org.divnova.core.engine.ffi.CourseProgress) =
            progress.notions.filter { it.right + it.wrong > 0u }.map { listOf(it.notion, it.level, it.weak, it.right, it.wrong, it.nextReview) }
        val before = state(first.progress(course.id))
        val (history, days) = first.history(course.id) to first.days(course.id)
        val identities = db.library().notions(course.id).associate { it.label to it.id }
        assertTrue(before.size >= 2)

        // As if they had been stored by an engine that named and cut every notion otherwise.
        sql {
            execSQL("UPDATE notions SET label = 'x' || label, stems = 'x' || stems")
            execSQL("UPDATE answers SET notions = 'x', missed = CASE WHEN missed = '' THEN '' ELSE 'x' END WHERE notions NOT LIKE '%' || char(10) || '%'")
        }
        val second = start()
        assertEquals(before, state(second.progress(course.id)))
        assertEquals(history, second.history(course.id))
        assertEquals(days, second.days(course.id))
        val after = db.library().notions(course.id).filter { it.current }.associate { it.label to it.id }
        for (notion in before) assertEquals(identities[notion[0]], after[notion[0]])
    }

    @Test
    fun aRenamedNotionKeepsItsProgressInFrench() = survivesARename(french)

    @Test
    fun aRenamedNotionKeepsItsProgressInEnglish() = survivesARename(english)

    @Test
    fun aDeletionIsDoneEntirelyOrNotAtAll() = runBlocking {
        val repository = start()
        val (gone, kept) = repository.add(french) to repository.add(english)
        for (course in listOf(gone, kept)) {
            val step = repository.nextStep(course.id, SessionMode.DIAGNOSTIC, null, 0, 1)!!
            repository.recordAnswer(course.id, step.exercise, Verdict(1, 1))
            repository.progress(course.id)
            db.training().insert(TrainingEntity(0, "TIME", course.id, "t", "k", "", "MATCHING", 1, false, 1))
        }
        db.training().insert(TrainingEntity(0, "MATH", "", "m", "fraction.add", "", "RECALL", 1, false, 1))
        val tables = listOf("answers", "skills", "training", "notions")
        fun rows(id: String) = tables.map { count(it, "courseId = '$id'") }
        val (before, others) = rows(gone.id) to rows(kept.id)
        assertTrue(before.all { it > 0 })

        // The last step fails: nothing may be missing.
        sql { execSQL("CREATE TRIGGER refuse BEFORE DELETE ON courses BEGIN SELECT RAISE(ABORT, 'refused'); END") }
        val refusing = start()
        assertTrue(runCatching { refusing.delete(gone.id) }.isFailure)
        assertEquals(before, rows(gone.id))
        assertEquals(french, refusing.file(gone.id).readText())
        assertEquals(1, refusing.progress(gone.id).notions.count { it.right > 0u })

        sql { execSQL("DROP TRIGGER refuse") }
        val last = start()
        last.delete(gone.id)
        assertEquals(tables.map { 0 }, rows(gone.id))
        assertEquals(others, rows(kept.id))
        assertEquals(1, count("training", "area = 'MATH'"))
        assertEquals(listOf(kept.id), last.courses.first().map { it.id })
        assertEquals(listOf(kept.id), folder.list()!!.toList())
    }

    @Test
    fun aStartPutsTheLibraryInOrder() = runBlocking {
        val course = start().add(french)
        val (half, lost, broken) = List(3) { UUID.randomUUID().toString() }
        File(folder, "$half.part").writeText("half")
        File(folder, lost).writeText("# Trading\n\n$english")
        File(folder, broken).writeText("%PDF-1.7 broken")
        // Stopped while this one was being deleted, before the library forgot it.
        assertTrue(File(folder, course.id).renameTo(File(folder, "${course.id}.gone")))

        val repository = start()
        repository.recover()
        assertEquals(setOf(course.id, lost), repository.courses.first().map { it.id }.toSet())
        assertEquals("Trading", repository.find(lost)!!.title)
        assertEquals(setOf(course.id, lost), folder.list()!!.toSet())
        assertTrue(repository.progress(course.id).notions.isNotEmpty())
        assertTrue(repository.progress(lost).notions.isNotEmpty())
        // Nothing moves at the next start.
        start().recover()
        assertEquals(setOf(course.id, lost), folder.list()!!.toSet())
    }

    @Test
    fun aStoppedImportLeavesNothing() = runBlocking {
        val repository = start()
        val long = (0 until 40_000).joinToString("") { "La cellule numéro $it est l'unité de base du tissu ${it % 977}. " }
        val import = launch(Dispatchers.Default) { repository.add(long) }
        while (folder.list().isNullOrEmpty()) delay(10)
        import.cancelAndJoin()
        assertTrue(import.isCancelled)
        assertEquals(0, repository.courses.first().size)
        assertEquals(0, folder.list()!!.size)
        assertNotNull(repository.add(french))
    }
}
