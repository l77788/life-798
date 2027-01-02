package com.water.widget

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import com.water.widget.ui.AppearanceScreen
import com.water.widget.ui.WaterTheme

/** 外观设置：界面主题风格 + 桌面小部件的透明度与配色。 */
class AppearanceActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        UI.applySystemBarAppearance(this, ThemeSettings.isDark(this))
        setContent {
            WaterTheme(theme = ThemeSettings.theme(this)) {
                AppearanceScreen(
                    theme = ThemeSettings.theme(this),
                    onThemeSelect = { selected ->
                        if (ThemeSettings.theme(this) != selected) {
                            ThemeSettings.setTheme(this, selected)
                            UI.applySystemBarAppearance(this, ThemeSettings.isDark(this))
                            recreate()
                        }
                    },
                    style = ThemeSettings.widgetStyle(this),
                    onStyleChange = { ThemeSettings.setWidgetStyle(this, it) }
                )
            }
        }
    }
}
