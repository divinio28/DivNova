package org.divnova.core.data

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import org.divnova.core.engine.MathEngine
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.MathExercise
import org.divnova.core.engine.ffi.MathTurn
import org.divnova.core.engine.ffi.MathVerdict
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.TrainingSkill

/** Calculation exercises and what the learner answered. It needs no course. */
class MathRepository(training: TrainingDao, private val engine: MathEngine) {
    private val log = TrainingLog(training, Area.MATH)

    /** Every skill with its level, again after each answer. */
    fun skills(language: CourseLanguage): Flow<List<TrainingSkill>> = log.observe().map { engine.skills(it, language) }

    /** Next exercise of a session, or null when it is over. */
    suspend fun next(skill: String?, mode: SessionMode, answered: Int, seed: Long, language: CourseLanguage): MathTurn? =
        engine.next(skill, mode, log.attempts(), answered, System.currentTimeMillis(), seed, language)

    /** Every answer, oldest first. */
    suspend fun answers(): List<TrainingEntity> = log.answers()

    suspend fun similar(exercise: MathExercise): MathExercise? = engine.similar(exercise.id)

    suspend fun check(exercise: MathExercise, part: Int, answer: String): MathVerdict? = engine.check(exercise.id, part, answer)

    suspend fun record(exercise: MathExercise, correct: Boolean, diagnostic: Boolean) =
        log.save(exercise.activity, correct, diagnostic = diagnostic)
}
