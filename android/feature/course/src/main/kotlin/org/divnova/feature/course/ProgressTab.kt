package org.divnova.feature.course

import android.text.format.DateUtils
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.data.StudyDay
import org.divnova.core.design.ExperimentalNote
import org.divnova.core.design.LevelCounts
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.design.levelNames
import org.divnova.core.engine.ffi.Chapter
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.SkillItem

private const val DAYS_SHOWN = 10

/** Where the learner stands in this course, chapter by chapter and notion by notion. */
@Composable
internal fun ProgressTab(
    viewModel: CourseViewModel,
    chapters: List<Chapter>,
    onStart: (SessionMode, Int?) -> Unit,
    onOpenConcept: (Int) -> Unit,
) {
    // A session may have changed everything since the last time.
    LifecycleResumeEffect(viewModel) {
        viewModel.loadProgress()
        onPauseOrDispose {}
    }
    val state by viewModel.progress.collectAsStateWithLifecycle()
    LoadContent(state, PaddingValues(0.dp), viewModel::loadProgress) { ready ->
        val progress = ready.progress
        val started = progress.counts.drop(1).any { it > 0u }
        LazyColumn(
            modifier = Modifier.testTag("progress"),
            contentPadding = PaddingValues(Spacing.medium),
            verticalArrangement = Arrangement.spacedBy(Spacing.medium),
        ) {
            if (progress.notions.isEmpty()) {
                item {
                    Text(stringResource(R.string.practice_none_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.practice_none_text))
                }
                return@LazyColumn
            }
            item {
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
                    ExperimentalNote()
                    if (started) {
                        Text(stringResource(levelNames[progress.level.ordinal]), style = MaterialTheme.typography.headlineSmall)
                        Text(
                            stringResource(R.string.progress_level_note),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        LevelCounts(progress.counts.map { it.toInt() })
                        val due = progress.due.toInt()
                        Text(
                            if (due == 0) stringResource(R.string.progress_nothing_due)
                            else pluralStringResource(R.plurals.progress_due, due, due),
                            style = MaterialTheme.typography.titleMedium,
                        )
                    } else {
                        Text(stringResource(R.string.progress_start_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.progress_start_text))
                    }
                    val diagnostic = @Composable { Text(stringResource(R.string.session_diagnostic)) }
                    val session = @Composable { Text(stringResource(R.string.session_adaptive)) }
                    val wide = Modifier.fillMaxWidth()
                    // The first thing to do stands out: find out what is known, then learn.
                    if (started) {
                        Button({ onStart(SessionMode.ADAPTIVE, null) }, wide.testTag("start-session")) { session() }
                        OutlinedButton({ onStart(SessionMode.DIAGNOSTIC, null) }, wide.testTag("start-diagnostic")) { diagnostic() }
                    } else {
                        Button({ onStart(SessionMode.DIAGNOSTIC, null) }, wide.testTag("start-diagnostic")) { diagnostic() }
                        OutlinedButton({ onStart(SessionMode.ADAPTIVE, null) }, wide.testTag("start-session")) { session() }
                    }
                }
            }
            val weak = progress.notions.filter { it.weak }
            if (weak.isNotEmpty()) {
                item { SectionTitle(stringResource(R.string.progress_weak)) }
                items(weak, key = { "weak-${it.concept}" }) { Skill(it, onOpenConcept) }
            }
            if (progress.chapters.size > 1) {
                item {
                    SectionTitle(stringResource(R.string.progress_chapters))
                    Text(
                        stringResource(R.string.progress_chapters_note),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                items(progress.chapters, key = { "chapter-${it.chapter}" }) { chapter ->
                    val counts = chapter.counts.map { it.toInt() }
                    val met = counts.drop(1).sum()
                    ListItem(
                        headlineContent = {
                            Text(chapters.getOrNull(chapter.chapter.toInt())?.title ?: stringResource(R.string.chapter_untitled))
                        },
                        supportingContent = {
                            Text(
                                "${stringResource(levelNames[chapter.level.ordinal])} · " +
                                    stringResource(R.string.progress_met, met, counts.sum()),
                            )
                        },
                        modifier = Modifier.clickable { onStart(SessionMode.ADAPTIVE, chapter.chapter.toInt()) },
                    )
                    HorizontalDivider()
                }
            }
            val met = progress.notions.filter { !it.weak && it.level != MasteryLevel.NOT_STARTED }
            if (met.isNotEmpty()) {
                item { SectionTitle(stringResource(R.string.progress_known)) }
                items(met.sortedBy { it.nextReview }, key = { "met-${it.concept}" }) { Skill(it, onOpenConcept) }
            }
            if (ready.days.isNotEmpty()) {
                item { SectionTitle(stringResource(R.string.progress_history)) }
                items(ready.days.take(DAYS_SHOWN)) { Text(describe(it), style = MaterialTheme.typography.bodyLarge) }
            }
        }
    }
}

@Composable
private fun Skill(skill: SkillItem, onOpen: (Int) -> Unit) {
    val review = skill.nextReview ?: return
    val now = System.currentTimeMillis()
    val whenDue = when {
        review <= now -> stringResource(R.string.progress_review_now)
        else -> stringResource(R.string.progress_review_on, day(review))
    }
    ListItem(
        headlineContent = { Text(skill.notion) },
        supportingContent = {
            Column {
                Text("${stringResource(levelNames[skill.level.ordinal])} · $whenDue")
                Text(stringResource(R.string.progress_answers, skill.right.toInt(), (skill.right + skill.wrong).toInt()))
            }
        },
        modifier = Modifier.clickable { onOpen(skill.concept.toInt()) },
    )
    HorizontalDivider()
}

@Composable
private fun describe(entry: StudyDay): String {
    val score = stringResource(R.string.practice_score, entry.right, entry.total)
    val kind = if (entry.diagnostic) " · " + stringResource(R.string.session_diagnostic) else ""
    return "${day(entry.at)} · $score$kind"
}

@Composable
private fun day(at: Long): String =
    DateUtils.formatDateTime(LocalContext.current, at, DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_ABBREV_MONTH)
