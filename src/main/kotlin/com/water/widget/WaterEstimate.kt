package com.water.widget

/**
 * 预计饮水量估算。水量格式化（含与 Java `String.format` 一致的 HALF_UP
 * 舍入）已迁移到 Rust（`rust/water-core/src/water_estimate.rs`）。
 */
data class WaterEstimate(
    val visible: Boolean = true,
    val amountYuan: Double = 0.16,
    val volumeMl: Double = 500.0
) {
    fun waterText(scoreEquivalent: Int): String =
        RustCore.waterEstimateText(scoreEquivalent, volumeMl, amountYuan)
}
