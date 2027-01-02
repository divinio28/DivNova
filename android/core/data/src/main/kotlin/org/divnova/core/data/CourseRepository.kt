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
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.divnova.core.engine.CourseEngine
import org.divnova.core.engine.DiagramEngine
import org.divnova.core.engine.MathEngine
import org.divnova.core.engine.Notion
import org.divnova.core.engine.Verdict
import org.divnova.core.engine.cleanTitle
import org.divnova.core.engine.ffi.ActivityInfo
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
import org.divnova.core.engine.ffi.SheetExercise
import org.divnova.core.engine.ffi.SubjectGuess
import org.divnova.core.engine.ffi.TimeExercise
import org.divnova.core.engine.ffi.TimeVerdict
import org.divnova.core.engine.kind
import org.divnova.core.engine.labelsNow
import org.divnova.core.engine.notionsAfter
import org.divnova.core.engine.placeOf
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

/** The same answer with the labels its notions have today. */
internal fun AnswerEntity.withLabels(labels: Map<Long, String>): AnswerEntity = copy(
    notions = labelsNow(notions.names(), notionIds?.ids(), labels).joinToString("\n"),
    missed = missed?.let { labelsNow(it.names(), missedIds?.ids(), labels).joinToString("\n") },
)

private fun String.ids(): List<Long> = names().map { it.toLong() }

internal fun NotionEntity.toNotion() = Notion(id, label, stems, definitions.names(), current)

internal fun Notion.toEntity(courseId: String) =
    NotionEntity(id, courseId, label, stems, definitions.joinToString("\n"), current)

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

/** An answer about a notion that is not stored keeps its labels only, and is linked at the next opening. */
internal fun AnswerEntity.withIdentities(known: List<NotionEntity>): AnswerEntity {
    val ids = known.filter { it.current }.associate { it.label to it.id }
    val all = notions.names().map { ids[it] ?: return this }
    return copy(
        notionIds = all.joinToString("\n"),
        missedIds = missed?.names()?.map { ids[it] ?: return this }?.joinToString("\n"),
    )
}

/** What the application keeps on the phone. Create it once: everything shares one database. */
class Storage(private val context: Context) {
    private val database = Room.databaseBuilder(context, CourseDatabase::class.java, "divnova.db").addMigrations(*MIGRATIONS).build()

    fun courses(engine: CourseEngine) = CourseRepository(
        context, database.courses(), database.answers(), database.skills(), database.training(), database.library(), engine,
    )

    fun math(engine: MathEngine) = MathRepository(database.training(), engine)

