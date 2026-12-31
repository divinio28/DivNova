package org.divnova.feature.course

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.ExperimentalNote
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.design.levelNames
import org.divnova.core.engine.YearUnit
import org.divnova.core.engine.approximateYears
import org.divnova.core.engine.ffi.CourseTimeline
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.OpenDate
import org.divnova.core.engine.ffi.Source
import org.divnova.core.engine.ffi.TimeEvent
import org.divnova.core.engine.ffi.TimeLinkKind
import org.divnova.core.engine.ffi.UnplacedDate
import java.text.NumberFormat

private val OpenDate.reason: Int
    get() = when (this) {
        OpenDate.NO_YEAR -> R.string.time_no_year
        OpenDate.DAY_OR_MONTH -> R.string.time_day_or_month
        OpenDate.LIMIT -> R.string.time_limit
        OpenDate.RELATIVE -> R.string.time_relative
        OpenDate.SEVERAL -> R.string.time_several
        OpenDate.UNCLEAR -> R.string.time_unclear
    }

/** Time in the course: a line to scale, the events one under the other, and what the text leaves open. */
@Composable
internal fun TimelineTab(viewModel: CourseViewModel, paginated: Boolean, onPractise: () -> Unit, onOpenSource: (Source) -> Unit) {
    // Exercises change the levels.
    LifecycleResumeEffect(viewModel) {
        viewModel.loadTimeline()
        onPauseOrDispose {}
    }
    val state by viewModel.timeline.collectAsStateWithLifecycle()
    LoadContent(state, PaddingValues(0.dp), viewModel::loadTimeline) { ready ->
        val time = ready.timeline
        if (time.events.isEmpty() && time.unplaced.isEmpty() && time.sequences.isEmpty()) {
            Message(stringResource(R.string.time_empty_title), stringResource(R.string.time_empty_text))
            return@LoadContent
        }
        LazyColumn(modifier = Modifier.testTag("timeline"), contentPadding = PaddingValues(Spacing.medium)) {
            item {
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
                    if (time.events.isNotEmpty()) Text(stringResource(R.string.time_intro), style = MaterialTheme.typography.bodyMedium)
                    ExperimentalNote()
                    if (time.exercises) {
                        Button(onPractise, Modifier.fillMaxWidth().testTag("time-practise")) { Text(stringResource(R.string.time_practise)) }
                    } else {
                        Text(stringResource(R.string.time_too_few), style = MaterialTheme.typography.bodyMedium)
                    }
                    if (time.events.size > 1) Line(time.events)
                }
            }
            itemsIndexed(time.events, key = { _, e -> e.key }) { index, event ->
                Event(event, time, index, ready.levels.getOrNull(index), paginated, onOpenSource)
            }
            if (time.unplaced.isNotEmpty()) {
                item {
                    SectionTitle(stringResource(R.string.time_open))
                    Text(stringResource(R.string.time_open_text), style = MaterialTheme.typography.bodyMedium)
                }
                items(time.unplaced) { Open(it, time.events, paginated, onOpenSource) }
            }
            sequences(time, paginated, onOpenSource)
        }
    }
}

private fun LazyListScope.sequences(time: CourseTimeline, paginated: Boolean, onOpenSource: (Source) -> Unit) {
    if (time.sequences.isEmpty()) return
    item { SectionTitle(stringResource(R.string.time_steps)) }
    time.sequences.forEach { sequence ->
        item {
            Column(Modifier.padding(vertical = Spacing.small), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                sequence.title?.let { Text(it, style = MaterialTheme.typography.titleMedium) }
                sequence.steps.forEachIndexed { i, step -> Text("${i + 1}. ${step.label}", style = MaterialTheme.typography.bodyLarge) }
                sequence.steps.firstOrNull()?.let { QuoteItem(it.quote, paginated, onOpenSource) }
            }
        }
    }
}

