package org.divnova.core.engine

import org.divnova.core.engine.ffi.CourseInterface
import org.divnova.core.engine.ffi.Quote
import org.divnova.core.engine.ffi.TermDefinition

/** One screen of a lesson. Every text comes from the course, with its place. */
sealed interface LessonStep {
    /** The most central sentences of the chapter. */
    data class KeyPoints(val quotes: List<Quote>) : LessonStep

    /** A term and the sentence that defines it. */
    data class NewTerm(val definition: TermDefinition) : LessonStep

    /** Part of the chapter, in the order of the course. */
    data class Reading(val quotes: List<Quote>, val part: Int, val parts: Int) : LessonStep
}

/**
 * Turns a chapter into steps: what matters, the vocabulary, then the whole text
 * in short parts. No sentence of the chapter is left out and none is invented.
 */
fun CourseInterface.lesson(chapter: UInt): List<LessonStep> {
    val sentences = chapterSentences(chapter)
    if (sentences.isEmpty()) return emptyList()
    val places = sentences.mapTo(HashSet()) { it.source }
    return buildList {
        if (sentences.size > READING_SIZE) {
            summary(chapter, KEY_POINTS).takeIf { it.isNotEmpty() }?.let { add(LessonStep.KeyPoints(it)) }
        }
        definitions()
            .filter { it.sentence.source in places }
            .distinctBy { it.term.lowercase() }
            .forEach { add(LessonStep.NewTerm(it)) }
        val parts = sentences.chunked(READING_SIZE)
        parts.forEachIndexed { i, quotes -> add(LessonStep.Reading(quotes, i + 1, parts.size)) }
    }
}

private const val READING_SIZE = 4
private val KEY_POINTS = 3u
