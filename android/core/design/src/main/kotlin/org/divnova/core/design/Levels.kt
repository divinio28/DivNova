package org.divnova.core.design

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp

/** Names of the levels, not started first, in the order of the engine. */
val levelNames = listOf(
    R.string.level_not_started,
    R.string.level_discovery,
    R.string.level_basics,
    R.string.level_intermediate,
    R.string.level_advanced,
    R.string.level_expert,
)

@Composable
private fun levelColor(level: Int): Color {
    val colors = MaterialTheme.colorScheme
    return if (level == 0) colors.surfaceVariant else lerp(colors.primaryContainer, colors.primary, (level - 1) / 4f)
}

/** How many notions are at each level: a bar, then the same thing in words. */
@Composable
fun LevelCounts(counts: List<Int>, modifier: Modifier = Modifier) {
    Column(modifier, verticalArrangement = Arrangement.spacedBy(Spacing.small)) {
        Row(
            Modifier.fillMaxWidth().height(12.dp).clip(RoundedCornerShape(6.dp)).clearAndSetSemantics {},
            horizontalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            counts.indices.reversed().filter { counts[it] > 0 }.forEach { level ->
                Box(Modifier.weight(counts[level].toFloat()).height(12.dp).background(levelColor(level)))
            }
        }
        counts.indices.reversed().filter { counts[it] > 0 }.forEach { level ->
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
                Box(Modifier.size(12.dp).background(levelColor(level), CircleShape))
                Text(
                    stringResource(
                        R.string.level_count,
                        stringResource(levelNames[level]),
                        pluralStringResource(R.plurals.progress_notions, counts[level], counts[level]),
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
        }
    }
}
