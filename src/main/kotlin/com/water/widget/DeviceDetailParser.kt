package com.water.widget

import org.json.JSONObject

/** 从 /ui/app/dev/home/1 响应中提取的设备展示信息。 */
data class DeviceLookupInfo(
    val id: String,
    val name: String,
    val location: String = ""
)

/**
 * 设备展示信息解析。解析与错误文案逻辑已迁移到 Rust
 * （`rust/water-core/src/device_detail.rs`），本类只做 JNI 适配。
 */
object DeviceDetailParser {
    fun parse(json: JSONObject?, fallbackId: String): DeviceLookupInfo? {
        val raw = RustCore.deviceDetailParse(json?.toString().orEmpty(), fallbackId) ?: return null
        val obj = JSONObject(raw)
        return DeviceLookupInfo(
            id = obj.getString("id"),
            name = obj.getString("name"),
            location = obj.optString("location", "")
        )
    }

    fun errorMessage(json: JSONObject?, err: String?): String =
        RustCore.deviceDetailErrorMessage(json?.toString().orEmpty(), err.orEmpty())
}
