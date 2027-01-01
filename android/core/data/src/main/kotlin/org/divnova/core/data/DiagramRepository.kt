package org.divnova.core.data

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import org.divnova.core.engine.DiagramEngine
import org.divnova.core.engine.ffi.ActivityInfo
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.DiagramTurn
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.TrainingSkill

/** Diagram exercises and what the learner answered. They need no course. */
class DiagramRepository(training: TrainingDao, val engine: DiagramEngine) {
    private val log = TrainingLog(training, Area.UML)

    /** Every skill with its level, again after each answer. */
    fun skills(language: CourseLanguage): Flow<List<TrainingSkill>> = log.observe().map { engine.skills(it, language) }

    /** Next exercise of a session, or null when it is over. */
    suspend fun next(skill: String?, mode: SessionMode, answered: Int, seed: Long, language: CourseLanguage): DiagramTurn? =
        engine.next(skill, mode, log.attempts(), answered, System.currentTimeMillis(), seed, language)

    /** Every answer, oldest first. */
    suspend fun answers(): List<TrainingEntity> = log.answers()

    suspend fun record(activity: ActivityInfo, correct: Boolean, missed: List<String>, diagnostic: Boolean) =
        log.save(activity, correct, missed, diagnostic)
}