/** Every event at its true distance from the others. */
@Composable
private fun Line(events: List<TimeEvent>) {
    val last = events.maxBy { it.end }
    val spoken = stringResource(R.string.time_line, events.first().date, last.date, events.size)
    val (line, moment, period) = with(MaterialTheme.colorScheme) { Triple(outline, primary, primaryContainer) }
    Column(Modifier.semantics(mergeDescendants = true) { contentDescription = spoken }.testTag("time-line")) {
        Canvas(Modifier.fillMaxWidth().height(40.dp).padding(horizontal = 8.dp)) {
            val middle = size.height / 2
            drawLine(line, Offset(0f, middle), Offset(size.width, middle), 2.dp.toPx(), StrokeCap.Round)
            events.filter { it.period }.forEach {
                val left = (it.start * size.width).toFloat()
                val width = ((it.end - it.start) * size.width).toFloat().coerceAtLeast(3.dp.toPx())
                drawRoundRect(period, Offset(left, middle - 12.dp.toPx()), Size(width, 24.dp.toPx()), CornerRadius(4.dp.toPx()))
                drawRoundRect(
                    moment, Offset(left, middle - 12.dp.toPx()), Size(width, 24.dp.toPx()), CornerRadius(4.dp.toPx()),
                    style = Stroke(1.dp.toPx()),
                )
            }
            events.filter { !it.period }.forEach {
                drawCircle(moment, 5.dp.toPx(), Offset(((it.start + it.end) / 2 * size.width).toFloat(), middle))
            }
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            Text(events.first().date, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.labelMedium)
            Text(last.date, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.labelMedium)
        }
    }
}

@Composable
private fun Event(
    event: TimeEvent,
    time: CourseTimeline,
    index: Int,
    level: MasteryLevel?,
    paginated: Boolean,
    onOpenSource: (Source) -> Unit,
) {
    var open by rememberSaveable(event.key) { mutableStateOf(false) }
    val (line, dot) = MaterialTheme.colorScheme.outlineVariant to MaterialTheme.colorScheme.primary
    Row(Modifier.fillMaxWidth().height(IntrinsicSize.Min).testTag("event-$index").clickable { open = !open }) {
        Canvas(Modifier.width(24.dp).fillMaxHeight()) {
            val x = 8.dp.toPx()
            val y = 26.dp.toPx()
            val top = if (index == 0) y else 0f
            val bottom = if (index == time.events.lastIndex) y else size.height
            drawLine(line, Offset(x, top), Offset(x, bottom), 2.dp.toPx())
            if (event.period) {
                // Something that lasted is a bar, a moment is a dot.
                drawRoundRect(dot, Offset(x - 4.dp.toPx(), y - 10.dp.toPx()), Size(8.dp.toPx(), 28.dp.toPx()), CornerRadius(4.dp.toPx()))
            } else {
                drawCircle(dot, 6.dp.toPx(), Offset(x, y))
            }
        }
        Column(Modifier.weight(1f).padding(vertical = Spacing.small)) {
            if (event.yearsSincePrevious > 0u) {
                Text(
                    elapsed(event.yearsSincePrevious.toLong()),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Text(event.date, style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.primary)
            Text(event.label, style = MaterialTheme.typography.bodyLarge)
            if (level != null && level != MasteryLevel.NOT_STARTED) {
                Text(stringResource(levelNames[level.ordinal]), style = MaterialTheme.typography.labelMedium)
            }
            if (open) {
                Links(time, index)
                QuoteItem(event.quote, paginated, onOpenSource)
            }
        }
    }
}

/** "about 4.4 billion years later": large gaps are rounded, never cut. */
@Composable
private fun elapsed(years: Long): String {
    val gap = approximateYears(years)
    val number = NumberFormat.getInstance(LocalConfiguration.current.locales[0]).format(gap.number)
    return when (gap.unit) {
        YearUnit.YEARS -> pluralStringResource(R.plurals.time_years, gap.number.toInt(), number)
        YearUnit.MILLIONS -> stringResource(R.string.time_million_years, number)
        YearUnit.BILLIONS -> stringResource(R.string.time_billion_years, number)
    }
}

@Composable
private fun Links(time: CourseTimeline, index: Int) {
    time.links.forEach { link ->
        val (from, to) = link.from.toInt() to link.to.toInt()
        val text = when {
            from == index && link.kind == TimeLinkKind.DURING -> stringResource(R.string.time_during, time.events[to].label)
            from == index -> stringResource(R.string.time_led_to, time.events[to].label)
            to == index && link.kind == TimeLinkKind.LED_TO -> stringResource(R.string.time_after_cause, time.events[from].label)
            else -> return@forEach
        }
        Text(text, Modifier.padding(vertical = Spacing.small), style = MaterialTheme.typography.bodyMedium)
    }
}

@Composable
private fun Open(date: UnplacedDate, events: List<TimeEvent>, paginated: Boolean, onOpenSource: (Source) -> Unit) {
    Column(Modifier.padding(vertical = Spacing.small)) {
        Text(
            "${date.dates.joinToString(" · ")} — ${stringResource(date.why.reason)}",
            style = MaterialTheme.typography.titleSmall,
        )
        date.after?.let { Text(stringResource(R.string.time_relative_to, events[it.toInt()].label), style = MaterialTheme.typography.bodyMedium) }
        QuoteItem(date.quote, paginated, onOpenSource)
    }
}
