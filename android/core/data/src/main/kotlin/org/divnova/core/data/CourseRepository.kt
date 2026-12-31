package org.divnova.core.data

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import androidx.room.Room
import java.io.File
import java.io.IOException
import java.util.TimeZone
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.divnova.core.engine.CourseEngine
import org.divnova.core.engine.MathEngine
import org.divnova.core.engine.Verdict
import org.divnova.core.engine.cleanTitle
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.Course
import org.divnova.core.engine.ffi.CourseProgress
import org.divnova.core.engine.ffi.CourseTimeline
import org.divnova.core.engine.ffi.ExerciseItem
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.SessionStep
import org.divnova.core.engine.ffi.TimeExercise
import org.divnova.core.engine.ffi.TimeVerdict
import org.divnova.core.engine.kind
import org.divnova.core.engine.titleFromFileName

/** What past answers say about a learner, for one course. */
data class History(val weakNotions: List<String> = emptyList(), val seen: List<String> = emptyList())

/** A notion is weak while the last answer about it was wrong. */
internal fun historyOf(answers: List<AnswerEntity>): History {
    val last = LinkedHashMap<String, Boolean>()
    for (answer in answers) {
        val missed = answer.missedNotions
        answer.notions.names().forEach { last[it] = it !in missed }
    }
    return History(last.filterValues { !it }.keys.toList(), answers.map { it.exerciseId }.distinct())
}

internal fun String.names(): List<String> = lines().filter { it.isNotEmpty() }

/** An older wrong answer does not say which notion was missed: all of them are to see again. */
private val AnswerEntity.missedNotions: List<String>
    get() = missed?.names() ?: if (correct) emptyList() else notions.names()

internal fun AnswerEntity.toAttempt() = AttemptRecord(
    exercise = exerciseId,
    notions = notions.names(),
    missed = missedNotions,
    kind = ExerciseKind.entries.firstOrNull { it.name == kind },
    difficulty = (difficulty ?: 1).toUByte(),
    diagnostic = diagnostic ?: false,
    at = answeredAt,
)

internal fun TrainingEntity.toAttempt() = AttemptRecord(
    exercise = exerciseId,
    notions = skills.names(),
    missed = missed.names(),
    kind = ExerciseKind.entries.firstOrNull { it.name == kind },
    difficulty = difficulty.toUByte(),
    diagnostic = diagnostic,
    at = answeredAt,
)

/** What the application keeps on the phone. Create it once: everything shares one database. */
class Storage(private val context: Context) {
    private val database = Room.databaseBuilder(context, CourseDatabase::class.java, "divnova.db").addMigrations(*MIGRATIONS).build()

    fun courses(engine: CourseEngine) = CourseRepository(
        context, database.courses(), database.answers(), database.skills(), database.training(), engine,
    )

    fun math(engine: MathEngine) = MathRepository(database.training(), engine)
}

/** Answers of one day. */
data class StudyDay(val at: Long, val right: Int, val total: Int, val diagnostic: Boolean)

/** Most recent day first. A diagnostic is kept apart: it measures, it is not practice. */
internal fun daysOf(answers: List<AnswerEntity>, zone: TimeZone = TimeZone.getDefault()): List<StudyDay> =
    answers.groupBy { (it.answeredAt + zone.getOffset(it.answeredAt)).floorDiv(DAY) to (it.diagnostic == true) }
        .map { (key, group) -> StudyDay(group.maxOf { it.answeredAt }, group.count { it.correct }, group.size, key.second) }
        .sortedByDescending { it.at }

private const val DAY = 86_400_000L

