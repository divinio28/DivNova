package org.divnova.core.engine

import org.divnova.core.engine.ffi.Course
import org.divnova.core.engine.ffi.NotionMark

/**
 * Notion of a course. [id] never changes, whatever its label becomes: answers refer to it.
 * It is 0 until the notion is stored.
 */
data class Notion(
    val id: Long,
    val label: String,
    /** Stems of its words, to recognise it in another form. */
    val stems: String,
    /** Marks of the sentences that define it, to recognise it under another name. */
    val definitions: List<String>,
    /** Whether the last analysis of the course found it. One that is not found is kept, with its answers. */
    val current: Boolean,
)

/**
 * Notions after an analysis of the course: those of the course first, in its order, then the
 * ones known before and not found this time. No known notion is ever left out.
 */
fun Course.notionsAfter(known: List<Notion>): List<Notion> {
    val found = recogniseNotions(known.map { NotionMark(it.label, it.stems, it.definitions) })
    val now = found.map { f ->
        Notion(f.known?.let { known[it.toInt()].id } ?: 0, f.mark.label, f.mark.stems, f.mark.definitions, current = true)
    }
    val seen = found.mapNotNullTo(HashSet()) { it.known?.toInt() }
    return now + known.filterIndexed { i, _ -> i !in seen }.map { it.copy(current = false) }
}

/** Position, in [notions] made by [notionsAfter], of a notion stored by its label only. Null when nothing fits. */
fun Course.placeOf(label: String, notions: List<Notion>): Int? =
    notions.indexOfFirst { it.label == label }.takeIf { it >= 0 } ?: conceptNamed(label)?.toInt()

/** Labels of today for some notions. One whose identity is unknown keeps the label stored with the answer. */
fun labelsNow(stored: List<String>, ids: List<Long>?, labels: Map<Long, String>): List<String> =
    if (ids == null || ids.size != stored.size) stored else ids.mapIndexed { i, id -> labels[id] ?: stored[i] }
