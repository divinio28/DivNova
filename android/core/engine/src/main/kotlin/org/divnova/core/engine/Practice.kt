package org.divnova.core.engine

import org.divnova.core.engine.ffi.Clue
import org.divnova.core.engine.ffi.ExerciseContent
import org.divnova.core.engine.ffi.ExerciseItem
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.RecallResult
import org.divnova.core.engine.ffi.checkRecall

/** What the learner answered. Maps go from a gap or a term to the chosen word or definition. */
sealed interface Response {
    data class Option(val index: Int) : Response
    data class Truth(val value: Boolean) : Response
    data class Pairs(val chosen: Map<Int, Int>) : Response
    data class Written(val text: String) : Response
}

/**
 * Result of an exercise. [right] counts the gaps or the pairs that are correct, [missed]
 * names the notions that were not, and [misspelt] tells a written term with one wrong letter.
 */
data class Verdict(
    val right: Int,
    val total: Int,
    val missed: List<String> = emptyList(),
    val misspelt: Boolean = false,
) {
    val correct: Boolean get() = right == total
}

/** Number of answers the exercise expects. */
val ExerciseItem.expected: Int
    get() = when (val c = content) {
        is ExerciseContent.Choice, is ExerciseContent.TrueFalse, is ExerciseContent.Recall -> 1
        is ExerciseContent.FillBlanks -> c.answers.size
        is ExerciseContent.Matching -> c.answers.size
    }

/** Whether every part has an answer. */
fun ExerciseItem.isComplete(response: Response?): Boolean = when (response) {
    null -> false
    is Response.Pairs -> response.chosen.size == expected
    is Response.Written -> response.text.isNotBlank()
    else -> true
}

/** Compares a response with the answer found in the course. */
fun ExerciseItem.grade(response: Response): Verdict {
    fun single(right: Boolean) = if (right) Verdict(1, 1) else Verdict(0, 1, notions)

    // Each gap and each term is about one notion, in the same order: only those missed are weak.
    fun pairs(answers: List<UInt>): Verdict {
        val chosen = (response as? Response.Pairs)?.chosen.orEmpty()
        val wrong = answers.indices.filter { chosen[it] != answers[it].toInt() }
        return Verdict(answers.size - wrong.size, answers.size, wrong.mapNotNull(notions::getOrNull))
    }
    return when (val c = content) {
        is ExerciseContent.Choice -> single(response == Response.Option(c.correct.toInt()))
        is ExerciseContent.TrueFalse -> single(response == Response.Truth(c.truth))
        is ExerciseContent.FillBlanks -> pairs(c.answers)
        is ExerciseContent.Matching -> pairs(c.answers)
        is ExerciseContent.Recall -> {
            val result = checkRecall(c.answer.label, (response as? Response.Written)?.text.orEmpty())
            single(result != RecallResult.DIFFERENT).copy(misspelt = result == RecallResult.MISSPELT)
        }
    }
}

val ExerciseItem.kind: ExerciseKind
    get() = when (content) {
        is ExerciseContent.Choice -> ExerciseKind.CHOICE
        is ExerciseContent.TrueFalse -> ExerciseKind.TRUE_FALSE
        is ExerciseContent.FillBlanks -> ExerciseKind.FILL_BLANKS
        is ExerciseContent.Matching -> ExerciseKind.MATCHING
        is ExerciseContent.Recall -> ExerciseKind.RECALL
    }

/** Sentences of the course that prove the answer. */
val ExerciseItem.proof: List<Clue>
    get() = when (val c = content) {
        is ExerciseContent.Choice -> listOf(c.clue)
        is ExerciseContent.TrueFalse -> listOf(c.clue)
        is ExerciseContent.Recall -> listOf(c.clue)
        is ExerciseContent.FillBlanks -> c.clues
        is ExerciseContent.Matching -> c.clues
    }
