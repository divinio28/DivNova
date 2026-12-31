package org.divnova.feature.course

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.Response
import org.divnova.core.engine.Verdict
import org.divnova.core.engine.ffi.Clue
import org.divnova.core.engine.ffi.ExerciseContent
import org.divnova.core.engine.ffi.ExerciseItem
import org.divnova.core.engine.ffi.Source
import org.divnova.core.engine.isComplete
import org.divnova.core.engine.proof

private const val GAP = "\u2009______\u2009"

/** An exercise with its check button, then its correction quoted from the course. */
@Composable
internal fun ExerciseCard(
    exercise: ExerciseItem,
    book: AnswerBook,
    paginated: Boolean,
    onSource: (Source) -> Unit,
    canRetry: Boolean,
) {
    val response = book.response(exercise)
    val verdict = book.verdict(exercise)
    val answer = { value: Response -> book.answer(exercise, value) }
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.medium)) {
        when (val content = exercise.content) {
            is ExerciseContent.Choice -> ChoiceBody(content, response, verdict, answer)
            is ExerciseContent.TrueFalse -> TruthBody(content, response, verdict, answer)
            is ExerciseContent.FillBlanks -> BlanksBody(exercise.id, content, response, verdict, answer)
            is ExerciseContent.Matching -> MatchingBody(content, response, verdict, answer)
            is ExerciseContent.Recall -> RecallBody(content, response, verdict, answer) { book.check(exercise) }
        }
        if (verdict == null) {
            Button(onClick = { book.check(exercise) }, enabled = exercise.isComplete(response)) {
                Text(stringResource(R.string.exercise_check))
            }
        } else {
            Correction(exercise, response, verdict, paginated, onSource)
            if (canRetry && !verdict.correct) {
                OutlinedButton(onClick = { book.retry(exercise) }) { Text(stringResource(R.string.exercise_retry)) }
            }
        }
    }
}

