package com.water.widget

/**
 * 桌面小部件配色。用户只选色相，饱和度与明度按深浅模式固定，
 * 任何色相下容器与前景的对比度都够用，不需要用户操心。
 *
 * 四组常量反推自原来手写的青色与琥珀色，默认色相下观感与旧版几乎一致。
 * HSV/透明度计算已迁移到 Rust（`rust/water-core/src/widget_palette.rs`，
 * 使用 32 位浮点以匹配 Kotlin Float 运算）；常量与 JNI 封装保留在 Kotlin。
 */
object WidgetPalette {
    const val DEFAULT_DEVICE_HUE = 190f
    const val DEFAULT_TASK_HUE = 42f

    /** 预设色相：青、琥珀、红、橙、绿、蓝、紫、粉 */
    val PRESET_HUES = floatArrayOf(190f, 42f, 0f, 25f, 140f, 215f, 265f, 330f)

    fun container(hue: Float, dark: Boolean): Int =
        RustCore.widgetPaletteContainer(hue.toDouble(), dark)

    fun onContainer(hue: Float, dark: Boolean): Int =
        RustCore.widgetPaletteOnContainer(hue.toDouble(), dark)

    /** 把 0..100 的不透明度写进 alpha 通道。 */
    fun withOpacity(color: Int, percent: Int): Int =
        RustCore.widgetPaletteWithOpacity(color, percent)

    fun hsv(h: Float, s: Float, v: Float): Int =
        RustCore.widgetPaletteHsv(h.toDouble(), s.toDouble(), v.toDouble())
}
