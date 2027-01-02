package org.divnova.feature.course

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.ExperimentalNote
import org.divnova.core.design.QuoteCard
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.SheetCheck
import org.divnova.core.engine.ffi.SheetText
import org.divnova.core.engine.ffi.Source

/** Exercises and solutions written in the document: the list, then one exercise. */
@Composable
fun SheetScreen(viewModel: SheetViewModel, onBack: () -> Unit, onOpenSource: (Source) -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val sheet = (state as? Load.Ready)?.value
    val inside = sheet?.at != null
    val leave = if (sheet?.variant != null) viewModel::original else viewModel::list
    BackHandler(enabled = inside, onBack = leave)
    Scaffold(topBar = { DivTopBar(stringResource(R.string.sheet_title), if (inside) leave else onBack) }) { padding ->
        LoadContent(state, padding, viewModel::load) { ready ->
            val work = ready.current
            val variant = ready.variant
            when {
                work == null -> Exercises(ready, padding, viewModel::open)
                variant != null -> Variant(ready, work, variant, padding, viewModel, onOpenSource)
                else -> Exercise(ready, work, padding, viewModel, onOpenSource)
            }
        }
    }
}

@Composable
private fun Exercises(sheet: Sheet, padding: PaddingValues, onOpen: (Int) -> Unit) {
    LazyColumn(Modifier.padding(padding).testTag("sheet-list")) {
        item {
            Column(Modifier.padding(Spacing.medium), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                Text(stringResource(R.string.sheet_intro))
                ExperimentalNote()
                val solved = sheet.works.count { it.exercise.solution != null }
                Text(pluralStringResource(R.plurals.sheet_solutions, solved, solved, sheet.works.size))
            }
        }
        itemsIndexed(sheet.works) { i, work ->
            val section = work.exercise.section
            if (section != null && section != sheet.works.getOrNull(i - 1)?.exercise?.section) {
                Text(section, Modifier.padding(Spacing.medium), style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.primary)
            }
            ListItem(
                overlineContent = { Text(work.exercise.label) },
                headlineContent = { Text(work.exercise.statement.text, maxLines = 2, overflow = TextOverflow.Ellipsis) },
                supportingContent = {
                    val status = when {
                        work.exercise.solution == null -> R.string.sheet_no_solution
                        work.right == null -> R.string.sheet_to_do
                        work.right -> R.string.sheet_done
                        else -> R.string.sheet_again
                    }
                    Text(stringResource(status))
                },
                modifier = Modifier.testTag("sheet-$i").clickable { onOpen(i) },
            )
            HorizontalDivider()
        }
    }
}

/** Exact text of the document, with a way to its page. */
@Composable
private fun Original(text: SheetText, title: String?, paginated: Boolean, onOpenSource: (Source) -> Unit) {
    val source = text.sources.first()
    QuoteCard(
        text = text.text,
        sourceLabel = if (paginated) stringResource(R.string.source_page, source.page.toInt()) else stringResource(R.string.source_document),
        onShowSource = { onOpenSource(source) },
    ) { if (title != null) SectionTitle(title) }
}

