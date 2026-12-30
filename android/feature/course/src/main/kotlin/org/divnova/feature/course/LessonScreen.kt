package org.divnova.feature.course

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.LessonStep
import org.divnova.core.engine.ffi.Source

/** A chapter, one step at a time. */
@Composable
fun LessonScreen(viewModel: CourseViewModel, chapter: Int, onBack: () -> Unit, onOpenSource: (Source) -> Unit) {
    LaunchedEffect(viewModel, chapter) { viewModel.loadLesson(chapter) }
    val state by viewModel.lesson.collectAsStateWithLifecycle()
    var index by rememberSaveable { mutableIntStateOf(0) }
    val lesson = (state as? Load.Ready)?.value
    Scaffold(
        topBar = { DivTopBar(lesson?.title ?: stringResource(R.string.chapter_untitled), onBack) },
        bottomBar = {
            if (lesson != null && lesson.steps.isNotEmpty()) {
                val last = index >= lesson.steps.lastIndex
                Row(
                    Modifier.fillMaxWidth().navigationBarsPadding().padding(Spacing.medium),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    OutlinedButton(onClick = { index-- }, enabled = index > 0) {
                        Text(stringResource(R.string.lesson_previous))
                    }
                    Button(onClick = { if (last) onBack() else index++ }) {
                        Text(stringResource(if (last) R.string.lesson_finish else R.string.lesson_next))
                    }
                }
            }
        },
    ) { padding ->
        LoadContent(state, padding, { viewModel.loadLesson(chapter) }) { ready ->
            val step = ready.steps.getOrNull(index)
            if (step == null) {
                Message(stringResource(R.string.chapter_empty), stringResource(R.string.lesson_empty), Modifier.padding(padding))
            } else {
                val list = rememberLazyListState()
                LaunchedEffect(index) { list.scrollToItem(0) }
                LazyColumn(
                    state = list,
                    modifier = Modifier.padding(padding),
                    contentPadding = PaddingValues(Spacing.medium),
                    verticalArrangement = Arrangement.spacedBy(Spacing.medium),
                ) {
                    item {
                        LinearProgressIndicator(
                            progress = { (index + 1f) / ready.steps.size },
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Text(
                            stringResource(R.string.lesson_step, index + 1, ready.steps.size),
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        StepHeader(step)
                    }
                    when (step) {
                        is LessonStep.KeyPoints -> items(step.quotes) { QuoteItem(it, ready.paginated, onOpenSource) }
                        is LessonStep.NewTerm -> item {
                            QuoteItem(step.definition.sentence, ready.paginated, onOpenSource, title = step.definition.term)
                        }
                        is LessonStep.Reading -> items(step.quotes) { QuoteItem(it, ready.paginated, onOpenSource) }
                    }
                }
            }
        }
    }
}

@Composable
private fun StepHeader(step: LessonStep) {
    when (step) {
        is LessonStep.KeyPoints -> {
            SectionTitle(stringResource(R.string.lesson_key_points))
            Text(
                stringResource(R.string.lesson_key_points_note),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        is LessonStep.NewTerm -> SectionTitle(stringResource(R.string.lesson_new_term))
        is LessonStep.Reading -> SectionTitle(stringResource(R.string.lesson_reading, step.part, step.parts))
    }
}
