package org.divnova.core.data

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import org.divnova.core.engine.MathEngine
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.MathExercise
import org.divnova.core.engine.ffi.MathSkill
import org.divnova.core.engine.ffi.MathTurn
import org.divnova.core.engine.ffi.MathVerdict
import org.divnova.core.engine.ffi.SessionMode

/** Calculation exercises and what the learner answered. It needs no course. */
class MathRepository(private val training: TrainingDao, private val engine: MathEngine) {

    /** Every skill with its level, again after each answer. */
    fun skills(language: CourseLanguage): Flow<List<MathSkill>> =
        training.observe(Area.MATH.name, "").map { answers -> engine.skills(answers.map { it.toAttempt() }, language) }

    /** Next exercise of a session, or null when it is over. */
    suspend fun next(skill: String?, mode: SessionMode, answered: Int, seed: Long, language: CourseLanguage): MathTurn? {
        val attempts = answers().map { it.toAttempt() }
        return engine.next(skill, mode, attempts, answered, System.currentTimeMillis(), seed, language)
    }

    /** Every answer, oldest first. */
    suspend fun answers(): List<TrainingEntity> = training.of(Area.MATH.name, "")

    suspend fun similar(exercise: MathExercise): MathExercise? = engine.similar(exercise.id)

    suspend fun check(exercise: MathExercise, part: Int, answer: String): MathVerdict? = engine.check(exercise.id, part, answer)

    suspend fun record(exercise: MathExercise, correct: Boolean, diagnostic: Boolean) = training.insert(
        TrainingEntity(
            area = Area.MATH.name,
            courseId = "",
            exerciseId = exercise.id,
            skills = exercise.skill,
            missed = if (correct) "" else exercise.skill,
            // The answer is written, so luck plays no part.
            kind = ExerciseKind.RECALL.name,
            difficulty = exercise.difficulty.toInt(),
            diagnostic = diagnostic,
            answeredAt = System.currentTimeMillis(),
        ),
    )
}