/** Courses stored on this phone. Nothing here uses the network. */
class CourseRepository(
    private val context: Context,
    private val dao: CourseDao,
    private val answers: AnswerDao,
    private val skillDao: SkillDao,
    private val training: TrainingDao,
    val engine: CourseEngine,
) {
    private val folder = File(context.filesDir, "courses")
    private val lock = Mutex()
    private var opened: Pair<String, Course>? = null

    val courses: Flow<List<CourseEntity>> = dao.observeAll()

    /** Last known state of every notion of every course already worked on. */
    val skills: Flow<List<SkillEntity>> = skillDao.observeAll()

    suspend fun find(id: String): CourseEntity? = dao.find(id)

    fun observe(id: String): Flow<CourseEntity?> = dao.observe(id)

    fun file(id: String): File = File(folder, id)

    /**
     * Copies the chosen document into private storage, analyses it and adds it to
     * the library. A document that cannot be analysed is not kept.
     */
    suspend fun import(uri: Uri): CourseEntity {
        val id = UUID.randomUUID().toString()
        val target = file(id)
        try {
            withContext(Dispatchers.IO) { copy(uri, target) }
            val course = engine.open(target)
            val info = course.info()
            val entity = CourseEntity(
                id = id,
                title = withContext(Dispatchers.IO) { displayName(uri) } ?: id.take(8),
                isPdf = withContext(Dispatchers.IO) { isPdf(target) },
                pageCount = info.pageCount.toInt(),
                paginated = info.paginated,
                importedAt = System.currentTimeMillis(),
            )
            dao.insert(entity)
            recognise(id, entity.title, course)
            lock.withLock { opened = id to course }
            return entity
        } catch (failure: Throwable) {
            withContext(NonCancellable + Dispatchers.IO) { target.delete() }
            throw failure
        }
    }

    /** Analysed course. The last one stays in memory, so moving between screens is immediate. */
    suspend fun open(id: String): Course = lock.withLock {
        opened?.takeIf { it.first == id }?.second ?: engine.open(file(id)).also { course ->
            opened = id to course
            // Courses imported before subjects existed get theirs now.
            dao.find(id)?.takeIf { it.subjectLevel == null }?.let { recognise(id, it.title, course) }
        }
    }

    private suspend fun recognise(id: String, title: String, course: Course) {
        val guess = engine.read(course) { subject(title) }
        val level = if (guess.subject == null) 0 else if (guess.sure) 2 else 1
        dao.saveSubject(id, level, guess.suggestions.joinToString(","), guess.words.joinToString("\n"))
    }

    /** Subject given by the learner; null goes back to the recognised one. */
    suspend fun chooseSubject(id: String, subject: String?) = dao.chooseSubject(id, subject)

    suspend fun markOpened(id: String) = dao.markOpened(id, System.currentTimeMillis())

    suspend fun saveChapter(id: String, chapter: Int) = dao.saveChapter(id, chapter)

    /** Renames a course. An empty title is ignored. */
    suspend fun rename(id: String, title: String) {
        cleanTitle(title)?.let { dao.rename(id, it) }
    }

    suspend fun recordAnswer(courseId: String, exercise: ExerciseItem, verdict: Verdict, diagnostic: Boolean = false) {
        answers.insert(
            AnswerEntity(
                courseId = courseId,
                exerciseId = exercise.id,
                notions = exercise.notions.joinToString("\n"),
                correct = verdict.correct,
                answeredAt = System.currentTimeMillis(),
                missed = verdict.missed.joinToString("\n"),
                kind = exercise.kind.name,
                difficulty = exercise.difficulty.toInt(),
                diagnostic = diagnostic,
            ),
        )
    }

    private suspend fun attempts(courseId: String) = answers.of(courseId).map { it.toAttempt() }

    /** Where the learner stands in a course, worked out from every answer. */
    suspend fun progress(courseId: String): CourseProgress {
        val course = open(courseId)
        val attempts = attempts(courseId)
        val progress = engine.read(course) { progress(attempts, System.currentTimeMillis()) }
        skillDao.replace(
            courseId,
            progress.notions.mapIndexed { i, n -> SkillEntity(courseId, i, n.notion, n.level.ordinal, n.weak, n.nextReview) },
        )
        return progress
    }

    /** Next exercise of a session, or null when it is over. */
    suspend fun nextStep(courseId: String, mode: SessionMode, chapter: Int?, answered: Int, seed: Long): SessionStep? {
        val course = open(courseId)
        val attempts = attempts(courseId)
        return engine.read(course) {
            nextStep(mode, chapter?.toUInt(), attempts, answered.toUInt(), System.currentTimeMillis(), seed.toULong())
        }
    }

    suspend fun days(courseId: String): List<StudyDay> = daysOf(answers.of(courseId))

    suspend fun history(courseId: String): History = historyOf(answers.of(courseId))

    suspend fun timeline(courseId: String): Pair<CourseTimeline, List<MasteryLevel>> {
        val course = open(courseId)
        val attempts = timeAttempts(courseId)
        return engine.read(course) { timeline() to timeLevels(attempts) }
    }

    /** Next exercise about the order of events, or null when there is nothing left to ask. */
    suspend fun nextTimeExercise(courseId: String, answered: Int, seed: Long): TimeExercise? {
        val course = open(courseId)
        val attempts = timeAttempts(courseId)
        return engine.read(course) { timeExercise(attempts, answered.toUInt(), System.currentTimeMillis(), seed.toULong()) }
    }

    suspend fun recordTimeAnswer(courseId: String, exercise: TimeExercise, verdict: TimeVerdict) {
        training.insert(
            TrainingEntity(
                area = Area.TIME.name,
                courseId = courseId,
                exerciseId = exercise.id,
                skills = exercise.items.joinToString("\n") { it.key },
                missed = verdict.missed.joinToString("\n") { exercise.items[it.toInt()].key },
                kind = exercise.kind.name,
                difficulty = exercise.difficulty.toInt(),
                diagnostic = false,
                answeredAt = System.currentTimeMillis(),
            ),
        )
    }

    private suspend fun timeAttempts(courseId: String) = training.of(Area.TIME.name, courseId).map { it.toAttempt() }

    suspend fun delete(id: String) {
        dao.delete(id)
        answers.deleteOf(id)
        skillDao.deleteOf(id)
        training.deleteOf(id)
        lock.withLock { if (opened?.first == id) opened = null }
        withContext(Dispatchers.IO) { file(id).delete() }
    }

    private fun copy(uri: Uri, target: File) {
        folder.mkdirs()
        val input = context.contentResolver.openInputStream(uri) ?: throw IOException("no content")
        input.use { source ->
            target.outputStream().use { sink ->
                val buffer = ByteArray(64 * 1024)
                var total = 0L
                while (true) {
                    val count = source.read(buffer)
                    if (count < 0) break
                    total += count
                    // Stop early instead of filling the phone.
                    if (total > MAX_BYTES) throw CoreException.TooLarge(MAX_BYTES.toULong())
                    sink.write(buffer, 0, count)
                }
            }
        }
    }

    private fun displayName(uri: Uri): String? =
        context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
            if (cursor.moveToFirst()) cursor.getString(0)?.let(::titleFromFileName) else null
        }

    private fun isPdf(file: File): Boolean = file.inputStream().use { input ->
        val head = ByteArray(1024)
        val count = input.read(head).coerceAtLeast(0)
        String(head, 0, count, Charsets.ISO_8859_1).contains("%PDF-")
    }

    private companion object {
        const val MAX_BYTES = 64L * 1024 * 1024
    }
}
