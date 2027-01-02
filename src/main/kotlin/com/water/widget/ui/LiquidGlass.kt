package com.water.widget.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.kyant.backdrop.Backdrop
import com.kyant.backdrop.backdrops.layerBackdrop
import com.kyant.backdrop.backdrops.rememberLayerBackdrop
import com.kyant.backdrop.drawBackdrop
import com.kyant.backdrop.effects.blur
import com.kyant.backdrop.effects.lens
import com.kyant.backdrop.effects.vibrancy
import com.kyant.backdrop.highlight.Highlight
import com.kyant.backdrop.shadow.InnerShadow
import com.kyant.backdrop.shadow.Shadow
import com.water.widget.AppVisualTheme
import com.water.widget.R

/**
 * Per-theme material tokens for the backdrop glass pipeline.
 *
 * Dark theme keeps translucent night-blue slabs; light theme switches to warm cream-white glass
 * with a stronger top sheen and a soft peach dock shadow, while the same vibrancy / blur / lens effects
 * stay active. [GlassSurface] resolves its defaults from [LocalLiquidGlassPalette] so one
 * composable works for both themes.
 */
@Immutable
data class LiquidGlassPalette(
    val cardTint: Color,
    val dockTint: Color,
    val fallbackTint: Color,
    val borderTint: Color,
    val sheenStops: List<Pair<Float, Color>>,
    val dockShadow: Color,
    val dockTopSheen: Color,
    val dockMidSheen: Color,
    val dockBottomGlow: Color,
    val pillShadow: Color
)

internal val DarkLiquidGlassPalette = LiquidGlassPalette(
    cardTint = Color(0x73101224),
    dockTint = Color(0x59101324),
    fallbackTint = Color(0xE6101322),
    borderTint = Color.White.copy(alpha = 0.10f),
    sheenStops = listOf(
        0f to Color.White.copy(alpha = 0.16f),
        0.22f to Color.White.copy(alpha = 0.04f),
        0.55f to Color.Transparent,
        1f to Color.Transparent
    ),
    dockShadow = Color(0xAA05060F),
    dockTopSheen = Color.White.copy(alpha = 0.22f),
    dockMidSheen = Color.White.copy(alpha = 0.05f),
    dockBottomGlow = Color(0x40FF5CA8),
    pillShadow = Color(0x66FF5CA8)
)

internal val LightLiquidGlassPalette = LiquidGlassPalette(
    // Warm cream glass: just enough white to keep dark cocoa text crisp over the bright art.
    cardTint = Color(0xA6FFFBF5),
    dockTint = Color(0xC2FFFBF5),
    fallbackTint = Color(0xF2FFFBF5),
    borderTint = Color.White.copy(alpha = 0.76f),
    sheenStops = listOf(
        0f to Color.White.copy(alpha = 0.62f),
        0.24f to Color.White.copy(alpha = 0.14f),
        0.58f to Color.Transparent,
        1f to Color.Transparent
    ),
    dockShadow = Color(0x40B5543E),
    dockTopSheen = Color.White.copy(alpha = 0.65f),
    dockMidSheen = Color.White.copy(alpha = 0.10f),
    dockBottomGlow = Color(0x40FFAE78),
    pillShadow = Color(0x55E0658A)
)

val LocalLiquidGlassPalette = staticCompositionLocalOf { DarkLiquidGlassPalette }

/** The background layer recorded for this screen; null in previews or hosts without a layer. */
val LocalLiquidBackdrop = staticCompositionLocalOf<Backdrop?> { null }

/**
 * Full-screen host for secondary screens: records the active theme's wallpaper as the backdrop
 * and exposes it through [LocalLiquidBackdrop], so any [GlassSurface] inside becomes real glass.
 */
@Composable
fun LiquidScaffold(
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit
) {
    val backdrop = rememberLayerBackdrop()
    Box(modifier = modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
        LiquidWallpaper(
            modifier = Modifier
                .matchParentSize()
                .layerBackdrop(backdrop)
        )
        CompositionLocalProvider(LocalLiquidBackdrop provides backdrop) {
            content()
        }
    }
}

/**
 * The wall behind the glass: the Bocchi illustration, stage glow bokeh, and the readability
 * scrim. Dark theme uses the night-stage group crop; bright theme uses the warm shop-door crop.
 * Put it inside `Modifier.layerBackdrop(...)` to make it sampleable.
 */
