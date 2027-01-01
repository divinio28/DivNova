package org.divnova.core.engine

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.MathExercise
import org.divnova.core.engine.ffi.MathTurn
import org.divnova.core.engine.ffi.MathVerdict
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.TrainingArea
import org.divnova.core.engine.ffi.TrainingSkill
import org.divnova.core.engine.ffi.mathCheck
import org.divnova.core.engine.ffi.mathNext
import org.divnova.core.engine.ffi.mathSimilar
import org.divnova.core.engine.ffi.trainingSkills

/** Exact calculation, done in Rust. Every call leaves the calling thread. */
class MathEngine(private val dispatcher: CoroutineDispatcher = Dispatchers.Default) {
    suspend fun skills(attempts: List<AttemptRecord>, language: CourseLanguage): List<TrainingSkill> =
        withContext(dispatcher) { trainingSkills(TrainingArea.CALCULATION, attempts, language) }

    @Suppress("LongParameterList") // the state of a session, passed as it is
    suspend fun next(
        skill: String?,
        mode: SessionMode,
        attempts: List<AttemptRecord>,
        answered: Int,
        now: Long,
        seed: Long,
        language: CourseLanguage,
    ): MathTurn? = withContext(dispatcher) {
        mathNext(skill, mode, attempts, answered.toUInt(), now, seed.toULong(), language)
    }

    suspend fun similar(exercise: String): MathExercise? = withContext(dispatcher) { mathSimilar(exercise) }

    suspend fun check(exercise: String, part: Int, answer: String): MathVerdict? =
        withContext(dispatcher) { mathCheck(exercise, part.toUInt(), answer) }
}

/** Part of a line of calculation: plain text, or a fraction drawn one number above the other. */
sealed interface MathPiece {
    data class Plain(val text: String) : MathPiece
    data class Fraction(val top: String, val bottom: String) : MathPiece
}

private val FRACTION = Regex("(\\d[\\d\u00a0]*|x)/(\\d+)")

/** Cuts a line at its spaces and its fractions, so that a long one can go to the next line. */
fun mathPieces(line: String): List<MathPiece> {
    val pieces = mutableListOf<MathPiece>()
    fun plain(text: String) = text.split(' ').filter { it.isNotEmpty() }.forEach { pieces += MathPiece.Plain(it) }
    var at = 0
    for (match in FRACTION.findAll(line)) {
        plain(line.substring(at, match.range.first))
        pieces += MathPiece.Fraction(match.groupValues[1], match.groupValues[2])
        at = match.range.last + 1
    }
    plain(line.substring(at))
    return pieces
}
