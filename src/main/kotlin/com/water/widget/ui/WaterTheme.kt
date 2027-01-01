package com.water.widget.ui

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.water.widget.AppThemeMode

/** Theme-aware colors for water status, feedback, and layered surfaces. */
data class WaterSemanticColors(
    val waterStrong: Color,
    val danger: Color,
    val onDanger: Color,
    val surfaceRaised: Color,
    val outlineSoft: Color,
    val scrim: Color
)

/** Local edition brand palette inspired by a pink-haired guitarist on a live-house stage. */
data class WaterBrandColors(
    val heroGradient: List<Color>,
    val skyGradient: List<Color>,
    val sakuraGradient: List<Color>,
    val pageGradient: List<Color>,
    val star: Color,
    val blush: Color
)

private val BocchiSemanticColors = WaterSemanticColors(
    waterStrong = Color(0xFF4CD7FF),
    danger = Color(0xFFFF6B8B),
    onDanger = Color(0xFF3D0012),
    surfaceRaised = Color(0xFF171B2D),
    outlineSoft = Color(0xFF2C3352),
    scrim = Color(0xCC05060F)
)

private val BocchiBrandColors = WaterBrandColors(
    heroGradient = listOf(Color(0xFFFF5CA8), Color(0xFF9B5CFF), Color(0xFF4CD7FF)),
    skyGradient = listOf(Color(0xFF123646), Color(0xFF0F2A3E)),
    sakuraGradient = listOf(Color(0xFF4A1738), Color(0xFF2C1330)),
    pageGradient = listOf(Color(0xFF070912), Color(0xFF0C1020), Color(0xFF121026)),
    star = Color(0xFFFFD6E8),
    blush = Color(0xFFFF8FC0)
)

private val LocalWaterSemanticColors = staticCompositionLocalOf { BocchiSemanticColors }
private val LocalWaterBrandColors = staticCompositionLocalOf { BocchiBrandColors }

/** Shared spacing scale for cards, controls, and page rhythm. */
object WaterSpacing {
    val xs = 4.dp
    val sm = 8.dp
    val md = 12.dp
    val lg = 16.dp
    val xl = 20.dp
    val xxl = 28.dp
}

/** Named text styles with tabular numerals for refreshing values. */
object WaterTypography {
    val display = TextStyle(
        fontSize = 32.sp,
        lineHeight = 38.sp,
        fontWeight = FontWeight.ExtraBold,
        letterSpacing = (-0.3).sp,
        fontFeatureSettings = "tnum"
    )
    val headline = TextStyle(
        fontSize = 26.sp,
        lineHeight = 32.sp,
        fontWeight = FontWeight.Bold,
        letterSpacing = (-0.2).sp
    )
    val title = TextStyle(
        fontSize = 18.sp,
        lineHeight = 24.sp,
        fontWeight = FontWeight.SemiBold
    )
    val body = TextStyle(
        fontSize = 14.sp,
        lineHeight = 20.sp,
        fontWeight = FontWeight.Normal
    )
    val bodyStrong = TextStyle(
        fontSize = 14.sp,
        lineHeight = 20.sp,
        fontWeight = FontWeight.SemiBold
    )
    val caption = TextStyle(
        fontSize = 12.sp,
        lineHeight = 16.sp,
        fontWeight = FontWeight.Normal
    )
    val label = TextStyle(
        fontSize = 13.sp,
        lineHeight = 18.sp,
        fontWeight = FontWeight.Medium
    )
    val number = TextStyle(
        fontSize = 21.sp,
        lineHeight = 27.sp,
        fontWeight = FontWeight.Bold,
        fontFeatureSettings = "tnum"
    )
}

