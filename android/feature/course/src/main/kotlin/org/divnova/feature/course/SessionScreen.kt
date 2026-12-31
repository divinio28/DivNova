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
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.design.levelNames
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.SessionStep
import org.divnova.core.engine.ffi.Source
import org.divnova.core.engine.ffi.StepReason

private val SessionMode.title: Int
    get() = if (this == SessionMode.DIAGNOSTIC) R.string.session_diagnostic else R.string.session_adaptive

private val SessionStep.why: Int
    get() = when (reason) {
        StepReason.DIAGNOSTIC -> R.string.reason_diagnostic
        StepReason.MISTAKE -> if (before?.definition != null) R.string.reason_mistake_explained else R.string.reason_mistake
        StepReason.REVIEW -> R.string.reason_review
        StepReason.NEW -> R.string.reason_new
        StepReason.DEEPEN -> R.string.reason_deepen
    }

/** A diagnostic or a session: an explanation when it helps, a question, its correction, then what follows. */
@Composable
fun SessionScreen(viewModel: SessionViewModel, mode: SessionMode, onBack: () -> Unit, onOpenSource: (Source) -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val working = state as? SessionState.Working
    Scaffold(
        topBar = { DivTopBar(stringResource(mode.title), onBack) },
        bottomBar = {
            Row(
                Modifier.fillMaxWidth().navigationBarsPadding().padding(Spacing.medium),
                horizontalArrangement = Arrangement.End,
            ) {
                when {
                    working == null -> if (state !is SessionState.Preparing) {
                        Button(onClick = onBack) { Text(stringResource(R.string.lesson_finish)) }
                    }
                    working.reading -> Button(onClick = viewModel::startQuestion) { Text(stringResource(R.string.session_ready)) }
                    else -> Button(
                        onClick = viewModel::next,
                        enabled = viewModel.answers.verdict(working.step.exercise) != null,
                    ) { Text(stringResource(R.string.lesson_next)) }
                }
            }
        },
    ) { padding ->
        when (val current = state) {
            SessionState.Preparing -> Message(
                stringResource(R.string.course_loading_title),
                stringResource(R.string.session_preparing),
                Modifier.padding(padding),
                loading = true,
            )
            SessionState.Failed -> Message(
                stringResource(R.string.error_title), stringResource(R.string.error_io), Modifier.padding(padding),
            )
            SessionState.Empty -> Message(
                stringResource(R.string.practice_none_title), stringResource(R.string.practice_none_text), Modifier.padding(padding),
            )
            SessionState.UpToDate -> Message(
                stringResource(R.string.session_up_to_date), stringResource(R.string.session_up_to_date_text), Modifier.padding(padding),
            )
            is SessionState.Finished -> Results(current, mode, padding)
            is SessionState.Working -> Exercise(viewModel, current, padding, onOpenSource)
        }
    }
}

@Composable
private fun Exercise(
    viewModel: SessionViewModel,
    working: SessionState.Working,
    padding: PaddingValues,
    onOpenSource: (Source) -> Unit,
) {
    val step = working.step
    val list = rememberLazyListState()
    LaunchedEffect(step.position, working.reading) { list.scrollToItem(0) }
    LazyColumn(
        state = list,
        modifier = Modifier.padding(padding).testTag("session"),
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        item { Header(step) }
        if (working.reading) {
            step.before?.let { explanation(it, working.paginated, onOpenSource) }
            return@LazyColumn
        }
        item(key = step.exercise.id) {
            ExerciseCard(step.exercise, viewModel.answers, working.paginated, onOpenSource, canRetry = false)
        }
        if (viewModel.answers.verdict(step.exercise) != null) {
            step.after?.let {
                item { SectionTitle(stringResource(R.string.session_further)) }
                explanation(it, working.paginated, onOpenSource)
            }
        }
    }
}

@Composable
private fun Header(step: SessionStep) {
    LinearProgressIndicator(
        progress = { step.position.toFloat() / step.length.toFloat() },
        modifier = Modifier.fillMaxWidth(),
    )
    Text(
        stringResource(R.string.practice_position, step.position.toInt(), step.length.toInt()),
        style = MaterialTheme.typography.labelLarge,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    // The notion is the answer of most questions: it is not named here.
    Text(stringResource(step.why), style = MaterialTheme.typography.bodyMedium)
}

@Composable
private fun Results(result: SessionState.Finished, mode: SessionMode, padding: PaddingValues) {
    LazyColumn(
        modifier = Modifier.padding(padding).testTag("session-results"),
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        item {
            Text(stringResource(R.string.practice_score, result.right, result.total), style = MaterialTheme.typography.headlineSmall)
        }
        if (mode == SessionMode.DIAGNOSTIC) item { Text(stringResource(R.string.session_diagnostic_note)) }
        if (result.changes.isNotEmpty()) {
            item { SectionTitle(stringResource(R.string.session_changes)) }
            items(result.changes) { change ->
                Text(
                    stringResource(
                        R.string.session_change,
                        change.notion,
                        stringResource(levelNames[change.from.ordinal]),
                        stringResource(levelNames[change.to.ordinal]),
                    ),
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
        }
        if (result.weak.isNotEmpty()) {
            item { SectionTitle(stringResource(R.string.practice_review)) }
            items(result.weak) { Text("• ${it.notion}", style = MaterialTheme.typography.bodyLarge) }
        }
    }
}
