package com.water.widget.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.water.widget.AppVisualTheme
import com.water.widget.R
import com.water.widget.WidgetPalette
import com.water.widget.WidgetStyle
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * 外观设置页：界面主题风格 + 桌面小部件的透明度与配色。
 * 拖动过程只改本地草稿驱动预览，松手才落盘并刷新桌面，避免拖动中狂发广播。
 */
@Composable
fun AppearanceScreen(
    theme: AppVisualTheme,
    onThemeSelect: (AppVisualTheme) -> Unit,
    style: WidgetStyle,
    onStyleChange: (WidgetStyle) -> Unit
) {
    var draft by remember { mutableStateOf(style) }
    LiquidScaffold {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .statusBarsPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 16.dp)
                .navigationBarsPadding(),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Text("外观设置", fontSize = 28.sp, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onBackground)
            Text("选择《孤独摇滚》主题风格，并自定义桌面小部件的透明度与配色。", color = MaterialTheme.colorScheme.onSurfaceVariant)
        }

        SectionCard("主题风格", "两套《孤独摇滚》液态玻璃主题共用同一应用，点选即切换并记住你的选择。") {
            AppVisualTheme.entries.forEach { item ->
                ThemeOptionCard(
                    theme = item,
                    selected = item == theme,
                    onClick = { onThemeSelect(item) }
                )
            }
        }

        SectionCard("桌面小部件", "小部件跟随系统深浅色。透明度作用于卡片和按钮背景，文字与图标保持清晰。") {
            WidgetPreview(draft)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text("背景不透明度", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                Text("${draft.opacity}%", color = MaterialTheme.colorScheme.onSurfaceVariant, fontSize = 13.sp)
            }
            Slider(
                value = draft.opacity.toFloat(),
                onValueChange = { draft = draft.copy(opacity = it.roundToInt()) },
                onValueChangeFinished = { onStyleChange(draft) },
                valueRange = 0f..100f
            )
            HueField("启动设备颜色", draft.deviceHue, onChange = { draft = draft.copy(deviceHue = it) }) { onStyleChange(draft) }
            HueField("积分任务颜色", draft.taskHue, onChange = { draft = draft.copy(taskHue = it) }) { onStyleChange(draft) }
            TextButton(
                onClick = { draft = WidgetStyle(); onStyleChange(draft) },
                enabled = draft != WidgetStyle(),
                modifier = Modifier.align(Alignment.End)
            ) { Text("恢复默认") }
        }
    }
}
}

/** 主题选择卡片：内置缩小版壁纸与玻璃 Dock 预览，一眼区分明亮 / 暗色。 */
@Composable
private fun ThemeOptionCard(
    theme: AppVisualTheme,
    selected: Boolean,
    onClick: () -> Unit
) {
    val colors = MaterialTheme.colorScheme
    val sunny = !theme.isDark
    val shape = RoundedCornerShape(18.dp)
    Surface(
        onClick = onClick,
        shape = shape,
        color = if (selected) {
            colors.primary.copy(alpha = if (sunny) 0.13f else 0.20f)
        } else {
            colors.surfaceVariant.copy(alpha = if (sunny) 0.72f else 0.55f)
        },
        border = BorderStroke(
            1.dp,
            if (selected) colors.primary.copy(alpha = 0.75f) else colors.outlineVariant.copy(alpha = 0.65f)
        ),
        tonalElevation = 0.dp,
        modifier = Modifier.fillMaxWidth().semantics {
            role = Role.RadioButton
            this.selected = selected
        }
    ) {
        Row(
            modifier = Modifier.padding(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Box(
                modifier = Modifier
                    .size(width = 88.dp, height = 62.dp)
                    .clip(RoundedCornerShape(16.dp))
            ) {
                Image(
                    painter = painterResource(if (sunny) R.drawable.bocchi_bg_light else R.drawable.bocchi_bg),
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.matchParentSize()
                )
                Box(
                    Modifier.matchParentSize().background(
                        Brush.verticalGradient(
                            if (sunny) listOf(Color.Transparent, Color(0x33FF8FC0))
                            else listOf(Color.Transparent, Color(0x99070912))
                        )
                    )
                )
                // 迷你的悬浮玻璃 Dock：亮色是奶白玻璃，暗色是深夜玻璃。
                Box(
                    modifier = Modifier
                        .align(Alignment.BottomCenter)
                        .padding(bottom = 7.dp)
                        .fillMaxWidth(0.68f)
                        .height(18.dp)
                        .clip(RoundedCornerShape(9.dp))
                        .background(if (sunny) Color(0xCCFFFFFF) else Color(0x99101324))
                        .border(
                            1.dp,
                            Color.White.copy(alpha = if (sunny) 0.80f else 0.26f),
                            RoundedCornerShape(9.dp)
                        ),
                    contentAlignment = Alignment.Center
                ) {
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        listOf(Color(0xFFFF5CA8), Color(0xFF9B5CFF), Color(0xFF4CD7FF)).forEach { dot ->
                            Box(Modifier.size(7.dp).clip(CircleShape).background(dot))
                        }
                    }
                }
            }
            Column(
                modifier = Modifier.weight(1f).padding(start = 12.dp),
                verticalArrangement = Arrangement.spacedBy(3.dp)
            ) {
                Text(
                    text = theme.label,
                    fontWeight = FontWeight.Bold,
                    fontSize = 16.sp,
                    color = colors.onSurface
                )
                Text(
                    text = theme.tagline,
                    fontSize = 12.sp,
                    color = colors.onSurfaceVariant
                )
                Text(
                    text = if (sunny) "明亮系 · 粉彩柔光 + 奶白玻璃" else "暗色系 · 舞台霓虹 + 通透玻璃",
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Medium,
                    color = colors.primary
                )
            }
            if (selected) {
                Icon(
                    Icons.Default.Check,
                    contentDescription = "已选中",
                    tint = colors.primary,
                    modifier = Modifier.padding(start = 6.dp).size(20.dp)
                )
            }
        }
    }
}

