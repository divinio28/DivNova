package org.divnova.feature.course

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import org.divnova.core.data.CourseEntity
import org.divnova.core.data.CourseRepository
import org.divnova.core.data.History
import org.divnova.core.data.StudyDay
import org.divnova.core.engine.ffi.LessonStep
import org.divnova.core.engine.ffi.Answer
import org.divnova.core.engine.ffi.Chapter
import org.divnova.core.engine.ffi.ConceptDetail
import org.divnova.core.engine.ffi.ConceptItem
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.Course
import org.divnova.core.engine.ffi.CourseProgress
import org.divnova.core.engine.ffi.CourseTimeline
import org.divnova.core.engine.ffi.ExerciseItem
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.PracticeRequest

/** Result of a read on a course. */
sealed interface Load<out T> {
    data object Pending : Load<Nothing>
    data class Ready<T>(val value: T) : Load<T>
    data object Failed : Load<Nothing>
}

data class CourseOverview(
    val title: String,
    val paginated: Boolean,
    val chapters: List<Chapter>,
    val concepts: List<ConceptItem>,
)

data class Lesson(val title: String?, val paginated: Boolean, val steps: List<LessonStep>)

data class ConceptSheet(val paginated: Boolean, val detail: ConceptDetail, val exercises: Int)

/** Wishes of the learner. Kept in the address of the screen, so it survives a restart. */
data class PracticeChoice(
    val chapter: Int? = null,
    val concept: Int? = null,
    val kinds: Set<ExerciseKind> = emptySet(),
    val count: Int = 10,
    val mistakesFirst: Boolean = false,
)

/** What the course can offer for a chapter. */
data class PracticeOffer(
    val available: Map<ExerciseKind, Int>,
    val weakNotions: List<String>,
    /** Exercises written in the document itself. */
    val written: Int = 0,
)

/** Time in a course, with the level of each event then of each step. */
data class TimelineOverview(val timeline: CourseTimeline, val levels: List<MasteryLevel>)

/** Progress in a course, and the days it comes from. */
data class ProgressOverview(val progress: CourseProgress, val days: List<StudyDay>)

data class Practice(val paginated: Boolean, val exercises: List<ExerciseItem>)

data class ReaderSource(val file: File, val isPdf: Boolean, val course: Course, val pageCount: Int)

/** Reads one course. Every screen of the course has its own instance; the analysis itself is shared. */
class CourseViewModel(private val repository: CourseRepository, private val courseId: String) : ViewModel() {

