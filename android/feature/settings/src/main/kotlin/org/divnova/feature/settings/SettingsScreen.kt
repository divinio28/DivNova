package org.divnova.feature.settings

import androidx.appcompat.app.AppCompatDelegate
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.core.os.LocaleListCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.data.ThemeChoice
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing

@Composable
fun SettingsScreen(viewModel: SettingsViewModel, onBack: () -> Unit) {
    val settings by viewModel.settings.collectAsStateWithLifecycle()
    val trial by viewModel.trial.collectAsStateWithLifecycle()
    Scaffold(topBar = { DivTopBar(stringResource(R.string.settings_title), onBack) }) { padding ->
        Column(
            Modifier.padding(padding).imePadding().verticalScroll(rememberScrollState()).padding(Spacing.medium),
            verticalArrangement = Arrangement.spacedBy(Spacing.small),
        ) {
            Choices(
                title = stringResource(R.string.settings_theme),
                options = listOf(
                    ThemeChoice.SYSTEM to stringResource(R.string.choice_system),
                    ThemeChoice.LIGHT to stringResource(R.string.theme_light),
                    ThemeChoice.DARK to stringResource(R.string.theme_dark),
                ),
                selected = settings.theme,
                onSelect = viewModel::setTheme,
            )
            // Android keeps the language and restarts the screen when it changes.
            Choices(
                title = stringResource(R.string.settings_language),
                options = listOf("" to stringResource(R.string.choice_system), "fr" to "Français", "en" to "English"),
                selected = AppCompatDelegate.getApplicationLocales()[0]?.language.orEmpty(),
                onSelect = { AppCompatDelegate.setApplicationLocales(LocaleListCompat.forLanguageTags(it)) },
            )
            EngineTrialSection(trial, viewModel::tryEngine)
            SectionTitle(stringResource(R.string.settings_about))
            Text(stringResource(R.string.settings_version, viewModel.engineVersion, viewModel.interfaceVersion))
            Text(stringResource(R.string.settings_limits))
            Text(stringResource(R.string.settings_license))
        }
    }
}

@Composable
private fun <T> Choices(title: String, options: List<Pair<T, String>>, selected: T, onSelect: (T) -> Unit) {
    SectionTitle(title)
    Column(Modifier.selectableGroup()) {
        options.forEach { (value, label) ->
            Row(
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = 48.dp)
                    .selectable(selected = value == selected, role = Role.RadioButton, onClick = { onSelect(value) }),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                RadioButton(selected = value == selected, onClick = null)
                Text(label, Modifier.padding(start = Spacing.medium), style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}

@Composable
private fun EngineTrialSection(trial: EngineTrial?, onRun: (String) -> Unit) {
    var text by rememberSaveable { mutableStateOf("") }
    SectionTitle(stringResource(R.string.settings_engine))
    Text(stringResource(R.string.settings_engine_text))
    OutlinedTextField(
        value = text,
        onValueChange = { text = it.take(20_000) },
        modifier = Modifier.fillMaxWidth(),
        label = { Text(stringResource(R.string.settings_engine_label)) },
        minLines = 3,
        maxLines = 8,
    )
    Button(onClick = { onRun(text) }, enabled = text.isNotBlank()) { Text(stringResource(R.string.settings_engine_run)) }
    if (trial != null) {
        Text(stringResource(R.string.settings_engine_result, trial.sentences, trial.definitions.size))
        trial.definitions.forEach { Text("${it.term} : ${it.sentence.text}") }
    }
}
