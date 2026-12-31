package org.divnova.core.design

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp

/** Subject the learner gives to a course that fits none of the list. */
const val OTHER_SUBJECT = "other"

/** Names of the subjects of the engine, in the order to show them. */
val subjectNames: Map<String, Int> = linkedMapOf(
    "mathematics" to R.string.subject_mathematics,
    "physics-chemistry" to R.string.subject_physics_chemistry,
    "biology" to R.string.subject_biology,
    "computing" to R.string.subject_computing,
    "technology" to R.string.subject_technology,
    "agriculture" to R.string.subject_agriculture,
    "history" to R.string.subject_history,
    "geography" to R.string.subject_geography,
    "language" to R.string.subject_language,
    "literature" to R.string.subject_literature,
    "philosophy" to R.string.subject_philosophy,
    "economics" to R.string.subject_economics,
    "accounting" to R.string.subject_accounting,
    "law" to R.string.subject_law,
    "social-sciences" to R.string.subject_social_sciences,
    OTHER_SUBJECT to R.string.subject_other,
)

@StringRes
private fun nameOf(subject: String?): Int = subjectNames[subject] ?: R.string.subject_unknown

/**
 * Subject of a course and how sure it is. A tap shows why, and lets the learner
 * correct it. [onChoose] receives null to go back to the recognised subject.
 */
@Composable
fun SubjectChoice(
    subject: String?,
    chosen: Boolean,
    sure: Boolean,
    suggestions: List<String>,
    words: List<String>,
    onChoose: (String?) -> Unit,
) {
    var open by rememberSaveable { mutableStateOf(false) }
    val basis = when {
        chosen -> stringResource(R.string.subject_chosen)
        subject == null -> null
        sure -> stringResource(R.string.subject_sure)
        else -> stringResource(R.string.subject_likely)
    }
    TextButton(
        onClick = { open = true },
        modifier = Modifier.testTag("subject"),
        contentPadding = PaddingValues(horizontal = Spacing.small),
    ) {
        Text(listOfNotNull(stringResource(nameOf(subject)), basis).joinToString(" · "))
    }
    if (!open) return

    fun choose(value: String?) {
        onChoose(value)
        open = false
    }
    AlertDialog(
        onDismissRequest = { open = false },
        title = { Text(stringResource(R.string.subject_title)) },
        text = {
            LazyColumn(Modifier.heightIn(max = 420.dp).selectableGroup().testTag("subject-list")) {
                item {
                    val why = when {
                        words.isEmpty() -> stringResource(R.string.subject_no_word)
                        subject == null -> stringResource(R.string.subject_doubt, words.joinToString())
                        else -> stringResource(R.string.subject_words, words.joinToString())
                    }
                    Text(why, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                val first = suggestions.filter { it in subjectNames }
                if (first.isNotEmpty()) {
                    item { SectionTitle(stringResource(R.string.subject_suggestions)) }
                    items(first) { Option(it, it == subject) { choose(it) } }
                    item { SectionTitle(stringResource(R.string.subject_all)) }
                }
                items(subjectNames.keys.filter { it !in first }) { Option(it, it == subject) { choose(it) } }
            }
        },
        confirmButton = {
            if (chosen) {
                TextButton(onClick = { choose(null) }) { Text(stringResource(R.string.subject_automatic)) }
            }
        },
        dismissButton = { TextButton(onClick = { open = false }) { Text(stringResource(R.string.cancel)) } },
    )
}

@Composable
private fun Option(subject: String, selected: Boolean, onSelect: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .testTag("subject-$subject")
            .selectable(selected, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null)
        Text(stringResource(nameOf(subject)), Modifier.padding(start = Spacing.small))
    }
}