    /** The course as stored: its subject changes when the learner corrects it. */
    val stored: StateFlow<CourseEntity?> =
        repository.observe(courseId).stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), null)

    fun chooseSubject(subject: String?) {
        viewModelScope.launch { repository.chooseSubject(courseId, subject) }
    }

    private val _overview = MutableStateFlow<Load<CourseOverview>>(Load.Pending)
    val overview: StateFlow<Load<CourseOverview>> = _overview.asStateFlow()

    private val _lesson = MutableStateFlow<Load<Lesson>>(Load.Pending)
    val lesson: StateFlow<Load<Lesson>> = _lesson.asStateFlow()

    private val _concept = MutableStateFlow<Load<ConceptSheet>>(Load.Pending)
    val concept: StateFlow<Load<ConceptSheet>> = _concept.asStateFlow()

    private val _progress = MutableStateFlow<Load<ProgressOverview>>(Load.Pending)
    val progress: StateFlow<Load<ProgressOverview>> = _progress.asStateFlow()

    private val _timeline = MutableStateFlow<Load<TimelineOverview>>(Load.Pending)
    val timeline: StateFlow<Load<TimelineOverview>> = _timeline.asStateFlow()

    private val _reader = MutableStateFlow<Load<ReaderSource>>(Load.Pending)
    val reader: StateFlow<Load<ReaderSource>> = _reader.asStateFlow()

    private val _answer = MutableStateFlow<Answer?>(null)
    val answer: StateFlow<Answer?> = _answer.asStateFlow()

    private val _offer = MutableStateFlow<Load<PracticeOffer>>(Load.Pending)
    val offer: StateFlow<Load<PracticeOffer>> = _offer.asStateFlow()

    private val _practice = MutableStateFlow<Load<Practice>>(Load.Pending)
    val practice: StateFlow<Load<Practice>> = _practice.asStateFlow()

    /** Answers given on this screen; each graded one is kept for the next choice of exercises. */
    val answers = AnswerBook { exercise, verdict ->
        viewModelScope.launch { repository.recordAnswer(courseId, exercise, verdict) }
    }

    private var offerJob: Job? = null

    fun loadOffer(chapter: Int?) {
        // Only the last chosen chapter matters.
        offerJob?.cancel()
        _offer.value = Load.Pending
        offerJob = load(_offer) { course ->
            val weak = repository.history(courseId).weakNotions
            val available = repository.engine.read(course) {
                ExerciseKind.entries.associateWith { kind ->
                    practice(request(PracticeChoice(chapter = chapter, kinds = setOf(kind), count = 0))).available.toInt()
                }
            }
            PracticeOffer(available, weak, repository.engine.read(course) { worksheet().size })
        }
    }

    fun loadPractice(choice: PracticeChoice): Unit = start(_practice) { course ->
        val history = repository.history(courseId)
        repository.engine.read(course) {
            Practice(info().paginated, practice(request(choice, history, System.currentTimeMillis())).exercises)
        }
    }

    /** Starts again with some exercises only. */
    fun repeat(exercises: List<ExerciseItem>) {
        val current = (_practice.value as? Load.Ready)?.value ?: return
        exercises.forEach(answers::retry)
        _practice.value = Load.Ready(current.copy(exercises = exercises))
    }

    private fun request(choice: PracticeChoice, history: History = History(), seed: Long = 1) = PracticeRequest(
        chapter = choice.chapter?.toUInt(),
        concept = choice.concept?.toUInt(),
        kinds = choice.kinds.toList(),
        count = choice.count.toUInt(),
        weakNotions = if (choice.mistakesFirst) history.weakNotions else emptyList(),
        seen = history.seen,
        seed = seed.toULong(),
    )

    fun loadOverview(): Unit = start(_overview) { course ->
        repository.markOpened(courseId)
        val title = repository.find(courseId)?.title.orEmpty()
        repository.engine.read(course) { CourseOverview(title, info().paginated, chapters(), concepts(MAX_CONCEPTS)) }
    }

    fun loadLesson(chapter: Int): Unit = start(_lesson) { course ->
        repository.saveChapter(courseId, chapter)
        repository.engine.read(course) {
            Lesson(chapters().getOrNull(chapter)?.title, info().paginated, lesson(chapter.toUInt(), System.currentTimeMillis().toULong()))
        }
    }

    fun loadConcept(index: Int): Unit = start(_concept) { course ->
        repository.engine.read(course) { concept(index.toUInt())?.let {
                val offer = practice(request(PracticeChoice(concept = index, count = 0)))
                ConceptSheet(info().paginated, it, offer.available.toInt())
            } }
    }

    fun loadProgress() = refresh(_progress) { ProgressOverview(repository.progress(courseId), repository.days(courseId)) }

    fun loadTimeline() = refresh(_timeline) {
        repository.timeline(courseId).let { (timeline, levels) -> TimelineOverview(timeline, levels) }
    }

    /** Read again each time: what was shown stays until the new state is ready. */
    private fun <T> refresh(target: MutableStateFlow<Load<T>>, read: suspend () -> T) {
        viewModelScope.launch {
            target.value = try {
                Load.Ready(read())
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: CoreException) {
                Load.Failed
            }
        }
    }

    fun loadReader(): Unit = start(_reader) { course ->
        val entity = repository.find(courseId)
        entity?.let { ReaderSource(repository.file(courseId), it.isPdf, course, it.pageCount) }
    }

    fun ask(question: String) {
        if (question.isBlank()) return
        viewModelScope.launch {
            try {
                val course = repository.open(courseId)
                _answer.value = repository.engine.read(course) { ask(question, MAX_PASSAGES) }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: CoreException) {
                _overview.value = Load.Failed
            }
        }
    }

    private fun <T : Any> start(target: MutableStateFlow<Load<T>>, read: suspend (Course) -> T?) {
        load(target, read)
    }

    /** Loads once; a screen that comes back keeps what it had. */
    private fun <T : Any> load(target: MutableStateFlow<Load<T>>, read: suspend (Course) -> T?): Job? {
        if (target.value is Load.Ready) return null
        target.value = Load.Pending
        return viewModelScope.launch {
            target.value = try {
                read(repository.open(courseId))?.let { Load.Ready(it) } ?: Load.Failed
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: CoreException) {
                Load.Failed
            }
        }
    }

    private companion object {
        val MAX_CONCEPTS = 40u
        val MAX_PASSAGES = 8u
    }
}
