package org.divnova.feature.diagram

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.IconAction
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.DiagramLink
import org.divnova.core.engine.ffi.DiagramLinkKind
import org.divnova.core.engine.ffi.DiagramTarget
import org.divnova.core.engine.ffi.DiagramTask
import org.divnova.core.engine.linksInstances

private val DiagramTask.title: Int
    get() = when (this) {
        DiagramTask.FIND_MISTAKE -> R.string.diagram_find
        DiagramTask.COMPLETE -> R.string.diagram_complete
        DiagramTask.BUILD -> R.string.diagram_build
    }

private val DiagramTask.instruction: Int
    get() = when (this) {
        DiagramTask.FIND_MISTAKE -> R.string.diagram_find_text
        DiagramTask.COMPLETE -> R.string.diagram_complete_text
        DiagramTask.BUILD -> R.string.diagram_build_text
    }

/** Exercises about class diagrams: choice of an exercise, then the exercise itself. */
@Composable
fun DiagramScreen(viewModel: DiagramViewModel, onBack: () -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val chosen by viewModel.language.collectAsStateWithLifecycle()
    val interfaceIsFrench = LocalConfiguration.current.locales[0].language == "fr"
    val language = chosen ?: if (interfaceIsFrench) CourseLanguage.FRENCH else CourseLanguage.ENGLISH
    val inside = state != DiagramState.Choosing
    BackHandler(enabled = inside, onBack = viewModel::leave)

    Scaffold(
        topBar = { DivTopBar(stringResource(R.string.diagram_title), if (inside) viewModel::leave else onBack) },
    ) { padding ->
        val modifier = Modifier.padding(padding)
        when (val current = state) {
            DiagramState.Choosing -> Choice(language, viewModel::chooseLanguage, { viewModel.start(it, language) }, modifier)
            DiagramState.Loading -> Message(
                stringResource(R.string.diagram_title),
                stringResource(R.string.diagram_loading),
                modifier,
                loading = true,
            )
            DiagramState.Failed -> Message(
                stringResource(R.string.diagram_title),
                stringResource(R.string.diagram_failed),
                modifier,
            ) { Button(onClick = viewModel::leave) { Text(stringResource(R.string.back)) } }
            is DiagramState.Working -> Work(current.work, viewModel, language, modifier)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Choice(
    language: CourseLanguage,
    onLanguage: (CourseLanguage) -> Unit,
    onStart: (DiagramTask) -> Unit,
    modifier: Modifier,
) {
    Column(
        modifier.verticalScroll(rememberScrollState()).padding(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        Text(stringResource(R.string.diagram_origin), style = MaterialTheme.typography.bodyMedium)
        SectionTitle(stringResource(R.string.diagram_language))
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
            // Each language is written in itself, so that it can be found again.
            for ((value, label) in listOf(CourseLanguage.FRENCH to "Français", CourseLanguage.ENGLISH to "English")) {
                FilterChip(selected = language == value, onClick = { onLanguage(value) }, label = { Text(label) })
            }
        }
        SectionTitle(stringResource(R.string.diagram_classes))
        for (task in DiagramTask.entries) {
            Card(Modifier.fillMaxWidth().testTag("diagram-task-${task.name}").clickable { onStart(task) }) {
                Column(Modifier.padding(Spacing.medium)) {
                    Text(stringResource(task.title), style = MaterialTheme.typography.titleMedium)
                    Text(
                        stringResource(task.instruction),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }
    }
}

@Composable
private fun Work(work: DiagramWork, viewModel: DiagramViewModel, language: CourseLanguage, modifier: Modifier) {
    // A new exercise starts from the top, with nothing left from the previous one.
    key(work.topic, work.task, work.statement) {
        var reading by rememberSaveable { mutableStateOf(true) }
        Column(
            modifier.testTag("diagram-page").verticalScroll(rememberScrollState()).padding(Spacing.medium),
            verticalArrangement = Arrangement.spacedBy(Spacing.medium),
        ) {
            Text(work.topic, style = MaterialTheme.typography.headlineSmall)
            Text(
                stringResource(work.task.instruction),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(Spacing.medium), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                    if (reading) work.statement.forEach { Text("• $it", style = MaterialTheme.typography.bodyMedium) }
                    TextButton(onClick = { reading = !reading }) {
                        Text(stringResource(if (reading) R.string.diagram_hide_text else R.string.diagram_show_text))
                    }
                }
            }
            val touchable = work.task == DiagramTask.FIND_MISTAKE && work.verdict == null
            DiagramView(work.shown, work.classNames, work.target.takeIf { touchable }, if (touchable) viewModel::pick else null)
            if (work.verdict == null) {
                when (work.task) {
                    DiagramTask.FIND_MISTAKE -> Targets(work, viewModel::pick)
                    DiagramTask.COMPLETE -> Holes(work, viewModel::choose)
                    DiagramTask.BUILD -> Links(work, viewModel::add, viewModel::remove)
                }
                Button(onClick = viewModel::check, enabled = work.complete, modifier = Modifier.testTag("diagram-check")) {
                    Text(stringResource(R.string.exercise_check))
                }
            } else {
                Correction(work, viewModel, language)
            }
        }
    }
}

/** The same elements as on the drawing, for a precise choice or a screen reader. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Targets(work: DiagramWork, onPick: (DiagramTarget) -> Unit) {
    val classes = work.classNames.mapIndexed { i, name -> DiagramTarget.Class(i.toUInt()) to name }
    val links = work.linkNames.mapIndexed { i, name -> DiagramTarget.Link(i.toUInt()) to name }
    Text(stringResource(R.string.diagram_pick), style = MaterialTheme.typography.bodyMedium)
    for ((title, elements) in listOf(R.string.diagram_class_list to classes, R.string.diagram_link_list to links)) {
        SectionTitle(stringResource(title))
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
            elements.forEachIndexed { i, (target, name) ->
                FilterChip(
                    selected = work.target == target,
                    onClick = { onPick(target) },
                    label = { Text(name) },
                    modifier = Modifier.testTag(if (target is DiagramTarget.Class) "diagram-class-$i" else "diagram-link-$i"),
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Chips(options: List<String>, selected: Int?, tag: String, onPick: (Int) -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
        options.forEachIndexed { i, option ->
            FilterChip(
                selected = selected == i,
                onClick = { onPick(i) },
                label = { Text(option) },
                modifier = Modifier.testTag("$tag-$i"),
            )
        }
    }
}

@Composable
private fun Holes(work: DiagramWork, onChoose: (Int, Int) -> Unit) {
    work.holes.forEachIndexed { k, hole ->
        Text("?${k + 1}  ${hole.question}", style = MaterialTheme.typography.titleMedium)
        Chips(hole.options, work.choices[k], "diagram-hole-$k") { onChoose(k, it) }
    }
}

private val DiagramLinkKind.direction: Int
    get() = when (this) {
        DiagramLinkKind.ASSOCIATION -> R.string.diagram_direction_association
        DiagramLinkKind.AGGREGATION, DiagramLinkKind.COMPOSITION -> R.string.diagram_direction_whole
        DiagramLinkKind.INHERITANCE -> R.string.diagram_direction_parent
        DiagramLinkKind.REALIZATION -> R.string.diagram_direction_interface
        DiagramLinkKind.DEPENDENCY -> R.string.diagram_direction_user
    }

private fun DiagramLink.describe(work: DiagramWork): String {
    fun end(index: UInt, number: UInt?) =
        work.classNames[index.toInt()] + number?.let { " (${work.numbers[it.toInt()]})" }.orEmpty()
    return "${work.kindNames[kind.ordinal]} · ${end(from, fromNumber)} → ${end(to, toNumber)}"
}

/** Links already added, and the four choices that make a new one. */
@Composable
private fun Links(work: DiagramWork, onAdd: (DiagramLink) -> Unit, onRemove: (Int) -> Unit) {
    var kind by rememberSaveable { mutableIntStateOf(0) }
    var from by rememberSaveable { mutableStateOf<Int?>(null) }
    var to by rememberSaveable { mutableStateOf<Int?>(null) }
    var fromNumber by rememberSaveable { mutableStateOf<Int?>(null) }
    var toNumber by rememberSaveable { mutableStateOf<Int?>(null) }
    val linkKind = DiagramLinkKind.entries[kind]

    if (work.links.isNotEmpty()) SectionTitle(stringResource(R.string.diagram_your_links))
    work.links.forEachIndexed { i, link ->
        val text = link.describe(work)
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(text, Modifier.weight(1f).testTag("diagram-added-$i"), style = MaterialTheme.typography.bodyMedium)
            IconAction(R.drawable.ic_delete, stringResource(R.string.diagram_remove, text), { onRemove(i) })
        }
    }

    SectionTitle(stringResource(R.string.diagram_new_link))
    Chips(work.kindNames, kind, "diagram-kind") { kind = it }
    Text(
        stringResource(linkKind.direction),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    Text(stringResource(R.string.diagram_from), style = MaterialTheme.typography.titleMedium)
    Chips(work.classNames, from, "diagram-from") { from = it }
    val start = from
    val end = to
    if (linkKind.linksInstances && start != null) {
        Text(stringResource(R.string.diagram_number_near, work.classNames[start]), style = MaterialTheme.typography.bodyMedium)
        Chips(work.numbers, fromNumber, "diagram-from-number") { fromNumber = it }
    }
    Text(stringResource(R.string.diagram_to), style = MaterialTheme.typography.titleMedium)
    Chips(work.classNames, to, "diagram-to") { to = it }
    if (linkKind.linksInstances && end != null) {
        Text(stringResource(R.string.diagram_number_near, work.classNames[end]), style = MaterialTheme.typography.bodyMedium)
        Chips(work.numbers, toNumber, "diagram-to-number") { toNumber = it }
    }
    work.refusal?.let {
        Text(
            it,
            Modifier.testTag("diagram-refusal").semantics { liveRegion = LiveRegionMode.Polite },
            color = MaterialTheme.colorScheme.error,
        )
    }
    val numbered = !linkKind.linksInstances || (fromNumber != null && toNumber != null)
    OutlinedButton(
        onClick = {
            if (start != null && end != null) {
                val counted = linkKind.linksInstances
                onAdd(
                    DiagramLink(
                        kind = linkKind,
                        from = start.toUInt(),
                        to = end.toUInt(),
                        fromNumber = fromNumber?.takeIf { counted }?.toUInt(),
                        toNumber = toNumber?.takeIf { counted }?.toUInt(),
                    ),
                )
            }
        },
        enabled = start != null && end != null && numbered,
        modifier = Modifier.testTag("diagram-add"),
    ) { Text(stringResource(R.string.diagram_add)) }
}

@Composable
private fun Correction(work: DiagramWork, viewModel: DiagramViewModel, language: CourseLanguage) {
    val verdict = work.verdict ?: return
    Column(
        Modifier.testTag("diagram-verdict").semantics { liveRegion = LiveRegionMode.Polite },
        verticalArrangement = Arrangement.spacedBy(Spacing.small),
    ) {
        SectionTitle(stringResource(if (verdict.correct) R.string.exercise_correct else R.string.exercise_wrong))
        verdict.explanations.forEach { Text("• $it") }
        if (!verdict.correct || work.task == DiagramTask.FIND_MISTAKE) {
            Text(
                stringResource(if (work.showSolution) R.string.diagram_right_shown else R.string.diagram_red_shown),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            // In "complete", the correction is already drawn on the right diagram.
            if (work.task != DiagramTask.COMPLETE) {
                OutlinedButton(onClick = viewModel::toggleSolution, modifier = Modifier.testTag("diagram-solution")) {
                    Text(stringResource(if (work.showSolution) R.string.diagram_see_mistakes else R.string.diagram_see_right))
                }
            }
        }
        Button(onClick = { viewModel.start(work.task, language) }, modifier = Modifier.testTag("diagram-next")) {
            Text(stringResource(R.string.diagram_next))
        }
    }
}