private val AppTypography = Typography(
    headlineLarge = TextStyle(
        fontSize = 30.sp,
        lineHeight = 36.sp,
        fontWeight = FontWeight.Bold,
        letterSpacing = (-0.4).sp
    ),
    headlineMedium = WaterTypography.headline,
    headlineSmall = WaterTypography.title,
    titleLarge = TextStyle(fontSize = 20.sp, lineHeight = 26.sp, fontWeight = FontWeight.SemiBold),
    titleMedium = WaterTypography.title,
    titleSmall = TextStyle(fontSize = 15.sp, lineHeight = 20.sp, fontWeight = FontWeight.SemiBold),
    bodyLarge = TextStyle(fontSize = 15.sp, lineHeight = 22.sp),
    bodyMedium = WaterTypography.body,
    bodySmall = WaterTypography.caption,
    labelLarge = TextStyle(fontSize = 14.sp, lineHeight = 18.sp, fontWeight = FontWeight.SemiBold),
    labelMedium = WaterTypography.label,
    labelSmall = TextStyle(fontSize = 11.sp, lineHeight = 14.sp, fontWeight = FontWeight.Medium)
)

/** Shared semantic and brand tokens. Read them inside a [WaterTheme]. */
object WaterThemeTokens {
    val colors: WaterSemanticColors
        @Composable
        @ReadOnlyComposable
        get() = LocalWaterSemanticColors.current

    val brand: WaterBrandColors
        @Composable
        @ReadOnlyComposable
        get() = LocalWaterBrandColors.current
}

/** Consistent rounded geometry for cards, controls, sheets, and feature artwork. */
object WaterShapeTokens {
    val compact = RoundedCornerShape(12.dp)
    val card = RoundedCornerShape(22.dp)
    val prominent = RoundedCornerShape(28.dp)

    internal val material = Shapes(
        extraSmall = RoundedCornerShape(8.dp),
        small = compact,
        medium = card,
        large = prominent,
        extraLarge = RoundedCornerShape(34.dp)
    )
}

private val BocchiDarkColors = darkColorScheme(
    primary = Color(0xFFFF5CA8),
    onPrimary = Color(0xFF2B0016),
    primaryContainer = Color(0xFF4A1738),
    onPrimaryContainer = Color(0xFFFFD6E8),
    secondary = Color(0xFF4CD7FF),
    onSecondary = Color(0xFF00202B),
    secondaryContainer = Color(0xFF123646),
    onSecondaryContainer = Color(0xFFC9F4FF),
    tertiary = Color(0xFFB38CFF),
    onTertiary = Color(0xFF200A4A),
    tertiaryContainer = Color(0xFF35225C),
    onTertiaryContainer = Color(0xFFE9DEFF),
    error = BocchiSemanticColors.danger,
    onError = BocchiSemanticColors.onDanger,
    errorContainer = Color(0xFF5E1530),
    onErrorContainer = Color(0xFFFFD9E2),
    background = Color(0xFF070912),
    onBackground = Color(0xFFF7F1FA),
    surface = Color(0xFF101322),
    surfaceContainerHigh = BocchiSemanticColors.surfaceRaised,
    onSurface = Color(0xFFF7F1FA),
    surfaceVariant = Color(0xFF1B2035),
    onSurfaceVariant = Color(0xFFB8BED8),
    outline = Color(0xFF5D668C),
    outlineVariant = BocchiSemanticColors.outlineSoft,
    scrim = BocchiSemanticColors.scrim
)

@Suppress("UNUSED_PARAMETER")
@Composable
fun WaterTheme(
    mode: AppThemeMode = AppThemeMode.DARK,
    content: @Composable () -> Unit
) {
    // Local Bocchi edition: always use the dark live-house anime palette for a consistent look.
    CompositionLocalProvider(
        LocalWaterSemanticColors provides BocchiSemanticColors,
        LocalWaterBrandColors provides BocchiBrandColors
    ) {
        MaterialTheme(
            colorScheme = BocchiDarkColors,
            typography = AppTypography,
            shapes = WaterShapeTokens.material,
            content = content
        )
    }
}
