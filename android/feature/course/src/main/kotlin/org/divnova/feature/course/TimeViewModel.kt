package org.divnova.feature.course

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlin.random.Random
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import org.divnova.core.data.CourseRepository
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.TimeExercise
import org.divnova.core.engine.ffi.TimeTask
import org.divnova.core.engine.ffi.TimeVerdict
import org.divnova.core.engine.ffi.checkTime

/** Exercise being done. [order] holds item numbers from first to last, [dates] a date number for each item. */
data class TimeWork(
    val exercise: TimeExercise,
    val paginated: Boolean,
    val order: List<Int> = exercise.items.indices.toList(),
    val dates: Map<Int, Int> = emptyMap(),
    val first: Int? = null,
    val verdict: TimeVerdict? = null,
) {
    val answer: List<Int>?
        get() = when (exercise.task) {
            TimeTask.FIRST -> first?.let(::listOf)
            TimeTask.ORDER -> order
            TimeTask.DATES -> exercise.items.indices.map { dates[it] ?: return null }
        }
}

sealed interface TimeState {
    data object Loading : TimeState
    data object Failed : TimeState

    /** The course holds no certain order to ask about. */
    data object Nothing : TimeState
    data class Working(val work: TimeWork) : TimeState
    data class Finished(val right: Int, val total: Int) : TimeState
}

/** [items] with the one at [from] moved to [to]. */
internal fun <T> moved(items: List<T>, from: Int, to: Int): List<T> =
    if (from !in items.indices || to !in items.indices) items
    else items.toMutableList().apply { add(to, removeAt(from)) }

class TimeViewModel(private val repository: CourseRepository, private val courseId: String) : ViewModel() {
    private val _state = MutableStateFlow<TimeState>(TimeState.Loading)
    val state: StateFlow<TimeState> = _state.asStateFlow()

    private val seed = Random.nextLong(1, Int.MAX_VALUE.toLong())
    private var answered = 0
    private var right = 0

    init {
        load()
    }

    private fun load() {
        _state.value = TimeState.Loading
        viewModelScope.launch {
            _state.value = try {
                val paginated = repository.engine.read(repository.open(courseId)) { info().paginated }
                val exercise = repository.nextTimeExercise(courseId, answered, seed)
                when {
                    exercise != null -> TimeState.Working(TimeWork(exercise, paginated))
                    answered == 0 -> TimeState.Nothing
                    else -> TimeState.Finished(right, answered)
                }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: CoreException) {
                TimeState.Failed
            }
        }
    }

    fun move(from: Int, to: Int) = change { it.copy(order = moved(it.order, from, to)) }

    fun choose(item: Int) = change { it.copy(first = item) }

    fun give(item: Int, date: Int) = change { work ->
        // A date is used once: giving it here takes it back from elsewhere.
        work.copy(dates = work.dates.filterValues { it != date } + (item to date))
    }

    fun check() {
        val work = (_state.value as? TimeState.Working)?.work ?: return
        val answer = work.answer ?: return
        if (work.verdict != null) return
        val exercise = work.exercise
        val verdict = checkTime(exercise.task, exercise.answer, answer.map { it.toUInt() }) ?: return
        _state.value = TimeState.Working(work.copy(verdict = verdict))
        if (verdict.right) right++
        viewModelScope.launch { repository.recordTimeAnswer(courseId, exercise, verdict) }
    }

    fun next() {
        answered++
        load()
    }

    private fun change(block: (TimeWork) -> TimeWork) = _state.update {
        if (it is TimeState.Working && it.work.verdict == null) TimeState.Working(block(it.work)) else it
    }
}
