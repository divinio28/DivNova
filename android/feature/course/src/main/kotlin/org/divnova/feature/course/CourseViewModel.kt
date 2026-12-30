package org.divnova.feature.course

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import org.divnova.core.data.CourseRepository
import org.divnova.core.engine.LessonStep
import org.divnova.core.engine.ffi.Answer
import org.divnova.core.engine.ffi.Chapter
import org.divnova.core.engine.ffi.ConceptDetail
import org.divnova.core.engine.ffi.ConceptItem
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.Course
import org.divnova.core.engine.lesson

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

data class ConceptSheet(val paginated: Boolean, val detail: ConceptDetail)

data class ReaderSource(val file: File, val isPdf: Boolean, val course: Course, val pageCount: Int)

/** Reads one course. Every screen of the course has its own instance; the analysis itself is shared. */
class CourseViewModel(private val repository: CourseRepository, private val courseId: String) : ViewModel() {

    private val _overview = MutableStateFlow<Load<CourseOverview>>(Load.Pending)
    val overview: StateFlow<Load<CourseOverview>> = _overview.asStateFlow()

    private val _lesson = MutableStateFlow<Load<Lesson>>(Load.Pending)
    val lesson: StateFlow<Load<Lesson>> = _lesson.asStateFlow()

    private val _concept = MutableStateFlow<Load<ConceptSheet>>(Load.Pending)
    val concept: StateFlow<Load<ConceptSheet>> = _concept.asStateFlow()

    private val _reader = MutableStateFlow<Load<ReaderSource>>(Load.Pending)
    val reader: StateFlow<Load<ReaderSource>> = _reader.asStateFlow()

    private val _answer = MutableStateFlow<Answer?>(null)
    val answer: StateFlow<Answer?> = _answer.asStateFlow()

    fun loadOverview() = load(_overview) { course ->
        repository.markOpened(courseId)
        val title = repository.find(courseId)?.title.orEmpty()
        repository.engine.read(course) { CourseOverview(title, info().paginated, chapters(), concepts(MAX_CONCEPTS)) }
    }

    fun loadLesson(chapter: Int) = load(_lesson) { course ->
        repository.saveChapter(courseId, chapter)
        repository.engine.read(course) {
            Lesson(chapters().getOrNull(chapter)?.title, info().paginated, lesson(chapter.toUInt()))
        }
    }

    fun loadConcept(index: Int) = load(_concept) { course ->
        repository.engine.read(course) { concept(index.toUInt())?.let { ConceptSheet(info().paginated, it) } }
    }

    fun loadReader() = load(_reader) { course ->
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

    /** Loads once; a screen that comes back keeps what it had. */
    private fun <T : Any> load(target: MutableStateFlow<Load<T>>, read: suspend (Course) -> T?) {
        if (target.value is Load.Ready) return
        target.value = Load.Pending
        viewModelScope.launch {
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
