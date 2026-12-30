package org.divnova.core.data

import android.content.Context
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

enum class ThemeChoice { SYSTEM, LIGHT, DARK }

data class Settings(val theme: ThemeChoice = ThemeChoice.SYSTEM, val onboardingDone: Boolean = false)

private val Context.store by preferencesDataStore("settings")

/** Preferences of the user. The language is kept by Android itself. */
class SettingsStore(private val context: Context) {
    val settings: Flow<Settings> = context.store.data.map { values ->
        Settings(
            theme = ThemeChoice.entries.firstOrNull { it.name == values[THEME] } ?: ThemeChoice.SYSTEM,
            onboardingDone = values[ONBOARDING] ?: false,
        )
    }

    suspend fun setTheme(theme: ThemeChoice) {
        context.store.edit { it[THEME] = theme.name }
    }

    suspend fun finishOnboarding() {
        context.store.edit { it[ONBOARDING] = true }
    }

    private companion object {
        val THEME = stringPreferencesKey("theme")
        val ONBOARDING = booleanPreferencesKey("onboarding_done")
    }
}
