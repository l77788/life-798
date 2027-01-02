package com.water.widget.ui

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.water.widget.AppVisualTheme

/** Theme-aware colors for water status, feedback, and layered surfaces. */
data class WaterSemanticColors(
    val waterStrong: Color,
    val danger: Color,
    val onDanger: Color,
    val surfaceRaised: Color,
    val outlineSoft: Color,
    val scrim: Color
)

/** Brand palette inspired by a pink-haired guitarist on a live-house stage. */
data class WaterBrandColors(
    val heroGradient: List<Color>,
    val skyGradient: List<Color>,
    val sakuraGradient: List<Color>,
    val pageGradient: List<Color>,
    val star: Color,
    val blush: Color,
    val metricPinkContent: Color,
    val metricSkyContent: Color,
    val metricValue: Color
)

/** Hero-specific foreground / overlay palette so both dark and bright art stay readable. */
data class WaterHeroColors(
    val overlayHorizontal: List<Color>,
    val overlayVertical: List<Color>,
    val title: Color,
    val subtitle: Color,
    val accent: Color,
    val actionContainer: Color,
    val actionContent: Color,
    val actionBorder: List<Color>,
    val border: List<Color>,
    val sheenStops: List<Pair<Float, Color>>
)

// ---------------------------------------------------------------------------------------------
// Dark live-house theme (original)
// ---------------------------------------------------------------------------------------------

private val LivehouseSemanticColors = WaterSemanticColors(
    waterStrong = Color(0xFF4CD7FF),
    danger = Color(0xFFFF6B8B),
    onDanger = Color(0xFF3D0012),
    surfaceRaised = Color(0xFF171B2D),
    outlineSoft = Color(0xFF2C3352),
    scrim = Color(0xCC05060F)
)

private val LivehouseBrandColors = WaterBrandColors(
    heroGradient = listOf(Color(0xFFFF5CA8), Color(0xFF9B5CFF), Color(0xFF4CD7FF)),
    skyGradient = listOf(Color(0xFF123646), Color(0xFF0F2A3E)),
    sakuraGradient = listOf(Color(0xFF4A1738), Color(0xFF2C1330)),
    pageGradient = listOf(Color(0xFF070912), Color(0xFF0C1020), Color(0xFF121026)),
    star = Color(0xFFFFD6E8),
    blush = Color(0xFFFF8FC0),
    metricPinkContent = Color(0xFFFFD6E8),
    metricSkyContent = Color(0xFFC9F4FF),
    metricValue = Color.White
)

private val LivehouseHeroColors = WaterHeroColors(
    overlayHorizontal = listOf(Color(0xF5070912), Color(0xD9070912), Color(0x70070912), Color(0x00070912)),
    overlayVertical = listOf(Color(0x33070912), Color(0x00070912), Color(0x88070912)),
    title = Color.White,
    subtitle = Color.White.copy(alpha = 0.78f),
    accent = Color(0xFFFFB8D8),
    actionContainer = Color(0x33101222),
    actionContent = Color.White,
    actionBorder = listOf(Color.White.copy(alpha = 0.62f), Color.White.copy(alpha = 0.14f), Color(0x99FF8FC0)),
    border = listOf(Color.White.copy(alpha = 0.46f), Color.White.copy(alpha = 0.08f), Color(0x77FF5CA8), Color(0x664CD7FF)),
    sheenStops = listOf(
        0f to Color.White.copy(alpha = 0.16f),
        0.26f to Color.White.copy(alpha = 0.03f),
        0.5f to Color.Transparent
    )
)

// ---------------------------------------------------------------------------------------------
// Bright pastel theme (new)
// ---------------------------------------------------------------------------------------------

private val SunnySemanticColors = WaterSemanticColors(
    waterStrong = Color(0xFF0891B2),
    danger = Color(0xFFE11D62),
    onDanger = Color.White,
    surfaceRaised = Color(0xFFFFFFFF),
    outlineSoft = Color(0xFFEFD7E6),
    scrim = Color(0x66FFF6FA)
)

private val SunnyBrandColors = WaterBrandColors(
    heroGradient = listOf(Color(0xFFFF5CA8), Color(0xFF9B5CFF), Color(0xFF4CD7FF)),
    skyGradient = listOf(Color(0xFFCFF4FF), Color(0xFFE6FAFF)),
    sakuraGradient = listOf(Color(0xFFFFE6F1), Color(0xFFFFD1E4)),
    pageGradient = listOf(Color(0xFFFFF6FA), Color(0xFFFFF0F8), Color(0xFFF3F0FF)),
    star = Color(0xFFC2186A),
    blush = Color(0xFFFF4F9A),
    metricPinkContent = Color(0xFF8A1D54),
    metricSkyContent = Color(0xFF0B5A70),
    metricValue = Color(0xFF351629)
)

