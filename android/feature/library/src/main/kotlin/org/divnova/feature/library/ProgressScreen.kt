package org.divnova.feature.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.data.Area
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.ExperimentalNote
import org.divnova.core.design.LevelCounts
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.Spacing
import org.divnova.core.design.levelNames
import org.divnova.core.design.subjectNames

/** Every subject on its own. There is no overall mark on purpose. */
@Composable
fun ProgressScreen(viewModel: ProgressViewModel, onBack: () -> Unit, onOpenCourse: (String) -> Unit, onOpenTraining: (Area) -> Unit) {
    val subjects by viewModel.subjects.collectAsStateWithLifecycle()
    val trainings by viewModel.trainings.collectAsStateWithLifecycle(emptyList())
    Scaffold(topBar = { DivTopBar(stringResource(R.string.progress_title), onBack) }) { padding ->
        val list = subjects ?: return@Scaffold
        if (list.isEmpty() && trainings.isEmpty()) {
            Message(stringResource(R.string.library_empty_title), stringResource(R.string.progress_empty), Modifier.padding(padding))
            return@Scaffold
        }
        LazyColumn(
            modifier = Modifier.padding(padding).testTag("subjects"),
            contentPadding = PaddingValues(Spacing.medium),
            verticalArrangement = Arrangement.spacedBy(Spacing.medium),
        ) {
            item {
                Text(
                    stringResource(R.string.progress_subjects_note),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                ExperimentalNote(Modifier.padding(top = Spacing.small))
            }
            items(list, key = { it.subject.orEmpty() }) { SubjectCard(it, onOpenCourse) }
            items(trainings, key = { "training-${it.area}" }) { TrainingCard(it, onOpenTraining) }
        }
    }
}

@Composable
private fun SubjectCard(standing: SubjectStanding, onOpenCourse: (String) -> Unit) {
    Card(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(Spacing.medium), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
            val name = stringResource(subjectNames[standing.subject] ?: R.string.subject_unknown)
            Levels(name, standing.level.ordinal, standing.counts, standing.due)
            standing.courses.forEach { course ->
                OutlinedButton(onClick = { onOpenCourse(course.course.id) }, modifier = Modifier.fillMaxWidth()) {
                    Text(course.course.title)
                }
            }
        }
    }
}

/** Calculation and diagrams, followed like the subjects although they need no course. */
@Composable
private fun TrainingCard(standing: TrainingStanding, onOpen: (Area) -> Unit) {
    Card(Modifier.fillMaxWidth().testTag("training-${standing.area.name}")) {
        Column(Modifier.padding(Spacing.medium), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
            val diagrams = standing.area == Area.UML
            val name = stringResource(if (diagrams) R.string.diagram_title else R.string.math_title)
            Levels(name, standing.level.ordinal, standing.counts, standing.due)
            OutlinedButton(onClick = { onOpen(standing.area) }, modifier = Modifier.fillMaxWidth()) {
                Text(stringResource(if (diagrams) R.string.diagram_open else R.string.math_open))
            }
        }
    }
}

@Composable
private fun Levels(name: String, level: Int, counts: List<Int>, due: Int) {
    Text(name, style = MaterialTheme.typography.titleLarge)
    Text(stringResource(levelNames[level]), style = MaterialTheme.typography.titleMedium)
    if (counts.sum() > 0) LevelCounts(counts)
    if (due > 0) Text(pluralStringResource(R.plurals.progress_due, due, due))
}
