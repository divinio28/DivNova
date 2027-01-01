package org.divnova.core.data

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import org.divnova.core.engine.ffi.ActivityInfo
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.remember

/**
 * Answers to one kind of training, for one course or for none. The engine says what an
 * answer proves; this only keeps it, in the same way for every subject.
 */
internal class TrainingLog(private val dao: TrainingDao, private val area: Area, private val courseId: String = "") {

    /** Every answer, oldest first. */
    suspend fun answers(): List<TrainingEntity> = dao.of(area.name, courseId)

    suspend fun attempts(): List<AttemptRecord> = answers().map { it.toAttempt() }

    fun observe(): Flow<List<AttemptRecord>> = dao.observe(area.name, courseId).map { all -> all.map { it.toAttempt() } }

    /** [missed] names the skills that were wrong; when it is empty, a wrong answer concerns them all. */
    suspend fun save(activity: ActivityInfo, right: Boolean, missed: List<String> = emptyList(), diagnostic: Boolean = false) =
        dao.insert(remember(activity, right, missed, diagnostic, System.currentTimeMillis()).toTraining(area, courseId))
}

internal fun AttemptRecord.toTraining(area: Area, courseId: String) = TrainingEntity(
    area = area.name,
    courseId = courseId,
    exerciseId = exercise,
    skills = notions.joinToString("\n"),
    missed = missed.joinToString("\n"),
    kind = requireNotNull(kind) { "an exercise always has a kind" }.name,
    difficulty = difficulty.toInt(),
    diagnostic = diagnostic,
    answeredAt = at,
)
