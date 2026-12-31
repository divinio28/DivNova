package org.divnova.app

import android.os.Bundle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.divnova.core.data.ThemeChoice
import org.divnova.core.design.DivNovaTheme
import org.divnova.feature.onboarding.OnboardingScreen

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val container = (application as DivNovaApplication).container
        setContent {
            // Emitted by a disk thread; the screens below must be built on the main one.
            val settings by container.settings.settings
                .collectAsStateWithLifecycle(initialValue = null, context = Dispatchers.Main.immediate)
            val scope = rememberCoroutineScope()
            val dark = when (settings?.theme) {
                ThemeChoice.LIGHT -> false
                ThemeChoice.DARK -> true
                else -> isSystemInDarkTheme()
            }
            DivNovaTheme(dark) {
                Surface {
                    when (settings?.onboardingDone) {
                        // Preferences are being read: the window background is shown for an instant.
                        null -> Unit
                        false -> OnboardingScreen { scope.launch { container.settings.finishOnboarding() } }
                        true -> DivNovaNavigation(container)
                    }
                }
            }
        }
    }
}
