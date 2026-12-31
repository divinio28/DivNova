package org.divnova.core.engine

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.MathTurn
import org.divnova.core.engine.ffi.MathVerdict
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.StepReason

class MathEngineTest {
    private val engine = MathEngine()

    private fun play(language: CourseLanguage, skill: String?, mode: SessionMode, right: (MathTurn) -> Boolean): Pair<List<MathTurn>, List<AttemptRecord>> =
        runBlocking {
            val turns = mutableListOf<MathTurn>()
            val past = mutableListOf<AttemptRecord>()
            while (true) {
                val turn = engine.next(skill, mode, past, turns.size, turns.size * 60_000L, 7, language) ?: break
                turn.exercise.parts.forEachIndexed { i, part ->
                    assertEquals(MathVerdict.Right, engine.check(turn.exercise.id, i, part.solution))
                    assertTrue(part.steps.isNotEmpty() && part.hint.isNotEmpty())
                }
                val ok = right(turn)
                past += AttemptRecord(
                    turn.exercise.id, listOf(turn.exercise.skill), if (ok) emptyList() else listOf(turn.exercise.skill),
                    ExerciseKind.RECALL, turn.exercise.difficulty, mode == SessionMode.DIAGNOSTIC, turns.size * 60_000L,
                )
                turns += turn
            }
            turns to past
        }

    @Test
    fun aSessionFollowsTheAnswersInBothLanguages() {
        for (language in CourseLanguage.entries) {
            val (turns, past) = play(language, null, SessionMode.ADAPTIVE) { true }
            assertEquals(10, turns.size)
            assertEquals(StepReason.NEW, turns.first().reason)
            // A new skill starts with a solved example that is another exercise.
            assertNotNull(turns.first().example)
            assertNotEquals(turns.first().exercise.id, turns.first().example!!.id)
            assertTrue(turns.any { it.exercise.difficulty > 1u })
            // "Similar exercise" never gives back the example that was just solved.
            turns.filter { it.example != null }.forEach { turn ->
                val example = turn.example!!.run { context to parts.map { it.question to it.formula } }
                var next = turn.exercise
                repeat(3) {
                    next = runBlocking { engine.similar(next.id) }!!
                    assertNotEquals(example, next.context to next.parts.map { it.question to it.formula })
                }
            }
            assertEquals(turns.size, turns.map { it.exercise.id }.distinct().size)
            val skills = runBlocking { engine.skills(past, language) }
            assertTrue(skills.any { it.level != MasteryLevel.NOT_STARTED } && skills.any { it.level == MasteryLevel.NOT_STARTED })
        }
    }

    @Test
    fun aSkillIsPractisedAloneAndGetsEasierAfterMistakes() {
        val (turns, _) = play(CourseLanguage.FRENCH, "equation.two_steps", SessionMode.ADAPTIVE) { it.exercise.difficulty < 3u }
        assertTrue(turns.all { it.exercise.skill == "equation.two_steps" })
        assertEquals(listOf(1, 2, 3, 2, 3), turns.take(5).map { it.exercise.difficulty.toInt() })
        val (diagnostic, _) = play(CourseLanguage.FRENCH, null, SessionMode.DIAGNOSTIC) { false }
        assertEquals(12, diagnostic.size)
        assertTrue(diagnostic.all { it.example == null })
    }

    @Test
    fun answersAreCorrectedAndSimilarExercisesDiffer(): Unit = runBlocking {
        val exercise = engine.next("fraction.add", SessionMode.ADAPTIVE, emptyList(), 0, 0, 3, CourseLanguage.FRENCH)!!.exercise
        assertTrue(engine.check(exercise.id, 0, "123456") is MathVerdict.Wrong)
        assertTrue(engine.check(exercise.id, 0, "abc") is MathVerdict.Unreadable)
        val other = engine.similar(exercise.id)!!
        assertEquals(exercise.skill, other.skill)
        assertNotEquals(exercise.parts[0].formula, other.parts[0].formula)
        assertNull(engine.check("nothing", 0, "1"))
        assertNull(engine.similar("nothing"))
    }

    @Test
    fun linesAreCutIntoTextAndFractions() {
        assertEquals(
            listOf(
                MathPiece.Plain("−"), MathPiece.Fraction("3", "4"), MathPiece.Plain("÷"), MathPiece.Plain("(−"),
                MathPiece.Fraction("2", "5"), MathPiece.Plain(")"), MathPiece.Plain("="), MathPiece.Fraction("15", "8"),
            ),
            mathPieces("−3/4 ÷ (−2/5) = 15/8"),
        )
        assertEquals(listOf(MathPiece.Fraction("x", "3"), MathPiece.Plain("+"), MathPiece.Plain("2")), mathPieces("x/3 + 2"))
        // Units are left as they are.
        assertEquals(listOf(MathPiece.Plain("12"), MathPiece.Plain("km/h")), mathPieces("12 km/h"))
    }
}
