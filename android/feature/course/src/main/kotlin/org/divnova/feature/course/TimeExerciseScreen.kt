package org.divnova.feature.course

import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.math.abs
import kotlin.math.roundToInt
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.IconAction
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.Source
import org.divnova.core.engine.ffi.TimeEvent
import org.divnova.core.engine.ffi.TimeTask

/** Exercises about the order of the events of a course. */
@Composable
fun TimeExerciseScreen(viewModel: TimeViewModel, onBack: () -> Unit, onOpenSource: (Source) -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    Scaffold(topBar = { DivTopBar(stringResource(R.string.time_exercise_title), onBack) }) { padding ->
        val modifier = Modifier.padding(padding)
        val finish = @Composable { Button(onBack) { Text(stringResource(R.string.lesson_finish)) } }
        when (val current = state) {
            TimeState.Loading -> Unit
            TimeState.Failed -> Message(stringResource(R.string.error_title), stringResource(R.string.error_io), modifier)
            TimeState.Nothing ->
                Message(stringResource(R.string.time_done_title), stringResource(R.string.time_too_few), modifier) { finish() }
            is TimeState.Finished -> Message(
                stringResource(R.string.practice_score, current.right, current.total),
                stringResource(R.string.time_done_text),
                modifier.testTag("time-results"),
            ) { finish() }
            is TimeState.Working -> Work(current.work, viewModel, modifier, onOpenSource)
        }
    }
}

@Composable
private fun Work(work: TimeWork, viewModel: TimeViewModel, modifier: Modifier, onOpenSource: (Source) -> Unit) {
    val exercise = work.exercise
    // Each question, then its correction, is read from the top.
    val list = rememberLazyListState()
    LaunchedEffect(exercise.id, work.verdict) { list.scrollToItem(0) }
    LazyColumn(
        state = list,
        modifier = modifier.testTag("time-exercise"),
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                LinearProgressIndicator(
                    progress = { exercise.position.toFloat() / exercise.length.toFloat() },
                    modifier = Modifier.fillMaxWidth(),
                )
                Text(
                    stringResource(R.string.practice_position, exercise.position.toInt(), exercise.length.toInt()),
                    style = MaterialTheme.typography.labelLarge,
                )
                val question = when {
                    exercise.task == TimeTask.FIRST -> R.string.time_first
                    exercise.task == TimeTask.DATES -> R.string.time_dates
                    exercise.undated -> R.string.time_order_steps
                    else -> R.string.time_order
                }
                Text(stringResource(question), style = MaterialTheme.typography.titleLarge)
                if (exercise.task == TimeTask.ORDER && work.verdict == null) {
                    Text(stringResource(R.string.time_order_help), style = MaterialTheme.typography.bodyMedium)
                }
            }
        }
        if (work.verdict == null) {
            when (exercise.task) {
                TimeTask.FIRST -> itemsIndexed(exercise.items) { i, event -> Choice(event, i, work.first == i) { viewModel.choose(i) } }
                TimeTask.ORDER -> item { Reorder(work, viewModel::move) }
                TimeTask.DATES -> itemsIndexed(exercise.items) { i, event -> DateChoice(event, i, work, viewModel::give) }
            }
            item {
                Button(viewModel::check, enabled = work.answer != null) { Text(stringResource(R.string.exercise_check)) }
            }
        } else {
            item { Correction(work) }
            item { SectionTitle(stringResource(R.string.time_solution)) }
            val inOrder = if (exercise.task == TimeTask.DATES) exercise.items else exercise.answer.map { exercise.items[it.toInt()] }
            items(inOrder) { event -> QuoteItem(event.quote, work.paginated, onOpenSource, title = event.date.ifEmpty { null }) }
            item { Button(viewModel::next) { Text(stringResource(R.string.lesson_next)) } }
        }
    }
}

@Composable
private fun Choice(event: TimeEvent, index: Int, selected: Boolean, onChoose: () -> Unit) {
    val color = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outlineVariant
    Card(
        onClick = onChoose,
        modifier = Modifier.fillMaxWidth().testTag("time-choice-$index")
            .border(if (selected) 2.dp else 1.dp, color, CardDefaults.shape),
    ) { Text(event.label, Modifier.padding(Spacing.medium), style = MaterialTheme.typography.bodyLarge) }
}

