package org.divnova.feature.course

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import org.divnova.core.data.CourseRepository
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.SheetCheck
import org.divnova.core.engine.ffi.SheetExercise
import org.divnova.core.engine.ffi.sameNumber

/** One exercise of the document, as the learner left it. */
data class SheetWork(
    val exercise: SheetExercise,
    /** How it was answered last, now or another day. Null when never done. */
    val right: Boolean?,
    val typed: String = "",
    val choice: Int? = null,
    /** The solution of the document is on the screen. */
    val revealed: Boolean = false,
    /** Decided by comparing with the document, or by the learner. Null while it is open. */
    val verdict: Boolean? = null,
) {
    val answered: Boolean
        get() = when (exercise.check) {
            is SheetCheck.Choice, is SheetCheck.TrueFalse -> choice != null
            else -> typed.isNotBlank()
        }

    /** What the document proves about the answer: nothing when words have to be compared. */
    val proved: Boolean?
        get() = when (val check = exercise.check) {
            is SheetCheck.Choice -> choice?.let { it == check.correct.toInt() }
            is SheetCheck.TrueFalse -> check.truth?.let { truth -> choice?.let { (it == 0) == truth } }
            // Another number may be the same answer written differently: only a match proves something.
            is SheetCheck.Number -> if (sameNumber(check.expected, typed)) true else null
            SheetCheck.Compare -> null
        }
}

data class Sheet(val paginated: Boolean, val works: List<SheetWork>, val at: Int? = null) {
    val current: SheetWork? get() = at?.let(works::getOrNull)
}

/** Exercises written in the document, done one after the other or picked in the list. */
class SheetViewModel(private val repository: CourseRepository, private val courseId: String) : ViewModel() {
    private val _state = MutableStateFlow<Load<Sheet>>(Load.Pending)
    val state: StateFlow<Load<Sheet>> = _state.asStateFlow()

    init {
        load()
    }

    fun load() {
        _state.value = Load.Pending
        viewModelScope.launch {
            _state.value = try {
                val paginated = repository.engine.read(repository.open(courseId)) { info().paginated }
                Load.Ready(Sheet(paginated, repository.worksheet(courseId).map { (exercise, right) -> SheetWork(exercise, right) }))
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: CoreException) {
                Load.Failed
            }
        }
    }

    /** Opens an exercise; done before, it starts again with an empty answer. */
    fun open(index: Int) = change { sheet ->
        sheet.copy(at = index, works = sheet.works.mapIndexed { i, w -> if (i == index) SheetWork(w.exercise, w.right) else w })
    }

    fun list() = change { it.copy(at = null) }

    fun next() {
        val sheet = (_state.value as? Load.Ready)?.value ?: return
        val next = (sheet.at ?: return) + 1
        if (next < sheet.works.size) open(next) else list()
    }

    fun type(text: String) = work { if (it.revealed) it else it.copy(typed = text) }

    fun choose(option: Int) = work { if (it.revealed) it else it.copy(choice = option) }

    /** Shows the solution of the document, and marks the answer when the document settles it. */
    fun reveal() {
        val before = current() ?: return
        if (before.revealed) return
        work { it.copy(revealed = true) }
        before.proved.takeIf { before.answered && before.exercise.solution != null }?.let(::decide)
    }

    /** The learner compared with the solution. */
    fun decide(right: Boolean) {
        val work = current() ?: return
        if (!work.revealed || work.verdict != null || work.exercise.solution == null) return
        work { it.copy(verdict = right, right = right) }
        viewModelScope.launch { repository.recordSheetAnswer(courseId, work.exercise, right) }
    }

    private fun current(): SheetWork? = (_state.value as? Load.Ready)?.value?.current

    private fun change(block: (Sheet) -> Sheet) = _state.update { if (it is Load.Ready) Load.Ready(block(it.value)) else it }

    private fun work(block: (SheetWork) -> SheetWork) = change { sheet ->
        sheet.copy(works = sheet.works.mapIndexed { i, w -> if (i == sheet.at) block(w) else w })
    }
}
