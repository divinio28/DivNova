package org.divnova.feature.math

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlin.random.Random
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import org.divnova.core.data.MathRepository
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.MathExercise
import org.divnova.core.engine.ffi.MathVerdict
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.StepReason
import org.divnova.core.engine.ffi.TrainingSkill

/** One question of an exercise, as the learner left it. */
data class PartWork(
    val typed: String = "",
    val hint: Boolean = false,
    val verdict: MathVerdict? = null,
    /** Found, or its solution was shown: the next question can be asked. */
    val done: Boolean = false,
)

/** Exercise being done. A rotation loses nothing. */
data class MathWork(
    val exercise: MathExercise,
    /** Solved example to read first. */
    val example: MathExercise? = null,
    val reading: Boolean = example != null,
    /** Null for a similar exercise asked by the learner. */
    val reason: StepReason?,
    val position: Int,
    val length: Int,
    val parts: List<PartWork> = exercise.parts.map { PartWork() },
    /** Whether a mistake was made. The first answer to each question is the one that counts. */
    val missed: Boolean = false,
) {
    val current: Int get() = parts.indexOfFirst { !it.done }
    val complete: Boolean get() = current < 0
}

sealed interface MathState {
    data object Home : MathState
    data object Loading : MathState
    data object Failed : MathState
    data class Working(val work: MathWork) : MathState
    data class Finished(val right: Int, val total: Int) : MathState
}

class MathViewModel(private val repository: MathRepository) : ViewModel() {
    private val _state = MutableStateFlow<MathState>(MathState.Home)
    val state: StateFlow<MathState> = _state.asStateFlow()

    /** What the session is about. Null when no session is open. */
    private data class Session(val skill: String?, val mode: SessionMode, val language: CourseLanguage, val seed: Long)

    private var session: Session? = null
    private var answered = 0
    private var right = 0

    fun skills(language: CourseLanguage): Flow<List<TrainingSkill>> = repository.skills(language)

    fun start(skill: String?, mode: SessionMode, language: CourseLanguage) {
        session = Session(skill, mode, language, Random.nextLong(1, Int.MAX_VALUE.toLong()))
        answered = 0
        right = 0
        load()
    }

    fun leave() {
        session = null
        _state.value = MathState.Home
    }

    private fun load() {
        val current = session ?: return
        _state.value = MathState.Loading
        viewModelScope.launch {
            val turn = repository.next(current.skill, current.mode, answered, current.seed, current.language)
            _state.value = when {
                turn != null -> MathState.Working(
                    MathWork(turn.exercise, turn.example, reason = turn.reason, position = turn.position.toInt(), length = turn.length.toInt()),
                )
                answered == 0 -> MathState.Failed
                else -> MathState.Finished(right, answered)
            }
        }
    }

    fun startExercise() = change { it.copy(reading = false) }

    fun type(part: Int, text: String) = change { work ->
        // A new text makes the last correction out of date.
        work.withPart(part) { if (it.done) it else it.copy(typed = text, verdict = null) }
    }

    fun hint(part: Int) = change { work -> work.withPart(part) { it.copy(hint = true) } }

    fun check(part: Int, answer: String? = null) {
        val work = working() ?: return
        val typed = answer ?: work.parts[part].typed
        if (typed.isBlank() || work.parts[part].done) return
        viewModelScope.launch {
            val verdict = repository.check(work.exercise, part, typed) ?: return@launch
            settle(part, wrong = verdict is MathVerdict.Wrong) {
                it.copy(typed = typed, verdict = verdict, done = verdict is MathVerdict.Right)
            }
        }
    }

    /** The solution is given: the question is over and does not count as known. */
    fun showSolution(part: Int) {
        viewModelScope.launch { settle(part, wrong = true) { it.copy(done = true) } }
    }

    private suspend fun settle(part: Int, wrong: Boolean, update: (PartWork) -> PartWork) {
        val before = working() ?: return
        change { it.withPart(part, update).copy(missed = it.missed || wrong) }
        val after = working() ?: return
        val firstMistake = !before.missed && after.missed
        val success = !before.complete && after.complete && !after.missed
        if (firstMistake || success) {
            if (success) right++
            repository.record(after.exercise, correct = success, diagnostic = session?.mode == SessionMode.DIAGNOSTIC)
        }
    }

    fun next() {
        answered++
        load()
    }

    fun similar() {
        val work = working() ?: return
        viewModelScope.launch {
            val other = repository.similar(work.exercise) ?: return@launch
            answered++
            _state.value = MathState.Working(
                MathWork(other, reason = null, position = work.position + 1, length = maxOf(work.length, work.position + 1)),
            )
        }
    }

    private fun working(): MathWork? = (_state.value as? MathState.Working)?.work

    private fun change(block: (MathWork) -> MathWork) =
        _state.update { if (it is MathState.Working) MathState.Working(block(it.work)) else it }

    private fun MathWork.withPart(index: Int, block: (PartWork) -> PartWork) =
        copy(parts = parts.mapIndexed { i, part -> if (i == index) block(part) else part })
}
