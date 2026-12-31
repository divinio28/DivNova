package org.divnova.feature.library

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import org.divnova.core.data.CourseEntity
import org.divnova.core.data.CourseRepository
import org.divnova.core.data.SkillEntity
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.overallLevel

/** One course, and how many of its notions are at each level. Empty before the first session. */
data class CourseStanding(val course: CourseEntity, val counts: List<Int>, val due: Int)

/** One subject. Its level says nothing about the others. */
data class SubjectStanding(val subject: String?, val level: MasteryLevel, val counts: List<Int>, val due: Int, val courses: List<CourseStanding>)

internal fun standings(courses: List<CourseEntity>, skills: List<SkillEntity>, now: Long): List<SubjectStanding> {
    val byCourse = skills.groupBy { it.courseId }
    val standings = courses.map { course ->
        val own = byCourse[course.id].orEmpty()
        val counts = MasteryLevel.entries.map { level -> own.count { it.level == level.ordinal } }
        CourseStanding(course, if (own.isEmpty()) emptyList() else counts, own.count { it.nextReview != null && it.nextReview!! <= now })
    }
    return standings.groupBy { it.course.subject }.map { (subject, group) ->
        val counts = MasteryLevel.entries.indices.map { level -> group.sumOf { it.counts.getOrElse(level) { 0 } } }
        SubjectStanding(subject, overallLevel(counts.map { it.toUInt() }), counts, group.sumOf { it.due }, group)
        // Subjects to review first, then the unidentified courses at the end.
    }.sortedWith(compareBy({ it.subject == null }, { -it.due }))
}

class ProgressViewModel(repository: CourseRepository) : ViewModel() {
    /** Null until the database has answered. */
    val subjects: StateFlow<List<SubjectStanding>?> =
        combine(repository.courses, repository.skills) { courses, skills ->
            standings(courses, skills, System.currentTimeMillis())
        }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), null)
}
