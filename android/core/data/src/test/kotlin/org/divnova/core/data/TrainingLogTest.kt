package org.divnova.core.data

import kotlin.test.Test
import kotlin.test.assertEquals
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.ExerciseKind

class TrainingLogTest {
    private val record = AttemptRecord(
        "uml:build:fr:12", listOf("uml.association", "uml.composition"), listOf("uml.composition"),
        ExerciseKind.RECALL, 4u, true, 1_234_567L,
    )

    @Test
    fun whatIsStoredGivesBackTheSameAttempt() {
        for (area in Area.entries) {
            val stored = record.toTraining(area, "course")
            assertEquals(area.name to "course", stored.area to stored.courseId)
            assertEquals(record, stored.toAttempt())
        }
    }

    @Test
    fun aRightAnswerHasNothingToSeeAgain() {
        val stored = record.copy(missed = emptyList()).toTraining(Area.UML, "")
        assertEquals("", stored.missed)
        assertEquals(emptyList<String>(), stored.toAttempt().missed)
    }
}
