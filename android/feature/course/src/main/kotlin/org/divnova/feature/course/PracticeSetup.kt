package org.divnova.feature.course

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.Chapter
import org.divnova.core.engine.ffi.ExerciseKind

private const val WHOLE_COURSE = -1

internal fun ExerciseKind.label(): Int = when (this) {
    ExerciseKind.CHOICE -> R.string.kind_choice
    ExerciseKind.TRUE_FALSE -> R.string.kind_true_false
    ExerciseKind.FILL_BLANKS -> R.string.kind_blanks
    ExerciseKind.MATCHING -> R.string.kind_matching
    ExerciseKind.RECALL -> R.string.kind_recall
}

/** The learner chooses what to practise; the course says what it can offer. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun PracticeSetup(viewModel: CourseViewModel, chapters: List<Chapter>, onStart: (PracticeChoice) -> Unit, onOpenSheet: () -> Unit) {
    var chapter by rememberSaveable { mutableIntStateOf(WHOLE_COURSE) }
    var kinds by rememberSaveable { mutableStateOf(listOf<String>()) }
    var count by rememberSaveable { mutableIntStateOf(10) }
    var mistakes by rememberSaveable { mutableStateOf(true) }
    var choosing by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(viewModel, chapter) { viewModel.loadOffer(chapter.takeIf { it != WHOLE_COURSE }) }
    val state by viewModel.offer.collectAsStateWithLifecycle()

    @Composable
    fun title(index: Int): String = when (index) {
        WHOLE_COURSE -> stringResource(R.string.practice_whole_course)
        else -> chapters.getOrNull(index)?.title ?: stringResource(R.string.chapter_untitled)
    }

    LazyColumn(
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        // The exercises of the document come first: they are what its author wanted done.
        val written = (state as? Load.Ready)?.value?.written ?: 0
        if (written > 0) {
            item(key = "written") {
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                    SectionTitle(stringResource(R.string.sheet_title))
                    Text(pluralStringResource(R.plurals.sheet_count, written, written))
                    Button(onOpenSheet, Modifier.fillMaxWidth().testTag("sheet-open")) { Text(stringResource(R.string.sheet_start)) }
                }
            }
        }
        item {
            SectionTitle(stringResource(R.string.practice_chapter))
            OutlinedButton(onClick = { choosing = true }, modifier = Modifier.fillMaxWidth()) { Text(title(chapter)) }
        }
        item {
            LoadContent(state, PaddingValues(0.dp), { viewModel.loadOffer(chapter.takeIf { it != WHOLE_COURSE }) }) { offer ->
                val chosen = ExerciseKind.entries.filter { it.name in kinds }.toSet()
                val possible = offer.available.filterKeys { chosen.isEmpty() || it in chosen }.values.sum()
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
                    if (offer.available.values.sum() == 0) {
                        Text(stringResource(R.string.practice_none_title), style = MaterialTheme.typography.titleMedium)
                        Text(stringResource(R.string.practice_none_text))
                    } else {
                        Column {
                            SectionTitle(stringResource(R.string.practice_kinds))
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
                                ExerciseKind.entries.forEach { kind ->
                                    val available = offer.available.getValue(kind)
                                    FilterChip(
                                        selected = kind in chosen,
                                        enabled = available > 0,
                                        onClick = {
                                            kinds = if (kind.name in kinds) kinds - kind.name else kinds + kind.name
                                        },
                                        label = { Text("${stringResource(kind.label())} ($available)") },
                                    )
                                }
                            }
                            Text(
                                stringResource(R.string.practice_kinds_note),
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        Column {
                            SectionTitle(stringResource(R.string.practice_count))
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
                                listOf(5, 10, 20).forEach { value ->
                                    FilterChip(
                                        selected = count == value,
                                        onClick = { count = value },
                                        label = { Text(value.toString()) },
                                    )
                                }
                            }
                        }
                        if (offer.weakNotions.isNotEmpty()) {
                            Row(
                                Modifier
                                    .fillMaxWidth()
                                    .heightIn(min = 48.dp)
                                    .toggleable(value = mistakes, role = Role.Switch, onValueChange = { mistakes = it }),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Column(Modifier.weight(1f)) {
                                    Text(stringResource(R.string.practice_mistakes), style = MaterialTheme.typography.titleMedium)
                                    Text(
                                        offer.weakNotions.take(6).joinToString(),
                                        style = MaterialTheme.typography.bodyMedium,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                                Switch(checked = mistakes, onCheckedChange = null)
                            }
                        }
                        val total = minOf(count, possible)
                        Button(
                            onClick = {
                                onStart(
                                    PracticeChoice(
                                        chapter = chapter.takeIf { it != WHOLE_COURSE },
                                        kinds = chosen,
                                        count = count,
                                        mistakesFirst = mistakes && offer.weakNotions.isNotEmpty(),
                                    ),
                                )
                            },
                            enabled = total > 0,
                            modifier = Modifier.fillMaxWidth().testTag("practice-start"),
                        ) { Text(pluralStringResource(R.plurals.practice_start, total, total)) }
                    }
                }
            }
        }
    }

    if (choosing) {
        AlertDialog(
            onDismissRequest = { choosing = false },
            title = { Text(stringResource(R.string.practice_chapter)) },
            text = {
                LazyColumn {
                    items(listOf(WHOLE_COURSE) + chapters.filter { it.totalSentences > 0u }.map { it.index.toInt() }) { index ->
                        Row(
                            Modifier
                                .fillMaxWidth()
                                .heightIn(min = 48.dp)
                                .selectable(selected = index == chapter, role = Role.RadioButton) {
                                    chapter = index
                                    choosing = false
                                },
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            RadioButton(selected = index == chapter, onClick = null)
                            Text(title(index), Modifier.padding(start = Spacing.small))
                        }
                    }
                }
            },
            confirmButton = { TextButton(onClick = { choosing = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}
