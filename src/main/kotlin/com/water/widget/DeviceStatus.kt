package com.water.widget

import org.json.JSONObject

/**
 * 设备业务状态（DeviceInfo.gene.status）。
 *
 * 0 关闭 / 1 开机 / 2 异常 / 10 运行中 / 20 冲水中 / 30 准备中 / 99 锁定（待机）/ 98 强制禁用。
 * 对水机而言，只有 99 才是可再次启动的待机态；1/30/10/20 都属于“已启动”。
 *
 * 状态判定与响应解析已迁移到 Rust（`rust/water-core/src/device_status.rs`）。
 */
object DeviceStatus {
    const val OFF: Int = 0
    const val ON: Int = 1
    const val ERROR: Int = 2
    const val WORK: Int = 10
    const val FLUSH: Int = 20
    const val PREPARE: Int = 30
    const val LOCKED: Int = 99
    const val FORCE_LOCKED: Int = 98

    /** 水机“正在使用/准备中”的判定，用于决定是否继续轮询。 */
    fun isInUse(status: Int?): Boolean = RustCore.deviceStatusIsInUse(status)

    /** 设备侧是否已回到可再次启动的待机态。 */
    fun isStandby(status: Int?): Boolean = RustCore.deviceStatusIsStandby(status)

    /** 异常态：不应继续等待自动结束，也不应据此判断已停止。 */
    fun isAbnormal(status: Int?): Boolean = RustCore.deviceStatusIsAbnormal(status)
}

data class DeviceStatusSnapshot(
    val id: String,
    val status: Int?,
    val networkStatus: Int?
)

/**
 * 解析 GET /ui/app/dev/status 的局部响应。
 * device 只有 id/status/gene/subs/ext；缺字段时返回 null，调用方保持上一状态。
 *
 * 解析规则已迁移到 Rust，本类只做 JNI/JSON 适配。
 */
object DeviceStatusParser {
    fun parse(json: JSONObject?, expectedDid: String): DeviceStatusSnapshot? {
        val raw = RustCore.deviceStatusParse(json?.toString().orEmpty(), expectedDid) ?: return null
        val obj = JSONObject(raw)
        return DeviceStatusSnapshot(
            id = obj.getString("id"),
            status = if (obj.isNull("status")) null else obj.getInt("status"),
            networkStatus = if (obj.isNull("networkStatus")) null else obj.getInt("networkStatus")
        )
    }
}
