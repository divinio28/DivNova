package org.divnova.feature.course

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.PrimaryScrollableTabRow
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.IconAction
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.design.SubjectChoice
import org.divnova.core.engine.ffi.Answer
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.Source
import org.divnova.core.engine.ffi.WordCoverage

private val tabs = listOf(
    R.string.course_tab_understand,
    R.string.course_tab_practice,
    R.string.course_tab_progress,
    R.string.course_tab_time,
    R.string.course_tab_concepts,
    R.string.course_tab_ask,
)

/** A course: its chapters, its notions, and questions asked to it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CourseScreen(
    viewModel: CourseViewModel,
    onBack: () -> Unit,
    onOpenLesson: (Int) -> Unit,
    onOpenConcept: (Int) -> Unit,
    onPractise: (PracticeChoice) -> Unit,
    onStartSession: (SessionMode, Int?) -> Unit,
    onPractiseTime: () -> Unit,
    onOpenSheet: () -> Unit,
    onOpenDocument: () -> Unit,
    onOpenSource: (Source) -> Unit,
) {
    LaunchedEffect(viewModel) { viewModel.loadOverview() }
    val overview by viewModel.overview.collectAsStateWithLifecycle()
    var tab by rememberSaveable { mutableIntStateOf(0) }
    Scaffold(
        topBar = {
            DivTopBar((overview as? Load.Ready)?.value?.title.orEmpty(), onBack) {
                IconAction(R.drawable.ic_document, stringResource(R.string.course_open_document), onOpenDocument)
            }
        },
    ) { padding ->
        LoadContent(overview, padding, viewModel::loadOverview) { course ->
            Column(Modifier.padding(padding)) {
                val stored by viewModel.stored.collectAsStateWithLifecycle()
                stored?.takeIf { it.subjectLevel != null }?.let {
                    SubjectChoice(
                        subject = it.subject,
                        chosen = it.chosenSubject != null,
                        sure = it.subjectLevel == 2,
                        suggestions = it.suggestions,
                        words = it.subjectWords.orEmpty().lines().filter { it.isNotEmpty() },
                        onChoose = viewModel::chooseSubject,
                    )
                }
                PrimaryScrollableTabRow(selectedTabIndex = tab, edgePadding = Spacing.small) {
                    tabs.forEachIndexed { i, title ->
                        Tab(selected = tab == i, onClick = { tab = i }, text = { Text(stringResource(title)) })
                    }
                }
                when (tab) {
                    0 -> Chapters(course, onOpenLesson)
                    1 -> PracticeSetup(viewModel, course.chapters, onPractise, onOpenSheet)
                    2 -> ProgressTab(viewModel, course.chapters, onStartSession, onOpenConcept)
                    3 -> TimelineTab(viewModel, course.paginated, onPractiseTime, onOpenSource)
                    4 -> Concepts(course, onOpenConcept)
                    else -> {
                        val answer by viewModel.answer.collectAsStateWithLifecycle()
                        Ask(answer, course.paginated, viewModel::ask, onOpenSource)
                    }
                }
            }
        }
    }
}

@Composable
private fun Chapters(course: CourseOverview, onOpen: (Int) -> Unit) {
    if (course.chapters.isEmpty()) {
        Message(stringResource(R.string.course_tab_understand), stringResource(R.string.course_no_chapters))
        return
    }
    LazyColumn {
        items(course.chapters, key = { it.index.toInt() }) { chapter ->
            val count = chapter.totalSentences.toInt()
            val indent = (chapter.level.toInt() - 1).coerceIn(0, 3) * 16
            ListItem(
                headlineContent = { Text(chapter.title ?: stringResource(R.string.chapter_untitled)) },
                supportingContent = {
                    Column {
                        val size = if (count == 0) {
                            stringResource(R.string.chapter_empty)
                        } else {
                            pluralStringResource(R.plurals.chapter_sentences, count, count)
                        }
                        // The page tells apart titles that repeat, such as "Problème 1" in several subjects.
                        val page = if (course.paginated) stringResource(R.string.chapter_page, chapter.page.toInt()) else null
                        Text(listOfNotNull(page, size).joinToString(" · "))
                        if (chapter.missingBefore.isNotEmpty()) {
                            Text(
                                stringResource(R.string.chapter_missing, chapter.missingBefore.joinToString()),
                                color = MaterialTheme.colorScheme.tertiary,
                            )
                        }
                    }
                },
                modifier = Modifier.clickable(enabled = count > 0) { onOpen(chapter.index.toInt()) }.padding(start = indent.dp),
            )
            HorizontalDivider()
        }
    }
}

@Composable
private fun Concepts(course: CourseOverview, onOpen: (Int) -> Unit) {
    if (course.concepts.isEmpty()) {
        Message(stringResource(R.string.course_tab_concepts), stringResource(R.string.concepts_empty))
        return
    }
    LazyColumn {
        item {
            Text(
                stringResource(R.string.concepts_note),
                modifier = Modifier.padding(Spacing.medium),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        items(course.concepts, key = { it.index.toInt() }) { concept ->
            val mentions = concept.mentions.toInt()
            ListItem(
                headlineContent = { Text(concept.label) },
                supportingContent = { Text(pluralStringResource(R.plurals.concept_mentions, mentions, mentions)) },
                trailingContent = {
                    if (concept.defined) {
                        Text(stringResource(R.string.concept_defined), color = MaterialTheme.colorScheme.tertiary)
                    }
                },
                modifier = Modifier.clickable { onOpen(concept.index.toInt()) },
            )
            HorizontalDivider()
        }
    }
}

@Composable
private fun Ask(answer: Answer?, paginated: Boolean, onAsk: (String) -> Unit, onOpenSource: (Source) -> Unit) {
    var question by rememberSaveable { mutableStateOf("") }
    LazyColumn(
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        item {
            OutlinedTextField(
                value = question,
                onValueChange = { question = it },
                modifier = Modifier.fillMaxWidth(),
                label = { Text(stringResource(R.string.ask_label)) },
                supportingText = { Text(stringResource(R.string.ask_hint)) },
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { onAsk(question) }),
                singleLine = true,
            )
            Button(onClick = { onAsk(question) }, enabled = question.isNotBlank()) {
                Text(stringResource(R.string.ask_action))
            }
        }
        if (answer != null) {
            item {
                val title = when (answer.coverage) {
                    WordCoverage.FULL -> R.string.ask_full
                    WordCoverage.PARTIAL -> R.string.ask_partial
                    WordCoverage.NONE -> R.string.ask_none_title
                }
                SectionTitle(stringResource(title))
                if (answer.coverage == WordCoverage.NONE) {
                    Text(stringResource(R.string.ask_none_text))
                } else if (answer.unknownWords.isNotEmpty()) {
                    Text(stringResource(R.string.ask_unknown, answer.unknownWords.joinToString()))
                }
            }
            items(answer.passages) { QuoteItem(it, paginated, onOpenSource) }
        }
    }
}