@Composable
private fun Exercise(sheet: Sheet, work: SheetWork, padding: PaddingValues, viewModel: SheetViewModel, onOpenSource: (Source) -> Unit) {
    val exercise = work.exercise
    val list = rememberLazyListState()
    LaunchedEffect(exercise.activity.exercise) { list.scrollToItem(0) }
    LazyColumn(
        state = list,
        modifier = Modifier.padding(padding).imePadding().testTag("sheet-exercise"),
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        item(key = "place") {
            val position = (sheet.at ?: 0) + 1
            Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                LinearProgressIndicator(progress = { position.toFloat() / sheet.works.size }, modifier = Modifier.fillMaxWidth())
                Text(stringResource(R.string.practice_position, position, sheet.works.size), style = MaterialTheme.typography.labelLarge)
            }
        }
        exercise.context?.let { context -> item(key = "context") { Original(context, stringResource(R.string.sheet_context), sheet.paginated, onOpenSource) } }
        item(key = "statement") { Original(exercise.statement, exercise.label, sheet.paginated, onOpenSource) }
        if (exercise.doubtful) {
            item(key = "doubt") { Text(stringResource(R.string.sheet_doubtful), color = MaterialTheme.colorScheme.tertiary) }
        }
        item(key = "answer") { AnswerField(work, viewModel) }
        if (!work.revealed) {
            item(key = "reveal") {
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                    Button(viewModel::reveal, Modifier.testTag("sheet-reveal"), enabled = work.answered) { Text(stringResource(R.string.exercise_check)) }
                    OutlinedButton(viewModel::reveal, Modifier.testTag("sheet-give-up")) { Text(stringResource(R.string.sheet_show_solution)) }
                }
            }
        } else {
            item(key = "solution") { Solution(sheet, work, viewModel, onOpenSource) }
            if (exercise.variants) {
                item(key = "vary") { OutlinedButton(viewModel::vary, Modifier.testTag("sheet-vary")) { Text(stringResource(R.string.sheet_vary)) } }
            }
            item(key = "next") { Button(viewModel::next, Modifier.testTag("sheet-next")) { Text(stringResource(R.string.lesson_next)) } }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun AnswerField(work: SheetWork, viewModel: SheetViewModel) {
    val options = when (val check = work.exercise.check) {
        is SheetCheck.Choice -> check.options
        is SheetCheck.TrueFalse -> listOf(stringResource(R.string.exercise_true), stringResource(R.string.exercise_false))
        else -> null
    }
    if (options == null) {
        OutlinedTextField(
            value = work.typed,
            onValueChange = viewModel::type,
            modifier = Modifier.fillMaxWidth().testTag("sheet-answer"),
            label = { Text(stringResource(R.string.exercise_recall_label)) },
            readOnly = work.revealed,
            minLines = if (work.exercise.check is SheetCheck.Compare) 3 else 1,
        )
        return
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
        options.forEachIndexed { i, option ->
            FilterChip(
                selected = work.choice == i,
                onClick = { viewModel.choose(i) },
                label = { Text(option) },
                modifier = Modifier.testTag("sheet-option-$i"),
            )
        }
    }
}

@Composable
private fun Solution(sheet: Sheet, work: SheetWork, viewModel: SheetViewModel, onOpenSource: (Source) -> Unit) {
    val focus = LocalFocusManager.current
    // The keyboard would hide the solution.
    LaunchedEffect(work.exercise.activity.exercise) { focus.clearFocus() }
    Column(
        Modifier.semantics { liveRegion = LiveRegionMode.Polite }.testTag("sheet-solution"),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        val solution = work.exercise.solution
        if (solution == null) {
            Text(stringResource(R.string.sheet_no_solution_text))
            return@Column
        }
        when (work.verdict) {
            true -> Text(stringResource(R.string.exercise_correct), style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.primary)
            false -> Text(stringResource(R.string.sheet_marked_again), style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.error)
            null -> Text(stringResource(R.string.sheet_compare), style = MaterialTheme.typography.titleMedium)
        }
        Original(solution, stringResource(R.string.sheet_solution), sheet.paginated, onOpenSource)
        if (work.verdict == null) {
            Button({ viewModel.decide(true) }, Modifier.fillMaxWidth().testTag("sheet-right")) { Text(stringResource(R.string.sheet_i_was_right)) }
            OutlinedButton({ viewModel.decide(false) }, Modifier.fillMaxWidth().testTag("sheet-wrong")) { Text(stringResource(R.string.sheet_i_was_wrong)) }
        }
    }
}

/** Made by DivNova: never shown as a quotation of the document. */
@Composable
private fun Variant(
    sheet: Sheet,
    work: SheetWork,
    made: VariantWork,
    padding: PaddingValues,
    viewModel: SheetViewModel,
    onOpenSource: (Source) -> Unit,
) {
    val variant = made.variant
    val focus = LocalFocusManager.current
    val list = rememberLazyListState()
    LaunchedEffect(variant.activity.exercise) { list.scrollToItem(0) }
    LaunchedEffect(made.revealed) { if (made.revealed) focus.clearFocus() }
    LazyColumn(
        state = list,
        modifier = Modifier.padding(padding).imePadding().testTag("sheet-variant"),
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        item(key = "origin") {
            Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                SectionTitle(stringResource(R.string.sheet_variant_title))
                Text(stringResource(R.string.sheet_variant_origin, work.exercise.label), style = MaterialTheme.typography.bodyMedium)
                val source = work.exercise.statement.sources.first()
                TextButton({ onOpenSource(source) }) {
                    Text(if (sheet.paginated) stringResource(R.string.source_page, source.page.toInt()) else stringResource(R.string.source_document))
                }
            }
        }
        if (variant.context.isNotEmpty()) item(key = "context") { Text(variant.context) }
        item(key = "statement") { Text(variant.statement, Modifier.testTag("variant-statement"), style = MaterialTheme.typography.titleMedium) }
        item(key = "answer") {
            OutlinedTextField(
                value = made.typed,
                onValueChange = viewModel::typeVariant,
                modifier = Modifier.fillMaxWidth().testTag("variant-answer"),
                label = { Text(stringResource(R.string.sheet_variant_result)) },
                readOnly = made.revealed,
                singleLine = true,
            )
        }
        if (!made.revealed) {
            item(key = "reveal") {
                Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
                    Button(viewModel::revealVariant, Modifier.testTag("variant-reveal"), enabled = made.typed.isNotBlank()) {
                        Text(stringResource(R.string.exercise_check))
                    }
                    OutlinedButton(viewModel::revealVariant, Modifier.testTag("variant-give-up")) { Text(stringResource(R.string.sheet_show_solution)) }
                }
            }
        } else {
            item(key = "solution") { VariantSolution(made, viewModel) }
            item(key = "again") { Button(viewModel::vary, Modifier.testTag("variant-again")) { Text(stringResource(R.string.sheet_vary)) } }
            item(key = "original") {
                OutlinedButton(viewModel::original, Modifier.testTag("variant-original")) { Text(stringResource(R.string.sheet_variant_back)) }
            }
        }
    }
}

@Composable
private fun VariantSolution(made: VariantWork, viewModel: SheetViewModel) {
    Column(
        Modifier.semantics { liveRegion = LiveRegionMode.Polite }.testTag("variant-solution"),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        when (made.verdict) {
            true -> Text(stringResource(R.string.exercise_correct), style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.primary)
            false -> Text(stringResource(R.string.sheet_marked_again), style = MaterialTheme.typography.titleLarge, color = MaterialTheme.colorScheme.error)
            null -> Text(stringResource(R.string.sheet_compare), style = MaterialTheme.typography.titleMedium)
        }
        if (made.verdict == false) made.mistake?.let { Text(it) }
        SectionTitle(stringResource(R.string.sheet_variant_solution))
        Text(made.variant.solution)
        Text(stringResource(R.string.sheet_variant_answer, made.variant.answer), style = MaterialTheme.typography.titleMedium)
        if (made.verdict == null) {
            Button({ viewModel.decideVariant(true) }, Modifier.fillMaxWidth().testTag("variant-right")) { Text(stringResource(R.string.sheet_i_was_right)) }
            OutlinedButton({ viewModel.decideVariant(false) }, Modifier.fillMaxWidth().testTag("variant-wrong")) {
                Text(stringResource(R.string.sheet_i_was_wrong))
            }
        }
    }
}
