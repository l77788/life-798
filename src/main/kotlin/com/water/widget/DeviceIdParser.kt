package com.water.widget

/**
 * 将扫码结果或手动输入收敛为可存储的设备编号。
 *
 * 解析规则已迁移到 Rust（`rust/water-core/src/device_id.rs`），本类仅保留 JNI 入口。
 */
object DeviceIdParser {
    fun normalize(raw: String): String = RustCore.deviceIdNormalize(raw)
}
