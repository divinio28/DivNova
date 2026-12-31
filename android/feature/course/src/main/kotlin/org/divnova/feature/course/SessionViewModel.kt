package org.divnova.feature.course

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import org.divnova.core.data.CourseRepository
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.CourseProgress
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.SessionStep
import org.divnova.core.engine.ffi.SkillItem

/** What a session changed for one notion. */
data class LevelChange(val notion: String, val from: MasteryLevel, val to: MasteryLevel)

sealed interface SessionState {
    data object Preparing : SessionState

    /** [reading]: the explanation comes before the question. */
    data class Working(val step: SessionStep, val paginated: Boolean, val reading: Boolean) : SessionState
    data class Finished(val right: Int, val total: Int, val changes: List<LevelChange>, val weak: List<SkillItem>) : SessionState

    /** The course has nothing to check. */
    data object Empty : SessionState

    /** Everything met is still fresh. */
    data object UpToDate : SessionState
    data object Failed : SessionState
}

/** One exercise at a time: each answer is stored, then the engine chooses what follows. */
class SessionViewModel(
    private val repository: CourseRepository,
    private val courseId: String,
    private val mode: SessionMode,
    private val chapter: Int?,
) : ViewModel() {
    private val _state = MutableStateFlow<SessionState>(SessionState.Preparing)
    val state: StateFlow<SessionState> = _state.asStateFlow()

    private val seed = System.currentTimeMillis()
    private var start: CourseProgress? = null
    private var answered = 0
    private var right = 0
    private var stored: Job? = null
    private var running: Job? = null

    val answers = AnswerBook { exercise, verdict ->
        answered++
        if (verdict.correct) right++
        stored = viewModelScope.launch {
            repository.recordAnswer(courseId, exercise, verdict, diagnostic = mode == SessionMode.DIAGNOSTIC)
        }
    }

    init {
        next()
    }

    fun startQuestion() {
        (_state.value as? SessionState.Working)?.let { _state.value = it.copy(reading = false) }
    }

    fun next() {
        if (running?.isActive == true) return
        running = viewModelScope.launch {
            _state.value = try {
                // The choice depends on the answer that was just given.
                stored?.join()
                following()
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: CoreException) {
                SessionState.Failed
            }
        }
    }

    private suspend fun following(): SessionState {
        val before = start ?: repository.progress(courseId).also { start = it }
        val step = repository.nextStep(courseId, mode, chapter, answered, seed)
        if (step != null) {
            // The same question may come back in another session of this screen.
            answers.retry(step.exercise)
            val paginated = repository.find(courseId)?.paginated ?: false
            return SessionState.Working(step, paginated, reading = step.before != null)
        }
        if (answered == 0) return if (before.notions.isEmpty()) SessionState.Empty else SessionState.UpToDate
        val after = repository.progress(courseId)
        val changes = after.notions.mapNotNull { now ->
            val then = before.notions.firstOrNull { it.concept == now.concept } ?: return@mapNotNull null
            LevelChange(now.notion, then.level, now.level).takeIf { it.from != it.to }
        }
        return SessionState.Finished(right, answered, changes, after.notions.filter { it.weak })
    }
}
