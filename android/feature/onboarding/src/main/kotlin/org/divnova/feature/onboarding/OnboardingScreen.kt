package org.divnova.feature.onboarding

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.Spacing

private val pages = listOf(
    R.string.onboarding_1_title to R.string.onboarding_1_text,
    R.string.onboarding_2_title to R.string.onboarding_2_text,
    R.string.onboarding_3_title to R.string.onboarding_3_text,
)

/** Three short pages: what the app does, privacy, and what it does not do. */
@Composable
fun OnboardingScreen(onDone: () -> Unit) {
    var index by rememberSaveable { mutableIntStateOf(0) }
    val last = index == pages.lastIndex
    Column(Modifier.fillMaxSize().safeDrawingPadding().padding(Spacing.medium)) {
        val (title, text) = pages[index]
        Message(stringResource(title), stringResource(text), Modifier.weight(1f))
        Text(
            stringResource(R.string.onboarding_progress, index + 1, pages.size),
            modifier = Modifier.align(Alignment.CenterHorizontally).padding(bottom = Spacing.medium),
        )
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            TextButton(onClick = onDone, enabled = !last) { Text(stringResource(R.string.onboarding_skip)) }
            Button(onClick = { if (last) onDone() else index++ }) {
                Text(stringResource(if (last) R.string.onboarding_start else R.string.onboarding_next))
            }
        }
    }
}
