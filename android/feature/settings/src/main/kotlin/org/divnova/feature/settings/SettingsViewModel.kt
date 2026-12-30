package org.divnova.feature.settings

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import org.divnova.core.data.Settings
import org.divnova.core.data.SettingsStore
import org.divnova.core.data.ThemeChoice
import org.divnova.core.engine.CourseEngine
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.TermDefinition

/** What the engine found in the text typed in the settings. */
data class EngineTrial(val sentences: Int, val definitions: List<TermDefinition>)

class SettingsViewModel(private val store: SettingsStore, private val engine: CourseEngine) : ViewModel() {
    val settings: StateFlow<Settings> =
        store.settings.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), Settings())

    private val _trial = MutableStateFlow<EngineTrial?>(null)
    val trial: StateFlow<EngineTrial?> = _trial.asStateFlow()

    val engineVersion: String get() = engine.version
    val interfaceVersion: Int get() = engine.interfaceVersion

    fun setTheme(theme: ThemeChoice) {
        viewModelScope.launch { store.setTheme(theme) }
    }

    fun tryEngine(text: String) {
        viewModelScope.launch {
            _trial.value = try {
                engine.analyze(text).use { EngineTrial(it.info().sentenceCount.toInt(), it.definitions()) }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: CoreException) {
                EngineTrial(0, emptyList())
            }
        }
    }
}