    fun diagrams(engine: DiagramEngine) = DiagramRepository(database.training(), engine)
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
@Suppress("LongParameterList") // one for each table
class CourseRepository(
    private val context: Context,
    private val dao: CourseDao,
    private val answers: AnswerDao,
    private val skillDao: SkillDao,
    private val training: TrainingDao,
    private val library: LibraryDao,
    val engine: CourseEngine,
    private val files: CourseFiles = CourseFiles(File(context.filesDir, "courses")),
) {
    private val lock = Mutex()
    private var opened: Pair<String, Course>? = null

    private val tidying = Mutex()
    private var found: List<String>? = null

    val courses: Flow<List<CourseEntity>> = dao.observeAll()

    /** Last known state of every notion of every course already worked on. */
    val skills: Flow<List<SkillEntity>> = skillDao.observeAll()

    suspend fun find(id: String): CourseEntity? = dao.find(id)

    fun observe(id: String): Flow<CourseEntity?> = dao.observe(id)

    fun file(id: String): File = files.file(id)

    /**
     * Copies the chosen document into private storage, analyses it and adds it to
     * the library. A document that cannot be analysed is not kept, and neither is one
     * whose import is cancelled.
     */
    suspend fun import(uri: Uri): CourseEntity {
        tidy()
        val id = UUID.randomUUID().toString()
        try {
            val target = files.incoming(id)
            withContext(Dispatchers.IO) { copy(uri, target) }
            val title = withContext(Dispatchers.IO) { displayName(uri) } ?: id.take(8)
            val course = engine.open(target)
            return store(id, title, target, course) { files.keep(id) }
        } catch (failure: Throwable) {
            // Once the course is stored, its document has taken its place and is not touched.
            withContext(NonCancellable + Dispatchers.IO) { if (dao.find(id) == null) files.drop(id) }
            throw failure
        }
    }

    /** From here nothing is cancelled: the course, its notions and its document go together. */
    private suspend fun store(id: String, title: String, source: File, course: Course, place: () -> Unit): CourseEntity {
        currentCoroutineContext().ensureActive()
        return withContext(NonCancellable) {
            val info = course.info()
            val guess = engine.read(course) { subject(title) }
            val entity = CourseEntity(
                id = id,
                title = title,
                isPdf = withContext(Dispatchers.IO) { isPdf(source) },
                pageCount = info.pageCount.toInt(),
                paginated = info.paginated,
                importedAt = System.currentTimeMillis(),
                subjectLevel = guess.level,
                subjectSuggestions = guess.suggestions.joinToString(","),
                subjectWords = guess.words.joinToString("\n"),
            )
            // In this order: if the application stops in between, [CourseFiles.tidy] finishes the move.
            dao.insert(entity)
            withContext(Dispatchers.IO) { place() }
            identify(id, course)
            lock.withLock { opened = id to course }
            entity
        }
    }

    /** Analysed course. The last one stays in memory, so moving between screens is immediate. */
    suspend fun open(id: String): Course {
        tidy()
        return lock.withLock {
            opened?.takeIf { it.first == id }?.second ?: engine.open(file(id)).also { course ->
                identify(id, course)
                opened = id to course
                // Courses imported before subjects existed get theirs now.
                dao.find(id)?.takeIf { it.subjectLevel == null }?.let { recognise(id, it.title, course) }
            }
        }
    }

    private suspend fun recognise(id: String, title: String, course: Course) {
        val guess = engine.read(course) { subject(title) }
        dao.saveSubject(id, guess.level, guess.suggestions.joinToString(","), guess.words.joinToString("\n"))
    }

    private val SubjectGuess.level: Int get() = if (subject == null) 0 else if (sure) 2 else 1

    /** Finds the notions of the course again among those already known, whatever their labels have become. */
    private suspend fun identify(id: String, course: Course) {
        val known = library.notions(id).map { it.toNotion() }
        val old = library.unlinked(id).flatMapTo(LinkedHashSet()) { it.notions.names() + it.missed.orEmpty().names() }
        val (notions, places) = engine.read(course) {
            val notions = notionsAfter(known)
            notions to old.associateWith { placeOf(it, notions) }
        }
        library.saveNotions(id, engine.version, notions.map { it.toEntity(id) }, places)
    }

    /** Puts the documents in order once after each start, before anything else uses them. */
    private suspend fun tidy() = tidying.withLock {
        if (found == null) found = withContext(NonCancellable + Dispatchers.IO) { files.tidy(dao.ids().toSet()) }
    }

    /**
     * Gives back to the library the documents that no course refers to, as when the application
     * was stopped during an import. One that cannot be read is an incomplete copy, and is removed.
     */
    suspend fun recover() {
        tidy()
        val documents = tidying.withLock { found.orEmpty().also { found = emptyList() } }
        for (id in documents) {
            val document = withContext(Dispatchers.IO) { files.attempt(id) }
            try {
                val course = engine.open(document)
                val title = course.chapters().firstNotNullOfOrNull { it.title }?.let(::cleanTitle) ?: id.take(8)
                store(id, title, document, course) { files.adopt(id) }
            } catch (failure: Throwable) {
                val unreadable = failure is CoreException && failure !is CoreException.Io &&
                    failure !is CoreException.Internal && failure !is CoreException.Cancelled
                withContext(NonCancellable + Dispatchers.IO) {
                    // Anything but a refusal of the document says nothing about it: it will be read again.
                    if (unreadable) files.drop(id) else if (!file(id).exists()) files.adopt(id)
                }
                if (!unreadable) throw failure
            }
        }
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
            ).withIdentities(library.notions(courseId)),
        )
    }

    private suspend fun answersOf(courseId: String): List<AnswerEntity> {
        val labels = library.notions(courseId).associate { it.id to it.label }
        return answers.of(courseId).map { it.withLabels(labels) }
    }

    private suspend fun attempts(courseId: String) = answersOf(courseId).map { it.toAttempt() }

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

    suspend fun history(courseId: String): History = historyOf(answersOf(courseId))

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

    suspend fun recordTimeAnswer(courseId: String, exercise: TimeExercise, verdict: TimeVerdict) =
        timeLog(courseId).save(exercise.activity, verdict.right, verdict.missed.map { exercise.items[it.toInt()].key })

    private fun timeLog(courseId: String) = TrainingLog(training, Area.TIME, courseId)

    /** Exercises written in the document, and for each one whether its last answer was right. Null when never done. */
    suspend fun worksheet(courseId: String): List<Pair<SheetExercise, Boolean?>> {
        val course = open(courseId)
        val last = sheetLog(courseId).attempts().associate { it.exercise to it.missed.isEmpty() }
        return engine.read(course) { worksheet() }.map { it to last[it.activity.exercise] }
    }

    suspend fun recordSheetAnswer(courseId: String, activity: ActivityInfo, right: Boolean) =
        sheetLog(courseId).save(activity, right)

    private fun sheetLog(courseId: String) = TrainingLog(training, Area.SHEET, courseId)

    private suspend fun timeAttempts(courseId: String) = timeLog(courseId).attempts()

    /** Removes a course, its document and its answers, or nothing at all. */
    suspend fun delete(id: String) {
        tidy()
        withContext(NonCancellable) {
            lock.withLock {
                withContext(Dispatchers.IO) { files.retire(id) }
                try {
                    library.deleteCourse(id)
                } catch (failure: Throwable) {
                    withContext(Dispatchers.IO) { files.restore(id) }
                    throw failure
                }
                if (opened?.first == id) opened = null
                withContext(Dispatchers.IO) { files.drop(id) }
            }
        }
    }

    private fun copy(uri: Uri, target: File) {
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
