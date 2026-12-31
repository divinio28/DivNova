package org.divnova.feature.diagram

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlin.random.Random
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import org.divnova.core.engine.DiagramEngine
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.DiagramExercise
import org.divnova.core.engine.ffi.DiagramHole
import org.divnova.core.engine.ffi.DiagramLink
import org.divnova.core.engine.ffi.DiagramPreview
import org.divnova.core.engine.ffi.DiagramScene
import org.divnova.core.engine.ffi.DiagramTarget
import org.divnova.core.engine.ffi.DiagramTask
import org.divnova.core.engine.ffi.DiagramVerdict
import org.divnova.core.engine.ffi.diagramLinkNames
import org.divnova.core.engine.ffi.diagramNumbers

/** An exercise being done. Everything the learner chose is here, so a rotation loses nothing. */
data class DiagramWork(
    val task: DiagramTask,
    val topic: String,
    val statement: List<String>,
    val holes: List<DiagramHole>,
    val classNames: List<String>,
    val linkNames: List<String>,
    val kindNames: List<String>,
    val numbers: List<String>,
    /** Drawing of the question, or of the links added so far. */
    val scene: DiagramScene,
    val solution: DiagramScene,
    val target: DiagramTarget? = null,
    val choices: Map<Int, Int> = emptyMap(),
    val links: List<DiagramLink> = emptyList(),
    /** Why the last link was refused. */
    val refusal: String? = null,
    val verdict: DiagramVerdict? = null,
    val showSolution: Boolean = false,
) {
    val complete: Boolean
        get() = when (task) {
            DiagramTask.FIND_MISTAKE -> target != null
            DiagramTask.COMPLETE -> choices.size == holes.size
            DiagramTask.BUILD -> links.isNotEmpty()
        }

    val shown: DiagramScene
        get() = if (showSolution) solution else verdict?.scene ?: scene
}

sealed interface DiagramState {
    data object Choosing : DiagramState
    data object Loading : DiagramState
    data object Failed : DiagramState
    data class Working(val work: DiagramWork) : DiagramState
}

class DiagramViewModel(private val engine: DiagramEngine) : ViewModel() {
    private val _state = MutableStateFlow<DiagramState>(DiagramState.Choosing)
    val state: StateFlow<DiagramState> = _state.asStateFlow()

    private val _language = MutableStateFlow<CourseLanguage?>(null)

    /** Language of the exercises; null follows the interface. */
    val language: StateFlow<CourseLanguage?> = _language.asStateFlow()

    private var exercise: DiagramExercise? = null
    private var seed = Random.nextInt(0, 10_000).toULong()

    fun chooseLanguage(language: CourseLanguage) {
        _language.value = language
    }

    fun start(task: DiagramTask, language: CourseLanguage) {
        _state.value = DiagramState.Loading
        attempt {
            seed++
            val next = engine.open(task, language, seed)
            exercise?.close()
            exercise = next
            val work = engine.run(next) {
                DiagramWork(
                    task = task,
                    topic = topic(),
                    statement = statement(),
                    holes = holes(),
                    classNames = classNames(),
                    linkNames = linkNames(),
                    kindNames = diagramLinkNames(language),
                    numbers = diagramNumbers(),
                    scene = scene(),
                    solution = solution(),
                )
            }
            _state.value = DiagramState.Working(work)
        }
    }

    fun leave() {
        _state.value = DiagramState.Choosing
    }

    fun pick(target: DiagramTarget) = change { if (it.verdict == null) it.copy(target = target) else it }

    fun choose(hole: Int, option: Int) =
        change { if (it.verdict == null) it.copy(choices = it.choices + (hole to option)) else it }

    fun toggleSolution() = change { it.copy(showSolution = !it.showSolution) }

    fun add(link: DiagramLink) {
        current()?.let { redraw(it, it.links + link) }
    }

    fun remove(position: Int) {
        current()?.let { work -> redraw(work, work.links.filterIndexed { i, _ -> i != position }) }
    }

    /** Keeps the links only when they can be drawn; otherwise says why. */
    private fun redraw(work: DiagramWork, links: List<DiagramLink>) {
        val current = exercise ?: return
        if (work.verdict != null) return
        attempt {
            val preview = engine.run(current) { preview(links) }
            change {
                when (preview) {
                    is DiagramPreview.Drawn -> it.copy(links = links, scene = preview.scene, refusal = null)
                    is DiagramPreview.Refused -> it.copy(refusal = preview.reason)
                }
            }
        }
    }

    fun check() {
        val work = current() ?: return
        val open = exercise ?: return
        if (!work.complete || work.verdict != null) return
        attempt {
            val verdict = engine.run(open) {
                when (work.task) {
                    DiagramTask.FIND_MISTAKE -> checkTarget(requireNotNull(work.target))
                    DiagramTask.COMPLETE -> checkChoices(work.holes.indices.map { work.choices.getValue(it).toUInt() })
                    DiagramTask.BUILD -> checkLinks(work.links)
                }
            }
            change { it.copy(verdict = verdict, refusal = null) }
        }
    }

    private fun current(): DiagramWork? = (_state.value as? DiagramState.Working)?.work

    private fun change(block: (DiagramWork) -> DiagramWork) {
        _state.update { if (it is DiagramState.Working) DiagramState.Working(block(it.work)) else it }
    }

    private fun attempt(block: suspend () -> Unit) {
        viewModelScope.launch {
            try {
                block()
            } catch (_: CoreException) {
                _state.value = DiagramState.Failed
            }
        }
    }

    override fun onCleared() {
        exercise?.close()
    }
}
