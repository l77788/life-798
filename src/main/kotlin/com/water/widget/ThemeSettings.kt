package com.water.widget

import android.content.Context
import android.content.SharedPreferences

/**
 * 用户可选的界面主题风格，全部页面共用。
 *
 * - [LIVEHOUSE]：暗色 live-house 液态玻璃（「孤独摇滚」暗夜舞台主题，四人舞台合影）
 * - [SUNNY]：明亮暖冬奶油液态玻璃（「孤独摇滚」暖灯冬日主题，店门暖灯四人合影）
 *
 * 修改后由宿主 Activity 重建（recreate）立即生效；选择保存在本机。
 */
enum class AppVisualTheme(
    val storageValue: String,
    val label: String,
    val tagline: String
) {
    SUNNY("sunny", "暖灯冬日", "明亮暖冬 · 店门暖灯与四人合影"),
    LIVEHOUSE("livehouse", "暗夜舞台", "暗色 live-house · 四人舞台合影与液态玻璃");

    val isDark: Boolean get() = this == LIVEHOUSE

    companion object {
    /** 新安装默认使用明亮系「暖灯冬日」；老用户已保存的选择保持不变。 */
        val DEFAULT: AppVisualTheme = SUNNY

        fun fromStorage(value: String?): AppVisualTheme =
            entries.firstOrNull { it.storageValue == value } ?: DEFAULT
    }
}

/** 桌面小部件的用户样式：背景不透明度 0..100，两个按钮各一个色相 0..360。 */
data class WidgetStyle(
    val opacity: Int = 100,
    val deviceHue: Float = WidgetPalette.DEFAULT_DEVICE_HUE,
    val taskHue: Float = WidgetPalette.DEFAULT_TASK_HUE
)

object ThemeSettings {
    private const val PREFS = "appearance_settings"
    private const val KEY_VISUAL_THEME = "visual_theme"
    private const val KEY_WIDGET_OPACITY = "widget_opacity"
    private const val KEY_WIDGET_DEVICE_HUE = "widget_device_hue"
    private const val KEY_WIDGET_TASK_HUE = "widget_task_hue"

    private fun prefs(context: Context): SharedPreferences =
        context.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    /** 当前界面主题风格；尚未选择过的用户默认使用明亮系「暖灯冬日」。 */
    fun theme(context: Context): AppVisualTheme = AppVisualTheme.fromStorage(
        prefs(context).getString(KEY_VISUAL_THEME, AppVisualTheme.DEFAULT.storageValue)
    )

    fun setTheme(context: Context, theme: AppVisualTheme) {
        prefs(context).edit().putString(KEY_VISUAL_THEME, theme.storageValue).apply()
    }

    /** 状态栏 / 导航栏是否使用深色底与浅色图标。 */
    fun isDark(context: Context): Boolean = theme(context).isDark

    fun widgetStyle(context: Context): WidgetStyle = prefs(context).let {
        WidgetStyle(
            opacity = it.getInt(KEY_WIDGET_OPACITY, 100),
            deviceHue = it.getFloat(KEY_WIDGET_DEVICE_HUE, WidgetPalette.DEFAULT_DEVICE_HUE),
            taskHue = it.getFloat(KEY_WIDGET_TASK_HUE, WidgetPalette.DEFAULT_TASK_HUE)
        )
    }

    /** 保存后顺手刷新桌面，设置页里改完立刻能看到。 */
    fun setWidgetStyle(context: Context, style: WidgetStyle) {
        prefs(context).edit()
            .putInt(KEY_WIDGET_OPACITY, style.opacity)
            .putFloat(KEY_WIDGET_DEVICE_HUE, style.deviceHue)
            .putFloat(KEY_WIDGET_TASK_HUE, style.taskHue)
            .apply()
        WidgetSupport.refreshAll(context)
    }
}
