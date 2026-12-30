package org.divnova.core.design

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// Night-sky blue for structure, starlight amber for what must catch the eye.
internal val LightColors = lightColorScheme(
    primary = Color(0xFF2B4A8B),
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFDCE5FA),
    onPrimaryContainer = Color(0xFF12275A),
    secondary = Color(0xFF4F5D75),
    onSecondary = Color(0xFFFFFFFF),
    secondaryContainer = Color(0xFFE1E6EF),
    onSecondaryContainer = Color(0xFF232E42),
    tertiary = Color(0xFF7A5200),
    onTertiary = Color(0xFFFFFFFF),
    tertiaryContainer = Color(0xFFFFE2AD),
    onTertiaryContainer = Color(0xFF3F2A00),
    background = Color(0xFFFAFBFD),
    onBackground = Color(0xFF181C24),
    surface = Color(0xFFFAFBFD),
    onSurface = Color(0xFF181C24),
    surfaceVariant = Color(0xFFE6EAF1),
    onSurfaceVariant = Color(0xFF454E5E),
    outline = Color(0xFF727C8D),
)

internal val DarkColors = darkColorScheme(
    primary = Color(0xFFAFC5FF),
    onPrimary = Color(0xFF10295E),
    primaryContainer = Color(0xFF29447F),
    onPrimaryContainer = Color(0xFFDCE5FA),
    secondary = Color(0xFFBCC7DB),
    onSecondary = Color(0xFF273144),
    secondaryContainer = Color(0xFF3A465B),
    onSecondaryContainer = Color(0xFFE1E6EF),
    tertiary = Color(0xFFF5C063),
    onTertiary = Color(0xFF412C00),
    tertiaryContainer = Color(0xFF5C4000),
    onTertiaryContainer = Color(0xFFFFE2AD),
    background = Color(0xFF10141C),
    onBackground = Color(0xFFE3E7EF),
    surface = Color(0xFF10141C),
    onSurface = Color(0xFFE3E7EF),
    surfaceVariant = Color(0xFF2B323F),
    onSurfaceVariant = Color(0xFFC2CAD8),
    outline = Color(0xFF8B95A6),
)

// Course text is read for a long time: larger and airier than the default.
private val DivTypography = Typography(
    headlineSmall = TextStyle(fontSize = 24.sp, lineHeight = 31.sp, fontWeight = FontWeight.SemiBold),
    titleMedium = TextStyle(fontSize = 17.sp, lineHeight = 24.sp, fontWeight = FontWeight.SemiBold),
    bodyLarge = TextStyle(fontSize = 18.sp, lineHeight = 28.sp),
    bodyMedium = TextStyle(fontSize = 16.sp, lineHeight = 24.sp),
)

object Spacing {
    val small = 8.dp
    val medium = 16.dp
    val large = 24.dp
}

@Composable
fun DivNovaTheme(dark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (dark) DarkColors else LightColors, typography = DivTypography, content = content)
}
