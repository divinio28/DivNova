package org.divnova.feature.math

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
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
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
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.ExperimentalNote
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.design.levelNames
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.MathExercise
import org.divnova.core.engine.ffi.MathPart
import org.divnova.core.engine.ffi.MathSkill
import org.divnova.core.engine.ffi.MathVerdict
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.StepReason

private val StepReason?.text: Int
    get() = when (this) {
        StepReason.DIAGNOSTIC -> R.string.math_reason_diagnostic
        StepReason.MISTAKE -> R.string.math_reason_mistake
        StepReason.REVIEW -> R.string.math_reason_review
        StepReason.NEW -> R.string.math_reason_new
        StepReason.DEEPEN -> R.string.math_reason_deepen
        null -> R.string.math_reason_similar
    }

/** Calculation: the skills and their levels, then exercises one after the other. */
@Composable
fun MathScreen(viewModel: MathViewModel, onBack: () -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val french = LocalConfiguration.current.locales[0].language == "fr"
    val language = if (french) CourseLanguage.FRENCH else CourseLanguage.ENGLISH
    val inside = state != MathState.Home
    BackHandler(enabled = inside, onBack = viewModel::leave)
    Scaffold(
        topBar = { DivTopBar(stringResource(R.string.math_title), if (inside) viewModel::leave else onBack) },
    ) { padding ->
        when (val current = state) {
            MathState.Home -> {
                val skills by remember(language) { viewModel.skills(language) }.collectAsStateWithLifecycle(emptyList())
                Skills(skills, padding) { skill, mode -> viewModel.start(skill, mode, language) }
            }
            MathState.Loading -> Unit
            MathState.Failed -> Message(
                stringResource(R.string.math_title), stringResource(R.string.math_failed), Modifier.padding(padding),
            ) { Button(onClick = viewModel::leave) { Text(stringResource(R.string.back)) } }
            is MathState.Working -> Work(current.work, viewModel, padding)
            is MathState.Finished -> Message(
                stringResource(R.string.practice_score, current.right, current.total),
                stringResource(R.string.math_intro),
                Modifier.padding(padding).testTag("math-results"),
            ) { Button(onClick = viewModel::leave) { Text(stringResource(R.string.lesson_finish)) } }
        }
    }
}

@Composable
private fun Skills(skills: List<MathSkill>, padding: PaddingValues, onStart: (String?, SessionMode) -> Unit) {
    LazyColumn(
        modifier = Modifier.padding(padding).testTag("math-skills"),
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.small),
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
                Text(stringResource(R.string.math_intro))
                ExperimentalNote()
                Button({ onStart(null, SessionMode.ADAPTIVE) }, Modifier.fillMaxWidth().testTag("math-session")) {
                    Text(stringResource(R.string.session_adaptive))
                }
                OutlinedButton({ onStart(null, SessionMode.DIAGNOSTIC) }, Modifier.fillMaxWidth().testTag("math-diagnostic")) {
                    Text(stringResource(R.string.session_diagnostic))
                }
                Text(stringResource(R.string.math_session_text), style = MaterialTheme.typography.bodyMedium)
            }
        }
        skills.groupBy { it.family }.forEach { (family, group) ->
            item(key = family) { SectionTitle(family) }
            items(group, key = { it.id }) { skill ->
                ListItem(
                    headlineContent = { Text(skill.name) },
                    supportingContent = {
                        Column {
                            Text(stringResource(levelNames[skill.level.ordinal]))
                            val total = (skill.right + skill.wrong).toInt()
                            if (total > 0) Text(stringResource(R.string.progress_answers, skill.right.toInt(), total))
                        }
                    },
                    modifier = Modifier.testTag("skill-${skill.id}").clickable { onStart(skill.id, SessionMode.ADAPTIVE) },
                )
                HorizontalDivider()
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Work(work: MathWork, viewModel: MathViewModel, padding: PaddingValues) {
    val list = rememberLazyListState()
    LaunchedEffect(work.exercise.id, work.reading) { list.scrollToItem(0) }
    LazyColumn(
        state = list,
        modifier = Modifier.padding(padding).imePadding().testTag("math-exercise"),
        contentPadding = PaddingValues(Spacing.medium),
        verticalArrangement = Arrangement.spacedBy(Spacing.medium),
    ) {
        item(key = "header") { Header(work) }
        val example = work.example
        if (work.reading && example != null) {
            item(key = "example") { Example(example) }
            item(key = "ready") {
                Button(viewModel::startExercise, Modifier.fillMaxWidth()) { Text(stringResource(R.string.math_example_ready)) }
            }
            return@LazyColumn
        }
        work.exercise.context?.let { item(key = "context") { Text(it, style = MaterialTheme.typography.bodyLarge) } }
        val shown = if (work.complete) work.parts.size else work.current + 1
        items(shown, key = { "part-$it" }) { index ->
            Question(work.exercise, index, work.parts[index], viewModel)
        }
        if (work.complete) {
            item(key = "end") {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.medium)) {
                    Button(viewModel::next) { Text(stringResource(R.string.lesson_next)) }
                    OutlinedButton(viewModel::similar) { Text(stringResource(R.string.math_similar)) }
                }
            }
        }
    }
}

