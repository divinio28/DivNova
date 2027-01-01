package org.divnova.core.engine

import kotlin.math.hypot
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.DiagramExercise
import org.divnova.core.engine.ffi.DiagramLinkKind
import org.divnova.core.engine.ffi.DiagramPoint
import org.divnova.core.engine.ffi.DiagramScene
import org.divnova.core.engine.ffi.DiagramTarget
import org.divnova.core.engine.ffi.DiagramTask
import org.divnova.core.engine.ffi.DiagramTurn
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.SkillLesson
import org.divnova.core.engine.ffi.TrainingArea
import org.divnova.core.engine.ffi.TrainingSkill
import org.divnova.core.engine.ffi.diagramExercise
import org.divnova.core.engine.ffi.diagramLesson
import org.divnova.core.engine.ffi.diagramNext
import org.divnova.core.engine.ffi.trainingSkills

/** Exercises about diagrams. Every call leaves the calling thread. */
class DiagramEngine(private val dispatcher: CoroutineDispatcher = Dispatchers.Default) {
    suspend fun open(task: DiagramTask, language: CourseLanguage, seed: ULong): DiagramExercise =
        withContext(dispatcher) { diagramExercise(task, language, seed) }

    suspend fun <T> run(exercise: DiagramExercise, block: DiagramExercise.() -> T): T =
        withContext(dispatcher) { exercise.block() }

    suspend fun skills(attempts: List<AttemptRecord>, language: CourseLanguage): List<TrainingSkill> =
        withContext(dispatcher) { trainingSkills(TrainingArea.DIAGRAMS, attempts, language) }

    /** Next exercise of a session, or null when it is over. Close its exercise. */
    @Suppress("LongParameterList") // the state of a session, passed as it is
    suspend fun next(
        skill: String?,
        mode: SessionMode,
        attempts: List<AttemptRecord>,
        answered: Int,
        now: Long,
        seed: Long,
        language: CourseLanguage,
    ): DiagramTurn? = withContext(dispatcher) {
        diagramNext(skill, mode, attempts, answered.toUInt(), now, seed.toULong(), language)
    }

    /** Explanations of some skills, in their order. */
    suspend fun lessons(skills: List<String>, language: CourseLanguage): List<SkillLesson> =
        withContext(dispatcher) { skills.mapNotNull { diagramLesson(it, language) } }
}

/** Whether instances are linked, so that a number has a meaning at both ends. */
val DiagramLinkKind.linksInstances: Boolean
    get() = this == DiagramLinkKind.ASSOCIATION || this == DiagramLinkKind.AGGREGATION || this == DiagramLinkKind.COMPOSITION

/** What lies at a position of the drawing: a class first, then the closest link within [tolerance]. */
fun DiagramScene.targetAt(x: Float, y: Float, tolerance: Float): DiagramTarget? {
    boxes.firstOrNull { x in it.left..it.left + it.width && y in it.top..it.top + it.height }
        ?.let { return DiagramTarget.Class(it.index) }
    return lines
        .map { line -> line.index to line.points.zipWithNext { a, b -> distance(x, y, a, b) }.min() }
        .filter { it.second <= tolerance }
        .minByOrNull { it.second }
        ?.let { DiagramTarget.Link(it.first) }
}

private fun distance(x: Float, y: Float, a: DiagramPoint, b: DiagramPoint): Float {
    val (dx, dy) = b.x - a.x to b.y - a.y
    val length = dx * dx + dy * dy
    val t = if (length == 0f) 0f else (((x - a.x) * dx + (y - a.y) * dy) / length).coerceIn(0f, 1f)
    return hypot(x - (a.x + t * dx), y - (a.y + t * dy))
}