@Composable
private fun Instruction(text: Int) {
    Text(
        stringResource(text),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
private fun ClueCard(clue: Clue, prefix: String = "") {
    Card(Modifier.fillMaxWidth()) {
        Text(
            prefix + clue.before + GAP + clue.after,
            Modifier.padding(Spacing.medium),
            style = MaterialTheme.typography.bodyLarge,
        )
    }
}

/** Row that can be picked. Once graded, the text says what was right: color alone would not. */
@Composable
private fun OptionRow(
    label: String,
    selected: Boolean,
    graded: Boolean,
    right: Boolean,
    tag: String,
    onPick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val border = when {
        graded && right -> BorderStroke(2.dp, colors.primary)
        graded && selected -> BorderStroke(2.dp, colors.error)
        selected -> BorderStroke(2.dp, colors.primary)
        else -> BorderStroke(1.dp, colors.outline)
    }
    OutlinedCard(border = border, modifier = Modifier.fillMaxWidth()) {
        Row(
            Modifier
                .fillMaxWidth()
                .heightIn(min = 52.dp)
                .testTag(tag)
                .selectable(selected = selected, enabled = !graded, role = Role.RadioButton, onClick = onPick)
                .padding(horizontal = Spacing.medium, vertical = Spacing.small),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            RadioButton(selected = selected, onClick = null, enabled = !graded)
            Column(Modifier.padding(start = Spacing.medium)) {
                Text(label, style = MaterialTheme.typography.bodyLarge)
                val note = when {
                    graded && right -> R.string.exercise_right_answer
                    graded && selected -> R.string.exercise_your_answer
                    else -> null
                }
                if (note != null) {
                    Text(
                        stringResource(note),
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.SemiBold,
                        color = if (right) colors.primary else colors.error,
                    )
                }
            }
        }
    }
}

@Composable
private fun ChoiceBody(
    content: ExerciseContent.Choice,
    response: Response?,
    verdict: Verdict?,
    onAnswer: (Response) -> Unit,
) {
    Instruction(R.string.exercise_choice)
    ClueCard(content.clue)
    Column(Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        content.options.forEachIndexed { i, option ->
            OptionRow(
                label = option.label,
                selected = response == Response.Option(i),
                graded = verdict != null,
                right = i == content.correct.toInt(),
                tag = "option-$i",
                onPick = { onAnswer(Response.Option(i)) },
            )
        }
    }
}

@Composable
private fun TruthBody(
    content: ExerciseContent.TrueFalse,
    response: Response?,
    verdict: Verdict?,
    onAnswer: (Response) -> Unit,
) {
    Text(
        stringResource(R.string.exercise_true_false, content.proposed.label),
        style = MaterialTheme.typography.titleMedium,
    )
    ClueCard(content.clue)
    Column(Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        listOf(true to R.string.exercise_true, false to R.string.exercise_false).forEachIndexed { i, (value, label) ->
            OptionRow(
                label = stringResource(label),
                selected = response == Response.Truth(value),
                graded = verdict != null,
                right = value == content.truth,
                tag = "option-$i",
                onPick = { onAnswer(Response.Truth(value)) },
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun BlanksBody(
    id: String,
    content: ExerciseContent.FillBlanks,
    response: Response?,
    verdict: Verdict?,
    onAnswer: (Response) -> Unit,
) {
    val chosen = (response as? Response.Pairs)?.chosen.orEmpty()
    var active by rememberSaveable(id) { mutableIntStateOf(0) }
    Instruction(R.string.exercise_blanks)
    Column(Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        content.clues.forEachIndexed { i, clue ->
            val word = chosen[i]?.let { content.bank[it] }
            val graded = verdict != null
            val right = chosen[i] == content.answers[i].toInt()
            val colors = MaterialTheme.colorScheme
            val border = when {
                graded -> BorderStroke(2.dp, if (right) colors.primary else colors.error)
                active == i -> BorderStroke(2.dp, colors.primary)
                else -> BorderStroke(1.dp, colors.outline)
            }
            OutlinedCard(border = border, modifier = Modifier.fillMaxWidth()) {
                Column(
                    Modifier
                        .fillMaxWidth()
                        .selectable(selected = active == i, enabled = !graded, onClick = { active = i })
                        .padding(Spacing.medium),
                ) {
                    Text(
                        clue.before + (word?.let { "[$it]" } ?: GAP) + clue.after,
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    if (graded && !right) {
                        Text(
                            stringResource(R.string.exercise_expected, content.bank[content.answers[i].toInt()]),
                            fontWeight = FontWeight.SemiBold,
                            color = colors.error,
                        )
                    }
                }
            }
        }
    }
    if (verdict == null) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
            content.bank.forEachIndexed { w, word ->
                FilterChip(
                    selected = w in chosen.values,
                    onClick = {
                        // A word serves once: placing it again moves it.
                        val next = chosen.filterValues { it != w } + (active to w)
                        onAnswer(Response.Pairs(next))
                        active = content.clues.indices.firstOrNull { it !in next } ?: active
                    },
                    label = { Text(word, style = MaterialTheme.typography.bodyMedium) },
                    modifier = Modifier.testTag("bank-$w"),
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun MatchingBody(
    content: ExerciseContent.Matching,
    response: Response?,
    verdict: Verdict?,
    onAnswer: (Response) -> Unit,
) {
    val chosen = (response as? Response.Pairs)?.chosen.orEmpty()
    fun letter(index: Int) = ('A' + index).toString()
    Instruction(R.string.exercise_matching)
    content.clues.forEachIndexed { i, clue -> ClueCard(clue, prefix = "${letter(i)}.  ") }
    content.terms.forEachIndexed { t, term ->
        Column {
            Text(term.label, style = MaterialTheme.typography.titleMedium)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
                content.clues.indices.forEach { c ->
                    FilterChip(
                        selected = chosen[t] == c,
                        enabled = verdict == null,
                        // Each definition serves once.
                        onClick = { onAnswer(Response.Pairs(chosen.filterValues { it != c } + (t to c))) },
                        label = { Text(letter(c), style = MaterialTheme.typography.bodyMedium) },
                        modifier = Modifier.testTag("match-$t-$c"),
                    )
                }
            }
            val right = content.answers[t].toInt()
            if (verdict != null && chosen[t] != right) {
                Text(
                    stringResource(R.string.exercise_expected, letter(right)),
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.error,
                )
            }
        }
    }
}

@Composable
private fun RecallBody(
    content: ExerciseContent.Recall,
    response: Response?,
    verdict: Verdict?,
    onAnswer: (Response) -> Unit,
    onDone: () -> Unit,
) {
    Instruction(R.string.exercise_recall)
    ClueCard(content.clue)
    val words = content.words.toInt()
    OutlinedTextField(
        value = (response as? Response.Written)?.text.orEmpty(),
        onValueChange = { onAnswer(Response.Written(it)) },
        modifier = Modifier.fillMaxWidth().testTag("recall"),
        enabled = verdict == null,
        singleLine = true,
        label = { Text(stringResource(R.string.exercise_recall_label)) },
        supportingText = { Text(pluralStringResource(R.plurals.exercise_recall_hint, words, words, content.firstLetter)) },
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done, autoCorrectEnabled = false),
        keyboardActions = KeyboardActions(onDone = { onDone() }),
    )
    if (verdict != null && (verdict.misspelt || !verdict.correct)) {
        Text(
            stringResource(if (verdict.misspelt) R.string.exercise_misspelt else R.string.exercise_expected, content.answer.label),
            fontWeight = FontWeight.SemiBold,
            color = if (verdict.misspelt) MaterialTheme.colorScheme.tertiary else MaterialTheme.colorScheme.error,
        )
    }
}

@Composable
private fun Correction(
    exercise: ExerciseItem,
    response: Response?,
    verdict: Verdict,
    paginated: Boolean,
    onSource: (Source) -> Unit,
) {
    val title = when {
        verdict.correct -> stringResource(R.string.exercise_correct)
        verdict.total > 1 -> stringResource(R.string.exercise_partial, verdict.right, verdict.total)
        else -> stringResource(R.string.exercise_wrong)
    }
    // Announced by screen readers as soon as it appears.
    SectionTitle(title, Modifier.semantics { liveRegion = LiveRegionMode.Polite })

    // A wrong choice is worth explaining: here is what the chosen notion really is.
    val mistaken = when (val c = exercise.content) {
        is ExerciseContent.Choice -> (response as? Response.Option)?.let { c.options.getOrNull(it.index) }
        is ExerciseContent.TrueFalse -> c.proposed.takeIf { !c.truth }
        else -> null
    }
    val showMistake = when (exercise.content) {
        is ExerciseContent.Choice -> !verdict.correct
        else -> true
    }
    Text(stringResource(R.string.exercise_proof), style = MaterialTheme.typography.bodyMedium)
    exercise.proof.forEach { QuoteItem(it.full, paginated, onSource) }
    mistaken?.definition?.takeIf { showMistake }?.let { definition ->
        Text(stringResource(R.string.exercise_confusion, mistaken?.label.orEmpty()), style = MaterialTheme.typography.bodyMedium)
        QuoteItem(definition, paginated, onSource)
    }
}
