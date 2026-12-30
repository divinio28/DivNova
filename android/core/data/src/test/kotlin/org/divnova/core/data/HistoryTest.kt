package org.divnova.core.data

import kotlin.test.Test
import kotlin.test.assertEquals

class HistoryTest {
    private fun answer(id: Long, exercise: String, notions: String, correct: Boolean) =
        AnswerEntity(id, "course", exercise, notions, correct, id)

    @Test
    fun `a notion stays weak until it is answered well`() {
        val first = listOf(answer(1, "a", "relief\nplaine", false), answer(2, "b", "delta", true))
        assertEquals(History(listOf("relief", "plaine"), listOf("a", "b")), historyOf(first))
        val second = first + answer(3, "c", "relief", true)
        assertEquals(listOf("plaine"), historyOf(second).weakNotions)
    }

    @Test
    fun `no answer means no history`() = assertEquals(History(), historyOf(emptyList()))
}
