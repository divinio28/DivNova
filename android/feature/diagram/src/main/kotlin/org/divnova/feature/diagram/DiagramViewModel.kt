package org.divnova.feature.diagram

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlin.random.Random
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import org.divnova.core.data.DiagramRepository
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
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.SkillLesson
import org.divnova.core.engine.ffi.StepReason
import org.divnova.core.engine.ffi.TrainingSkill
import org.divnova.core.engine.ffi.diagramLinkNames
import org.divnova.core.engine.ffi.diagramNumbers

/** Place of an exercise in a session, and why it was chosen. */
data class DiagramPlace(val reason: StepReason, val position: Int, val length: Int)

/** An exercise being done. Everything the learner chose is here, so a rotation loses nothing. */
data class DiagramWork(
    /** Stable name of the exercise. */
    val id: String,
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
    /** Null when the learner chose the kind of exercise. */
    val place: DiagramPlace? = null,
    /** To read before the question. */
    val lesson: SkillLesson? = null,
    val reading: Boolean = lesson != null,
    /** What to remember after a mistake. */
    val advice: List<SkillLesson> = emptyList(),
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
    data class Finished(val right: Int, val total: Int) : DiagramState
}

class DiagramViewModel(private val repository: DiagramRepository) : ViewModel() {
    private val engine = repository.engine
    private val _state = MutableStateFlow<DiagramState>(DiagramState.Choosing)
    val state: StateFlow<DiagramState> = _state.asStateFlow()

    private val _language = MutableStateFlow<CourseLanguage?>(null)

    /** Language of the exercises; null follows the interface. */
    val language: StateFlow<CourseLanguage?> = _language.asStateFlow()

    private var exercise: DiagramExercise? = null
    private var seed = Random.nextInt(0, 10_000).toULong()

    /** What the session is about. Null for exercises chosen one by one. */
    private data class Session(val skill: String?, val mode: SessionMode, val language: CourseLanguage, val seed: Long)

    private var session: Session? = null
    private var spoken = CourseLanguage.FRENCH
    private var answered = 0
    private var right = 0

    fun skills(language: CourseLanguage): Flow<List<TrainingSkill>> = repository.skills(language)

    fun chooseLanguage(language: CourseLanguage) {
        _language.value = language
    }

    /** One exercise of a kind chosen by the learner. It counts like the others. */
    fun start(task: DiagramTask, language: CourseLanguage) {
        session = null
        spoken = language
        _state.value = DiagramState.Loading
        attempt {
            seed++
            show(engine.open(task, language, seed), task)
        }
    }

    /** A session chosen for the learner, on one skill or on all of them. */
    fun startSession(skill: String?, mode: SessionMode, language: CourseLanguage) {
        session = Session(skill, mode, language, Random.nextLong(1, Int.MAX_VALUE.toLong()))
        spoken = language
        answered = 0
        right = 0
        loadTurn()
    }

    fun next() {
        val work = current() ?: return
        if (session == null) start(work.task, spoken) else loadTurn()
    }

    private fun loadTurn() {
        val current = session ?: return
        _state.value = DiagramState.Loading
        attempt {
            val turn = repository.next(current.skill, current.mode, answered, current.seed, current.language)
            when {
                turn != null -> show(
                    turn.exercise, turn.task, DiagramPlace(turn.reason, turn.position.toInt(), turn.length.toInt()), turn.lesson,
                )
                answered == 0 -> _state.value = DiagramState.Failed
                else -> _state.value = DiagramState.Finished(right, answered)
            }
        }
    }

    private suspend fun show(next: DiagramExercise, task: DiagramTask, place: DiagramPlace? = null, lesson: SkillLesson? = null) {
        exercise?.close()
        exercise = next
        val work = engine.run(next) {
            DiagramWork(
                id = activity().exercise,
                task = task,
                topic = topic(),
                statement = statement(),
                holes = holes(),
                classNames = classNames(),
                linkNames = linkNames(),
                kindNames = diagramLinkNames(spoken),
                numbers = diagramNumbers(),
                scene = scene(),
                solution = solution(),
                place = place,
                lesson = lesson,
            )
        }
        _state.value = DiagramState.Working(work)
    }

    fun startExercise() = change { it.copy(reading = false) }

    fun leave() {
        session = null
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
        if (!work.complete || work.verdict != null || checking) return
        checking = true
        attempt {
            val verdict = engine.run(open) {
                when (work.task) {
                    DiagramTask.FIND_MISTAKE -> checkTarget(requireNotNull(work.target))
                    DiagramTask.COMPLETE -> checkChoices(work.holes.indices.map { work.choices.getValue(it).toUInt() })
                    DiagramTask.BUILD -> checkLinks(work.links)
                }
            }
            val activity = engine.run(open) { activity() }
            repository.record(activity, verdict.correct, verdict.missed, session?.mode == SessionMode.DIAGNOSTIC)
            answered++
            if (verdict.correct) right++
            val advice = engine.lessons(verdict.missed, spoken)
            change { it.copy(verdict = verdict, refusal = null, advice = advice) }
        }
    }

    private fun current(): DiagramWork? = (_state.value as? DiagramState.Working)?.work

    private fun change(block: (DiagramWork) -> DiagramWork) {
        _state.update { if (it is DiagramState.Working) DiagramState.Working(block(it.work)) else it }
    }

    /** An answer is being corrected and stored: a second touch must not count twice. */
    private var checking = false

    private fun attempt(block: suspend () -> Unit) {
        viewModelScope.launch {
            try {
                block()
            } catch (_: CoreException) {
                _state.value = DiagramState.Failed
            } finally {
                checking = false
            }
        }
    }

    override fun onCleared() {
        exercise?.close()
    }
}