@Composable
internal fun SectionCard(title: String, subtitle: String? = null, content: @Composable ColumnScope.() -> Unit) {
    GlassSurface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(26.dp),
        blurRadius = 14.dp,
        refractionHeight = 12.dp,
        refractionAmount = 22.dp
    ) {
        Column(Modifier.fillMaxWidth().padding(18.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(title, fontWeight = FontWeight.Bold, fontSize = 18.sp)
            if (subtitle != null) Text(subtitle, color = MaterialTheme.colorScheme.onSurfaceVariant, fontSize = 13.sp)
            content()
        }
    }
}

/** 一对 2×1 小部件铺在一块壁纸感的渐变上，透明度才看得出来。 */
@Composable
private fun WidgetPreview(style: WidgetStyle) {
    val dark = isSystemInDarkTheme()
    val scheme = MaterialTheme.colorScheme
    Box(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(18.dp))
            .background(
                Brush.linearGradient(
                    listOf(scheme.primary.copy(alpha = 0.55f), scheme.tertiary.copy(alpha = 0.45f), scheme.surfaceVariant)
                )
            )
            .padding(14.dp)
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            PreviewTile(Modifier.weight(1f), style.deviceHue, style.opacity, dark, R.drawable.ic_water_drop, "启动设备")
            PreviewTile(Modifier.weight(1f), style.taskHue, style.opacity, dark, R.drawable.ic_task_star, "积分任务")
        }
    }
}

@Composable
private fun PreviewTile(modifier: Modifier, hue: Float, opacity: Int, dark: Boolean, iconRes: Int, label: String) {
    val container = Color(WidgetPalette.withOpacity(WidgetPalette.container(hue, dark), opacity))
    val on = Color(WidgetPalette.onContainer(hue, dark))
    Row(
        modifier.height(56.dp).clip(RoundedCornerShape(16.dp)).background(container).padding(horizontal = 14.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(painterResource(iconRes), contentDescription = null, tint = on, modifier = Modifier.size(20.dp))
        Text(label, color = on, fontWeight = FontWeight.SemiBold, fontSize = 13.sp, modifier = Modifier.padding(start = 8.dp))
    }
}

/** 8 个预设圆点当快捷入口，色相条做微调，两者改的是同一个值。 */
@Composable
private fun HueField(label: String, hue: Float, onChange: (Float) -> Unit, onFinished: () -> Unit) {
    val dark = isSystemInDarkTheme()
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(label, fontWeight = FontWeight.Medium, fontSize = 14.sp)
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            WidgetPalette.PRESET_HUES.forEach { preset ->
                val selected = abs(preset - hue) < 0.5f
                Box(
                    Modifier
                        .size(30.dp)
                        .clip(CircleShape)
                        .background(Color(WidgetPalette.container(preset, dark)))
                        .border(
                            width = if (selected) 2.dp else 1.dp,
                            color = if (selected) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.outlineVariant,
                            shape = CircleShape
                        )
                        .clickable { onChange(preset); onFinished() },
                    contentAlignment = Alignment.Center
                ) {
                    if (selected) {
                        Icon(Icons.Default.Check, contentDescription = "已选中", tint = Color(WidgetPalette.onContainer(preset, dark)), modifier = Modifier.size(16.dp))
                    }
                }
            }
        }
        HueSlider(hue, onChange, onFinished)
    }
}

private val RAINBOW = (0..6).map { Color.hsv(it * 60f, 1f, 1f) }

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun HueSlider(hue: Float, onChange: (Float) -> Unit, onFinished: () -> Unit) {
    val dark = isSystemInDarkTheme()
    Slider(
        value = hue,
        onValueChange = onChange,
        onValueChangeFinished = onFinished,
        valueRange = 0f..360f,
        modifier = Modifier.fillMaxWidth(),
        thumb = {
            Box(
                Modifier
                    .size(24.dp)
                    .shadow(2.dp, CircleShape)
                    .background(Color(WidgetPalette.container(hue, dark)), CircleShape)
                    .border(2.dp, Color.White, CircleShape)
            )
        },
        track = {
            Box(Modifier.fillMaxWidth().height(14.dp).clip(CircleShape).background(Brush.horizontalGradient(RAINBOW)))
        }
    )
}
