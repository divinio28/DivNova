package org.divnova.core.data

import java.util.TimeZone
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
    fun `only the notions missed in an exercise become weak`() {
        val partial = answer(1, "a", "relief\nplaine", false).copy(missed = "plaine")
        assertEquals(listOf("plaine"), historyOf(listOf(partial)).weakNotions)
        assertEquals(listOf("relief", "plaine"), partial.copy(missed = null).toAttempt().missed)
        assertEquals(emptyList(), partial.copy(missed = "", correct = true).toAttempt().missed)
    }

    @Test
    fun `days are cut at midnight where the learner lives, diagnostics apart`() {
        val hour = 3_600_000L
        val antananarivo = TimeZone.getTimeZone("Indian/Antananarivo")
        // 20:00 and 22:00 UTC are 23:00 one day and 01:00 the next.
        val answers = listOf(
            answer(20 * hour, "a", "x", true), answer(22 * hour, "b", "x", false),
            answer(23 * hour, "c", "x", true), answer(23 * hour, "d", "x", true).copy(diagnostic = true),
        )
        val days = daysOf(answers, antananarivo)
        assertEquals(3, days.size)
        assertEquals(listOf(1 to 2, 1 to 1), days.filter { !it.diagnostic }.map { it.right to it.total })
    }

    @Test
    fun `an answer follows its notions when their labels change`() {
        val known = listOf(
            NotionEntity(1, "course", "relief", "relief", "", current = true),
            NotionEntity(2, "course", "plaine", "plain", "", current = true),
            NotionEntity(3, "course", "delta", "delta", "", current = false),
        )
        val stored = answer(1, "a", "relief\nplaine", false).copy(missed = "plaine").withIdentities(known)
        assertEquals("1\n2" to "2", stored.notionIds to stored.missedIds)
        val now = stored.withLabels(mapOf(1L to "reliefs", 2L to "plaines"))
        assertEquals(listOf("plaines"), historyOf(listOf(now)).weakNotions)
        assertEquals(listOf("reliefs", "plaines"), now.toAttempt().notions)
        // An answer from before identities, or about a notion no longer in the course, keeps its labels.
        val old = answer(2, "b", "delta", false)
        assertEquals(old, old.withIdentities(known).withLabels(mapOf(3L to "x")))
    }

    @Test
    fun `no answer means no history`() = assertEquals(History(), historyOf(emptyList()))
}
