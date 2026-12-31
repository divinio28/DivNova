package org.divnova.feature.course

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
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
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.ConceptItem
import org.divnova.core.engine.ffi.LessonStep
import org.divnova.core.engine.ffi.NotionLesson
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
                    }
                    when (step) {
                        is LessonStep.Overview -> overview(step.notions)
                        is LessonStep.Notion -> notion(step.lesson, viewModel.answers, ready.paginated, onOpenSource)
                        is LessonStep.Reading -> {
                            item {
                                SectionTitle(
                                    stringResource(R.string.lesson_reading, step.part.toInt(), step.parts.toInt()),
                                )
                            }
                            items(step.quotes) { QuoteItem(it, ready.paginated, onOpenSource) }
                        }
                        is LessonStep.Recap -> {
                            if (step.quotes.isNotEmpty()) {
                                item {
                                    SectionTitle(stringResource(R.string.lesson_key_points))
                                    Note(R.string.lesson_key_points_note)
                                }
                                items(step.quotes) { QuoteItem(it, ready.paginated, onOpenSource) }
                            }
                            if (step.questions.isNotEmpty()) {
                                item { SectionTitle(stringResource(R.string.lesson_final_check)) }
                                items(step.questions, key = { it.id }) {
                                    ExerciseCard(it, viewModel.answers, ready.paginated, onOpenSource, canRetry = true)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Note(text: Int) {
    Text(
        stringResource(text),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

private fun LazyListScope.overview(notions: List<ConceptItem>) {
    item {
        SectionTitle(stringResource(R.string.lesson_overview))
        Note(R.string.lesson_overview_note)
    }
    itemsIndexed(notions) { i, notion ->
        Text("${i + 1}. ${notion.label}", style = MaterialTheme.typography.bodyLarge)
    }
}

/** One notion, then a question about it. */
private fun LazyListScope.notion(
    lesson: NotionLesson,
    book: AnswerBook,
    paginated: Boolean,
    onSource: (Source) -> Unit,
) {
    explanation(lesson, paginated, onSource)
    item(key = "check-${lesson.concept.index}") {
        SectionTitle(stringResource(R.string.notion_check))
        val check = lesson.check
        if (check == null) {
            Note(R.string.notion_no_check)
        } else {
            ExerciseCard(check, book, paginated, onSource, canRetry = true)
        }
    }
}

/** What to know first, what the notion is, and what the course adds. */
internal fun LazyListScope.explanation(lesson: NotionLesson, paginated: Boolean, onSource: (Source) -> Unit) {
    item {
        Text(
            lesson.concept.label.replaceFirstChar { it.uppercase() },
            modifier = Modifier.semantics { heading() },
            style = MaterialTheme.typography.headlineSmall,
        )
    }
    if (lesson.needs.isNotEmpty()) {
        item { SectionTitle(stringResource(R.string.notion_needs)) }
        items(lesson.needs) { QuoteItem(it.definition, paginated, onSource, title = it.label) }
    }
    lesson.definition?.let { definition ->
        item {
            SectionTitle(stringResource(R.string.concept_definitions))
            QuoteItem(definition, paginated, onSource)
        }
    }
    lesson.parts?.let { parts ->
        item {
            SectionTitle(stringResource(R.string.notion_decomposed))
            Part(R.string.notion_category, parts.category)
            Part(R.string.notion_detail, parts.detail)
        }
    }
    if (lesson.facts.isNotEmpty()) {
        item { SectionTitle(stringResource(R.string.notion_facts)) }
        items(lesson.facts) { QuoteItem(it, paginated, onSource) }
    }
    if (lesson.links.isNotEmpty()) {
        item {
            SectionTitle(stringResource(R.string.concept_links))
            Note(R.string.notion_links_note)
            lesson.links.forEach { Text("• ${describe(it)}", style = MaterialTheme.typography.bodyLarge) }
        }
    }
    if (lesson.examples.isNotEmpty()) {
        item { SectionTitle(stringResource(R.string.concept_examples)) }
        items(lesson.examples) { QuoteItem(it, paginated, onSource) }
    }
}

@Composable
private fun Part(label: Int, text: String) {
    Text(
        stringResource(label),
        modifier = Modifier.padding(top = Spacing.small),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    Text(text, style = MaterialTheme.typography.bodyLarge)
}