@Composable
fun LiquidWallpaper(modifier: Modifier = Modifier) {
    val dark = LocalWaterVisualTheme.current.isDark
    Box(modifier = modifier) {
        Image(
            painter = painterResource(if (dark) R.drawable.bocchi_bg else R.drawable.bocchi_bg_light),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier.matchParentSize()
        )
        // Soft stage lighting: pink from the upper right, cyan from the left. These give the
        // glass slabs something vivid to blur and refract beyond the wallpaper itself.
        val pinkGlow = if (dark) {
            listOf(Color(0x70FF5CA8), Color(0x2E9B5CFF), Color.Transparent)
        } else {
            listOf(Color(0x66FFC48E), Color(0x24FFE6C7), Color.Transparent)
        }
        val cyanGlow = if (dark) {
            listOf(Color(0x664CD7FF), Color(0x229B5CFF), Color.Transparent)
        } else {
            listOf(Color(0x4D9ADBF5), Color(0x22FFD5C4), Color.Transparent)
        }
        Box(
            Modifier
                .matchParentSize()
                .drawBehind {
                    drawRect(
                        Brush.radialGradient(
                            colors = pinkGlow,
                            center = Offset(size.width * 0.86f, size.height * 0.10f),
                            radius = size.width * 1.05f
                        )
                    )
                    drawRect(
                        Brush.radialGradient(
                            colors = cyanGlow,
                            center = Offset(size.width * 0.04f, size.height * 0.58f),
                            radius = size.width * 1.0f
                        )
                    )
                }
        )
        val scrim = if (dark) {
            listOf(Color(0x26070912), Color(0x4D070912), Color(0xA6070912))
        } else {
            // Bright theme: only a whisper of white at the top and a soft rose veil at the bottom
            // so the dock and bottom text keep contrast without dimming the pastel illustration.
            listOf(Color(0x1AFFFFFF), Color(0x00FFFFFF), Color(0x4DFFC8E0))
        }
        Box(
            Modifier
                .matchParentSize()
                .background(Brush.verticalGradient(scrim))
        )
    }
}

/** Primary glass slab backed by the live wallpaper blur / vibrancy / lens pipeline. */
@Composable
fun GlassSurface(
    modifier: Modifier = Modifier,
    shape: Shape = RoundedCornerShape(22.dp),
    tint: Color? = null,
    fallbackTint: Color? = null,
    blurRadius: Dp = 10.dp,
    refractionHeight: Dp = 8.dp,
    refractionAmount: Dp = 14.dp,
    chromaticAberration: Boolean = false,
    shadow: Shadow? = Shadow.Default,
    highlight: Highlight? = Highlight.Default,
    innerShadow: InnerShadow? = null,
    sheen: Boolean = true,
    onClick: (() -> Unit)? = null,
    enabled: Boolean = true,
    role: Role? = null,
    contentColor: Color = MaterialTheme.colorScheme.onSurface,
    backdrop: Backdrop? = LocalLiquidBackdrop.current,
    content: @Composable BoxScope.() -> Unit
) {
    val palette = LocalLiquidGlassPalette.current
    val surfaceTint = tint ?: palette.cardTint
    val fallbackSurface = fallbackTint ?: palette.fallbackTint
    if (backdrop == null) {
        // Previews and hosts without a recorded backdrop keep the static glass fallback.
        val fallbackModifier = if (onClick != null) {
            modifier.clickable(enabled = enabled, role = role, onClick = onClick)
        } else {
            modifier
        }
        Surface(
            modifier = fallbackModifier,
            shape = shape,
            color = fallbackSurface,
            contentColor = contentColor,
            border = BorderStroke(1.dp, palette.borderTint),
            tonalElevation = 0.dp
        ) {
            Box(content = content)
        }
        return
    }

    val glassModifier = modifier
        .drawBackdrop(
            backdrop = backdrop,
            shape = { shape },
            effects = {
                vibrancy()
                blur(blurRadius.toPx())
                if (refractionHeight > 0.dp && refractionAmount > 0.dp) {
                    lens(
                        refractionHeight = refractionHeight.toPx(),
                        refractionAmount = refractionAmount.toPx(),
                        chromaticAberration = chromaticAberration
                    )
                }
            },
            highlight = { highlight },
            shadow = { shadow },
            innerShadow = { innerShadow },
            onDrawSurface = {
                drawRect(surfaceTint)
                if (sheen) {
                    drawRect(
                        brush = Brush.verticalGradient(
                            colorStops = palette.sheenStops.toTypedArray(),
                            startY = 0f,
                            endY = size.height
                        )
                    )
                }
            }
        )
        .then(
            if (onClick != null) {
                Modifier.clickable(enabled = enabled, role = role, onClick = onClick)
            } else {
                Modifier
            }
        )
    Box(modifier = glassModifier) {
        CompositionLocalProvider(LocalContentColor provides contentColor) {
            content()
        }
    }
}
