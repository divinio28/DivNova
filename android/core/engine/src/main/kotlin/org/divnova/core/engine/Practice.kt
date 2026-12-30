package org.divnova.core.engine

import org.divnova.core.engine.ffi.Clue
import org.divnova.core.engine.ffi.ExerciseContent
import org.divnova.core.engine.ffi.ExerciseItem

/** What the learner answered. Maps go from a gap or a term to the chosen word or definition. */
sealed interface Response {
    data class Option(val index: Int) : Response
    data class Truth(val value: Boolean) : Response
    data class Pairs(val chosen: Map<Int, Int>) : Response
}

/** Result of an exercise. [right] counts the gaps or the pairs that are correct. */
data class Verdict(val right: Int, val total: Int) {
    val correct: Boolean get() = right == total
}

/** Number of answers the exercise expects. */
val ExerciseItem.expected: Int
    get() = when (val c = content) {
        is ExerciseContent.Choice, is ExerciseContent.TrueFalse -> 1
        is ExerciseContent.FillBlanks -> c.answers.size
        is ExerciseContent.Matching -> c.answers.size
    }

/** Whether every part has an answer. */
fun ExerciseItem.isComplete(response: Response?): Boolean = when (response) {
    null -> false
    is Response.Pairs -> response.chosen.size == expected
    else -> true
}

/** Compares a response with the answer found in the course. */
fun ExerciseItem.grade(response: Response): Verdict {
    fun pairs(answers: List<UInt>): Int =
        (response as? Response.Pairs)?.let { r -> answers.withIndex().count { (i, a) -> r.chosen[i] == a.toInt() } } ?: 0
    val right = when (val c = content) {
        is ExerciseContent.Choice -> if (response == Response.Option(c.correct.toInt())) 1 else 0
        is ExerciseContent.TrueFalse -> if (response == Response.Truth(c.truth)) 1 else 0
        is ExerciseContent.FillBlanks -> pairs(c.answers)
        is ExerciseContent.Matching -> pairs(c.answers)
    }
    return Verdict(right, expected)
}

/** Sentences of the course that prove the answer. */
val ExerciseItem.proof: List<Clue>
    get() = when (val c = content) {
        is ExerciseContent.Choice -> listOf(c.clue)
        is ExerciseContent.TrueFalse -> listOf(c.clue)
        is ExerciseContent.FillBlanks -> c.clues
        is ExerciseContent.Matching -> c.clues
    }
