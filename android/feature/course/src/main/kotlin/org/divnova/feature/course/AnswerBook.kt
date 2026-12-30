package org.divnova.feature.course

import androidx.compose.runtime.mutableStateMapOf
import org.divnova.core.engine.Response
import org.divnova.core.engine.Verdict
import org.divnova.core.engine.ffi.ExerciseItem
import org.divnova.core.engine.grade
import org.divnova.core.engine.isComplete

/** Responses being typed and results already given, by exercise. */
class AnswerBook(private val onGraded: (ExerciseItem, Verdict) -> Unit) {
    private val responses = mutableStateMapOf<String, Response>()
    private val verdicts = mutableStateMapOf<String, Verdict>()

    fun response(exercise: ExerciseItem): Response? = responses[exercise.id]

    fun verdict(exercise: ExerciseItem): Verdict? = verdicts[exercise.id]

    /** Changes a response, as long as it has not been checked. */
    fun answer(exercise: ExerciseItem, response: Response) {
        if (exercise.id !in verdicts) responses[exercise.id] = response
    }

    fun check(exercise: ExerciseItem) {
        val response = responses[exercise.id] ?: return
        if (exercise.id in verdicts || !exercise.isComplete(response)) return
        val verdict = exercise.grade(response)
        verdicts[exercise.id] = verdict
        onGraded(exercise, verdict)
    }

    fun retry(exercise: ExerciseItem) {
        responses.remove(exercise.id)
        verdicts.remove(exercise.id)
    }
}