/** Cards moved with a handle; each arrow does the same for a finger or a screen reader. */
@Composable
private fun Reorder(work: TimeWork, onMove: (Int, Int) -> Unit) {
    val heights = remember(work.exercise.id) { mutableStateMapOf<Int, Int>() }
    var dragged by remember(work.exercise.id) { mutableStateOf<Int?>(null) }
    var shift by remember(work.exercise.id) { mutableFloatStateOf(0f) }
    val order by rememberUpdatedState(work.order)
    val move by rememberUpdatedState(onMove)
    Column(Modifier.testTag("time-order"), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        work.order.forEachIndexed { place, item ->
            key(item) {
                val event = work.exercise.items[item]
                val moving = dragged == item
                Card(
                    modifier = Modifier.fillMaxWidth()
                        .testTag("time-item-$item")
                        .onSizeChanged { heights[item] = it.height }
                        .zIndex(if (moving) 1f else 0f)
                        .offset { IntOffset(0, if (moving) shift.roundToInt() else 0) },
                    elevation = CardDefaults.cardElevation(if (moving) 8.dp else 0.dp),
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(
                            painterResource(R.drawable.ic_drag),
                            contentDescription = null,
                            modifier = Modifier.testTag("time-handle-$item").size(48.dp).padding(12.dp)
                                .pointerInput(work.exercise.id, item) {
                                    detectVerticalDragGestures(
                                        onDragStart = { dragged = item; shift = 0f },
                                        onDragEnd = { dragged = null; shift = 0f },
                                        onDragCancel = { dragged = null; shift = 0f },
                                    ) { change, amount ->
                                        change.consume()
                                        shift += amount
                                        val at = order.indexOf(item)
                                        val next = if (shift > 0) at + 1 else at - 1
                                        val neighbour = order.getOrNull(next) ?: return@detectVerticalDragGestures
                                        val size = (heights[neighbour] ?: 0).toFloat()
                                        // Past the middle of the next card, the two change places.
                                        if (abs(shift) > size / 2) {
                                            shift += if (shift > 0) -size else size
                                            move(at, next)
                                        }
                                    }
                                },
                        )
                        Text(event.label, Modifier.weight(1f).padding(vertical = Spacing.medium), style = MaterialTheme.typography.bodyLarge)
                        Column {
                            IconAction(
                                R.drawable.ic_up, stringResource(R.string.time_move_up, event.label), { onMove(place, place - 1) }, place > 0,
                            )
                            IconAction(
                                R.drawable.ic_down,
                                stringResource(R.string.time_move_down, event.label),
                                { onMove(place, place + 1) },
                                place < work.order.lastIndex,
                            )
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DateChoice(event: TimeEvent, index: Int, work: TimeWork, onGive: (Int, Int) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        Text(event.label, style = MaterialTheme.typography.bodyLarge)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
            work.exercise.dates.forEachIndexed { date, text ->
                FilterChip(
                    selected = work.dates[index] == date,
                    onClick = { onGive(index, date) },
                    label = { Text(text) },
                    modifier = Modifier.testTag("time-date-$index-$date"),
                )
            }
        }
    }
}

@Composable
private fun Correction(work: TimeWork) {
    val verdict = work.verdict ?: return
    val exercise = work.exercise
    val dates = exercise.task == TimeTask.DATES
    Column(
        Modifier.semantics { liveRegion = LiveRegionMode.Polite }.testTag("time-verdict"),
        verticalArrangement = Arrangement.spacedBy(Spacing.small),
    ) {
        val title = when {
            !verdict.right -> R.string.time_wrong
            dates -> R.string.time_right_dates
            else -> R.string.time_right
        }
        val color = if (verdict.right) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.error
        Text(stringResource(title), style = MaterialTheme.typography.titleMedium, color = color)
        verdict.gaps.forEach { gap ->
            val (a, b) = exercise.items[gap.earlier.toInt()] to exercise.items[gap.later.toInt()]
            val text = if (exercise.undated) {
                stringResource(R.string.time_gap_steps, a.label, b.label)
            } else {
                stringResource(R.string.time_gap, a.label, a.date, b.label, b.date)
            }
            Text(text, style = MaterialTheme.typography.bodyLarge)
        }
        if (dates) {
            verdict.missed.forEach { missed ->
                val item = missed.toInt()
                val given = work.dates[item]?.let { exercise.dates[it] }.orEmpty()
                Text(
                    stringResource(R.string.time_wrong_date, exercise.items[item].label, exercise.items[item].date, given),
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
        }
    }
}