@Composable
private fun Header(work: MathWork) {
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        LinearProgressIndicator(
            progress = { work.position.toFloat() / work.length.toFloat() },
            modifier = Modifier.fillMaxWidth(),
        )
        Text(
            stringResource(R.string.practice_position, work.position, work.length),
            style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Text(
            stringResource(R.string.math_difficulty, work.exercise.skillName, work.exercise.difficulty.toInt()),
            style = MaterialTheme.typography.titleMedium,
        )
        // Once the example is read, "first an example" would be out of date.
        if (work.reading || work.example == null) {
            Text(stringResource(work.reason.text), style = MaterialTheme.typography.bodyMedium)
        }
    }
}

@Composable
private fun Example(example: MathExercise) {
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
        SectionTitle(stringResource(R.string.math_example))
        example.context?.let { Text(it) }
        example.parts.forEach { part ->
            Statement(part)
            Solution(part)
        }
    }
}

@Composable
private fun Statement(part: MathPart) {
    Text(part.question, style = MaterialTheme.typography.titleMedium)
    part.formula?.let { MathText(it, style = MaterialTheme.typography.headlineSmall) }
}

@Composable
private fun Solution(part: MathPart) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
    ) {
        Column(Modifier.padding(Spacing.medium), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
            Text(stringResource(R.string.math_steps), style = MaterialTheme.typography.labelLarge)
            part.steps.forEach { step ->
                Text(step.rule, style = MaterialTheme.typography.bodyMedium)
                if (step.work.isNotEmpty()) MathText(step.work, style = MaterialTheme.typography.titleMedium)
            }
            val answer = listOfNotNull(part.solution, part.unit).joinToString(" ")
            MathText(stringResource(R.string.math_result, answer), style = MaterialTheme.typography.titleMedium)
        }
    }
}

@Composable
private fun Question(exercise: MathExercise, index: Int, state: PartWork, viewModel: MathViewModel) {
    val part = exercise.parts[index]
    val focus = LocalFocusManager.current
    // The keyboard would hide the correction.
    LaunchedEffect(state.verdict) { if (state.verdict != null) focus.clearFocus() }
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
        if (exercise.parts.size > 1) {
            Text(
                stringResource(R.string.math_question, index + 1, exercise.parts.size),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.primary,
            )
        }
        Statement(part)
        if (!state.done) AnswerField(exercise, index, part, state, viewModel)
        if (state.hint && !state.done) Text(part.hint, style = MaterialTheme.typography.bodyMedium)
        state.verdict?.let { Correction(it) }
        if (state.done) {
            Solution(part)
        } else {
            Actions(index, state, viewModel)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun AnswerField(exercise: MathExercise, index: Int, part: MathPart, state: PartWork, viewModel: MathViewModel) {
    OutlinedTextField(
        value = state.typed,
        onValueChange = { viewModel.type(index, it) },
        modifier = Modifier.fillMaxWidth().testTag("math-answer"),
        label = { Text(stringResource(R.string.math_answer)) },
        supportingText = { Text(stringResource(R.string.math_answer_hint)) },
        suffix = part.unit?.let { { Text(it) } },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { viewModel.check(index) }),
    )
    // Number keyboards often have neither.
    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
        val minus = stringResource(R.string.math_minus)
        val bar = stringResource(R.string.math_fraction)
        AssistChip(
            onClick = { viewModel.type(index, if (state.typed.startsWith("−")) state.typed.drop(1) else "−${state.typed}") },
            label = { Text("−") },
            modifier = Modifier.semantics { contentDescription = minus },
        )
        AssistChip(
            onClick = { viewModel.type(index, "${state.typed}/") },
            label = { Text("a/b") },
            modifier = Modifier.semantics { contentDescription = bar },
        )
        if (exercise.specialAnswers) {
            val none = stringResource(R.string.math_no_solution)
            val every = stringResource(R.string.math_every_number)
            AssistChip(onClick = { viewModel.check(index, "none") }, label = { Text(none) })
            AssistChip(onClick = { viewModel.check(index, "all") }, label = { Text(every) })
        }
    }
}

@Composable
private fun Correction(verdict: MathVerdict) {
    val (title, message) = when (verdict) {
        MathVerdict.Right -> R.string.math_right to null
        is MathVerdict.Almost -> R.string.math_almost to verdict.message
        is MathVerdict.Wrong -> R.string.math_wrong to verdict.message
        is MathVerdict.Unreadable -> R.string.math_unreadable to verdict.message
    }
    val color = if (verdict is MathVerdict.Wrong) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.primary
    val view = remember { BringIntoViewRequester() }
    LaunchedEffect(verdict) { view.bringIntoView() }
    Column(Modifier.bringIntoViewRequester(view).semantics { liveRegion = LiveRegionMode.Polite }.testTag("math-verdict")) {
        Text(stringResource(title), style = MaterialTheme.typography.titleMedium, color = color)
        if (message != null) Text(message, style = MaterialTheme.typography.bodyLarge)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Actions(index: Int, state: PartWork, viewModel: MathViewModel) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
        if (state.verdict is MathVerdict.Wrong) {
            Button({ viewModel.type(index, "") }) { Text(stringResource(R.string.math_retry)) }
        } else {
            Button({ viewModel.check(index) }, enabled = state.typed.isNotBlank()) { Text(stringResource(R.string.math_check)) }
        }
        if (!state.hint) TextButton({ viewModel.hint(index) }) { Text(stringResource(R.string.math_show_hint)) }
        TextButton({ viewModel.showSolution(index) }) { Text(stringResource(R.string.math_show_solution)) }
    }
}