private val SunnyHeroColors = WaterHeroColors(
    // White → pastel pink veil from the left, fading out before Bocchi on the right.
    overlayHorizontal = listOf(Color(0xFAFFF9FD), Color(0xE6FFF1F8), Color(0x99FFE4F1), Color(0x00FFF6FB)),
    overlayVertical = listOf(Color(0x33FFFFFF), Color(0x00FFFFFF), Color(0x33FF9CC8)),
    title = Color(0xFF351629),
    subtitle = Color(0xCC351629),
    accent = Color(0xFFB0175F),
    actionContainer = Color(0xB3FFFFFF),
    actionContent = Color(0xFF7A1A4C),
    actionBorder = listOf(Color.White, Color(0xCCFF8FC0), Color(0x99FF5CA8)),
    border = listOf(Color(0xE6FFFFFF), Color(0x80FFFFFF), Color(0x99FF8FC0), Color(0x664CD7FF)),
    sheenStops = listOf(
        0f to Color.White.copy(alpha = 0.50f),
        0.28f to Color.White.copy(alpha = 0.10f),
        0.55f to Color.Transparent
    )
)

/** Active visual theme; consumed by wallpaper / glass and by screens with theme-specific art. */
val LocalWaterVisualTheme = staticCompositionLocalOf { AppVisualTheme.DEFAULT }

private val LocalWaterSemanticColors = staticCompositionLocalOf { LivehouseSemanticColors }
private val LocalWaterBrandColors = staticCompositionLocalOf { LivehouseBrandColors }
private val LocalWaterHeroColors = staticCompositionLocalOf { LivehouseHeroColors }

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
    val visualTheme: AppVisualTheme
        @Composable
        @ReadOnlyComposable
        get() = LocalWaterVisualTheme.current

    val isDark: Boolean
        @Composable
        @ReadOnlyComposable
        get() = LocalWaterVisualTheme.current.isDark

    val colors: WaterSemanticColors
        @Composable
        @ReadOnlyComposable
        get() = LocalWaterSemanticColors.current

    val brand: WaterBrandColors
        @Composable
        @ReadOnlyComposable
        get() = LocalWaterBrandColors.current

    val hero: WaterHeroColors
        @Composable
        @ReadOnlyComposable
        get() = LocalWaterHeroColors.current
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

private val LivehouseDarkColors = darkColorScheme(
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
    error = LivehouseSemanticColors.danger,
    onError = LivehouseSemanticColors.onDanger,
    errorContainer = Color(0xFF5E1530),
    onErrorContainer = Color(0xFFFFD9E2),
    background = Color(0xFF070912),
    onBackground = Color(0xFFF7F1FA),
    surface = Color(0xFF101322),
    surfaceContainerHigh = LivehouseSemanticColors.surfaceRaised,
    onSurface = Color(0xFFF7F1FA),
    surfaceVariant = Color(0xFF1B2035),
    onSurfaceVariant = Color(0xFFB8BED8),
    outline = Color(0xFF5D668C),
    outlineVariant = LivehouseSemanticColors.outlineSoft,
    scrim = LivehouseSemanticColors.scrim
)

private val SunnyLightColors = lightColorScheme(
    primary = Color(0xFFE0448C),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFFFD9E8),
    onPrimaryContainer = Color(0xFF4A0F32),
    secondary = Color(0xFF0E8FA8),
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFCFF4FF),
    onSecondaryContainer = Color(0xFF063746),
    tertiary = Color(0xFF7C5CE6),
    onTertiary = Color.White,
    tertiaryContainer = Color(0xFFE9E0FF),
    onTertiaryContainer = Color(0xFF2B1A5E),
    error = SunnySemanticColors.danger,
    onError = SunnySemanticColors.onDanger,
    errorContainer = Color(0xFFFFDADF),
    onErrorContainer = Color(0xFF59001A),
    background = Color(0xFFFFF6FA),
    onBackground = Color(0xFF2A2030),
    surface = Color(0xFFFFF9FC),
    surfaceContainerLowest = Color(0xFFFFFFFF),
    surfaceContainerLow = Color(0xFFFFF9FC),
    surfaceContainer = Color(0xFFFFF4F8),
    surfaceContainerHigh = Color(0xFFFFFFFF),
    surfaceContainerHighest = Color(0xFFFCE8F2),
    onSurface = Color(0xFF2A2030),
    surfaceVariant = Color(0xFFF5E6F0),
    onSurfaceVariant = Color(0xFF6E5A70),
    outline = Color(0xFFB09BB5),
    outlineVariant = Color(0xFFE9D6E4),
    scrim = Color(0xFF33000000)
)

@Composable
fun WaterTheme(
    theme: AppVisualTheme = AppVisualTheme.DEFAULT,
    content: @Composable () -> Unit
) {
    val dark = theme.isDark
    CompositionLocalProvider(
        LocalWaterVisualTheme provides theme,
        LocalWaterSemanticColors provides if (dark) LivehouseSemanticColors else SunnySemanticColors,
        LocalWaterBrandColors provides if (dark) LivehouseBrandColors else SunnyBrandColors,
        LocalWaterHeroColors provides if (dark) LivehouseHeroColors else SunnyHeroColors,
        LocalLiquidGlassPalette provides if (dark) DarkLiquidGlassPalette else LightLiquidGlassPalette
    ) {
        MaterialTheme(
            colorScheme = if (dark) LivehouseDarkColors else SunnyLightColors,
            typography = AppTypography,
            shapes = WaterShapeTokens.material,
            content = content
        )
    }
}
