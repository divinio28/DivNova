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
import org.divnova.core.engine.ffi.Source

/** A set of exercises, one at a time, then what to work on again. */
@Composable
fun PracticeScreen(
    viewModel: CourseViewModel,
    choice: PracticeChoice,
    onBack: () -> Unit,
    onOpenSource: (Source) -> Unit,
) {
    LaunchedEffect(viewModel, choice) { viewModel.loadPractice(choice) }
    val state by viewModel.practice.collectAsStateWithLifecycle()
    var index by rememberSaveable { mutableIntStateOf(0) }
    val exercises = (state as? Load.Ready)?.value?.exercises.orEmpty()
    val current = exercises.getOrNull(index)
    val book = viewModel.answers
    Scaffold(
        topBar = { DivTopBar(stringResource(R.string.course_tab_practice), onBack) },
        bottomBar = {
            if (current != null) {
                Row(
                    Modifier.fillMaxWidth().navigationBarsPadding().padding(Spacing.medium),
                    horizontalArrangement = Arrangement.End,
                ) {
                    Button(onClick = { index++ }, enabled = book.verdict(current) != null) {
                        Text(stringResource(if (index == exercises.lastIndex) R.string.practice_results else R.string.lesson_next))
                    }
                }
            }
        },
    ) { padding ->
        LoadContent(state, padding, { viewModel.loadPractice(choice) }) { practice ->
            val list = rememberLazyListState()
            LaunchedEffect(index) { list.scrollToItem(0) }
            when {
                practice.exercises.isEmpty() -> Message(
                    stringResource(R.string.practice_none_title),
                    stringResource(R.string.practice_none_text),
                    Modifier.padding(padding),
                )
                current != null -> LazyColumn(
                    state = list,
                    modifier = Modifier.padding(padding),
                    contentPadding = PaddingValues(Spacing.medium),
                    verticalArrangement = Arrangement.spacedBy(Spacing.medium),
                ) {
                    item {
                        LinearProgressIndicator(
                            progress = { (index + 1f) / practice.exercises.size },
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Text(
                            stringResource(R.string.practice_position, index + 1, practice.exercises.size),
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    item(key = current.id) {
                        ExerciseCard(current, book, practice.paginated, onOpenSource, canRetry = false)
                    }
                }
                else -> {
                    val failed = practice.exercises.filter { book.verdict(it)?.correct != true }
                    val notions = failed.flatMap { it.notions }.distinct()
                    LazyColumn(
                        modifier = Modifier.padding(padding),
                        contentPadding = PaddingValues(Spacing.medium),
                        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
                    ) {
                        item {
                            Text(
                                stringResource(
                                    R.string.practice_score,
                                    practice.exercises.size - failed.size,
                                    practice.exercises.size,
                                ),
                                style = MaterialTheme.typography.headlineSmall,
                            )
                        }
                        if (notions.isEmpty()) {
                            item { Text(stringResource(R.string.practice_all_right)) }
                        } else {
                            item { SectionTitle(stringResource(R.string.practice_review)) }
                            items(notions) { Text("• $it", style = MaterialTheme.typography.bodyLarge) }
                            item {
                                Button(
                                    onClick = {
                                        viewModel.repeat(failed)
                                        index = 0
                                    },
                                    modifier = Modifier.fillMaxWidth(),
                                ) { Text(stringResource(R.string.practice_repeat)) }
                            }
                        }
                        item {
                            OutlinedButton(onClick = onBack, modifier = Modifier.fillMaxWidth()) {
                                Text(stringResource(R.string.lesson_finish))
                            }
                        }
                    }
                }
            }
        }
    }
}
