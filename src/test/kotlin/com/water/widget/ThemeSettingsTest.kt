package com.water.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ThemeSettingsTest {
    @Test fun defaultThemeIsBrightSunny() {
        assertEquals(AppVisualTheme.SUNNY, AppVisualTheme.fromStorage(null))
        assertEquals("暖灯冬日", AppVisualTheme.DEFAULT.label)
        assertFalse(AppVisualTheme.SUNNY.isDark)
        assertTrue(AppVisualTheme.SUNNY.storageValue.isNotBlank())
    }

    @Test fun storedThemeValuesRoundTripAndUnknownFallsBackToSunny() {
        AppVisualTheme.entries.forEach { theme ->
            assertEquals(theme, AppVisualTheme.fromStorage(theme.storageValue))
        }
        assertEquals(AppVisualTheme.SUNNY, AppVisualTheme.fromStorage("unknown-theme"))
        assertEquals(AppVisualTheme.SUNNY, AppVisualTheme.fromStorage(""))
        assertTrue(AppVisualTheme.LIVEHOUSE.isDark)
        assertFalse(AppVisualTheme.LIVEHOUSE == AppVisualTheme.SUNNY)
    }
}
