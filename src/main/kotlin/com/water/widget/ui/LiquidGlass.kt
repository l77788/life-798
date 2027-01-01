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
import com.kyant.backdrop.backdrops.layerBackdrop
import com.kyant.backdrop.backdrops.rememberLayerBackdrop
import com.kyant.backdrop.Backdrop
import com.kyant.backdrop.drawBackdrop
import com.kyant.backdrop.effects.blur
import com.kyant.backdrop.effects.lens
import com.kyant.backdrop.effects.vibrancy
import com.kyant.backdrop.highlight.Highlight
import com.kyant.backdrop.shadow.InnerShadow
import com.kyant.backdrop.shadow.Shadow
import com.water.widget.R

/**
 * Liquid Glass tokens on top of the Bocchi live-house palette.
 *
 * The tint values are deliberately translucent (35%–50%): the vibrancy + blur + lens effects of
 * [GlassSurface] need to show through, otherwise the glass turns into a flat dark card again.
 */
object LiquidGlassDefaults {
    val CardShape: Shape = RoundedCornerShape(22.dp)
    val CardTint: Color = Color(0x73101224)
    val QuietTint: Color = Color(0x59101224)
    val DockTint: Color = Color(0x59101324)
    val FallbackTint: Color = Color(0xE6101322)
    val FallbackQuietTint: Color = Color(0xD9101322)
    val BorderTint: Color = Color.White.copy(alpha = 0.10f)

    /** Top-down specular sheen drawn on the glass surface to give the slab some thickness. */
    val SheenStops: Array<Pair<Float, Color>> = arrayOf(
        0f to Color.White.copy(alpha = 0.16f),
        0.22f to Color.White.copy(alpha = 0.04f),
        0.55f to Color.Transparent,
        1f to Color.Transparent
    )
}

/** The background layer recorded for this screen; null in previews or hosts without a layer. */
val LocalLiquidBackdrop = staticCompositionLocalOf<Backdrop?> { null }

/**
 * Full-screen host for secondary screens: records the live-house wallpaper as the backdrop and
 * exposes it through [LocalLiquidBackdrop], so any [GlassSurface] inside becomes real glass.
 */
@Composable
fun LiquidScaffold(
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit
) {
    val backdrop = rememberLayerBackdrop()
    Box(modifier = modifier.fillMaxSize().background(Color(0xFF070912))) {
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
 * The wall behind the glass: the Bocchi live-house illustration, stage glow bokeh, and the
 * readability scrim. Put it inside `Modifier.layerBackdrop(...)` to make it sampleable.
 */
@Composable
fun LiquidWallpaper(modifier: Modifier = Modifier) {
    Box(modifier = modifier) {
        Image(
            painter = painterResource(R.drawable.bocchi_bg),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier.matchParentSize()
        )
        // Soft stage lighting: pink from the upper right, cyan from the left. These give the
        // glass slabs something vivid to blur and refract beyond the wallpaper itself.
        Box(
            Modifier
                .matchParentSize()
                .drawBehind {
                    drawRect(
                        Brush.radialGradient(
                            colors = listOf(Color(0x70FF5CA8), Color(0x2E9B5CFF), Color.Transparent),
                            center = Offset(size.width * 0.86f, size.height * 0.10f),
                            radius = size.width * 1.05f
                        )
                    )
                    drawRect(
                        Brush.radialGradient(
                            colors = listOf(Color(0x664CD7FF), Color(0x229B5CFF), Color.Transparent),
                            center = Offset(size.width * 0.04f, size.height * 0.58f),
                            radius = size.width * 1.0f
                        )
                    )
                }
        )
        Box(
            Modifier
                .matchParentSize()
                .background(
                    Brush.verticalGradient(
                        listOf(
                            Color(0x26070912),
                            Color(0x4D070912),
                            Color(0xA6070912)
                        )
                    )
                )
        )
    }
}

/** Primary glass slab backed by the live wallpaper blur / vibrancy / lens pipeline. */
@Composable
fun GlassSurface(
    modifier: Modifier = Modifier,
    shape: Shape = LiquidGlassDefaults.CardShape,
    tint: Color = LiquidGlassDefaults.CardTint,
    fallbackTint: Color = LiquidGlassDefaults.FallbackTint,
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
            color = fallbackTint,
            contentColor = contentColor,
            border = BorderStroke(1.dp, LiquidGlassDefaults.BorderTint),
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
                drawRect(tint)
                if (sheen) {
                    drawRect(
                        brush = Brush.verticalGradient(
                            colorStops = LiquidGlassDefaults.SheenStops,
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
