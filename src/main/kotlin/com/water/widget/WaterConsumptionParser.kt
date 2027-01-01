package com.water.widget

import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale
import kotlin.math.roundToInt

/**
 * 从积分流水/账单中识别一次饮水消费。
 *
 * 服务端当前没有返回可靠的出水毫升数字，因此水量按 WaterEstimate 的统一比例估算，
 * 默认 160 积分约等于 500 ml（与旧硬编码公式输出一致）。
 */
data class WaterConsumption(
    val spentScore: Int,
    val occurredAt: Long,
    val paymentYuan: Double? = null,
    val historyKey: String
) {
    val scoreEquivalent: Int
        get() = if (spentScore > 0) {
            spentScore
        } else {
            ((paymentYuan ?: 0.0) * 1000).roundToInt()
        }

    val moneyText: String
        get() = "¥${String.format(Locale.CHINA, "%.2f", paymentYuan ?: spentScore / 1000.0)}"

    /** 按统一比例（默认 160 积分 ≈ 500 ml）估算的水量文本；需要自定义比例时调用 WaterEstimate.waterText。 */
    val estimatedWaterText: String
        get() = WaterEstimate().waterText(scoreEquivalent)
}

private fun parseConsumption(raw: String?): WaterConsumption? {
    if (raw == null) return null
    val obj = JSONObject(raw)
    return WaterConsumption(
        spentScore = obj.getInt("spentScore"),
        occurredAt = obj.getLong("occurredAt"),
        paymentYuan = if (obj.isNull("paymentYuan")) null else obj.getDouble("paymentYuan"),
        historyKey = obj.getString("historyKey")
    )
}

private fun parseStringSet(raw: String): Set<String> {
    val arr = JSONArray(raw)
    val out = LinkedHashSet<String>()
    for (i in 0 until arr.length()) out += arr.getString(i)
    return out
}

/**
 * 饮水账单识别、结算信号与金额解析。
 *
 * 规则已迁移到 Rust（`rust/water-core/src/water_consumption.rs`），
 * 本类只保留 JNI/JSON 适配与 [WaterConsumption] 展示属性。
 */
object WaterBillParser {
    /** 官方 PaymentType 枚举中可用于设备消费结算的支付渠道码。 */
    fun isSupportedPaymentType(type: Int): Boolean =
        RustCore.waterBillIsSupportedPaymentType(type)

    fun isWaterBillRecord(record: JSONObject): Boolean =
        RustCore.waterBillIsWaterBillRecord(record.toString())

    fun recordKeys(billJson: JSONObject?): Set<String> =
        parseStringSet(RustCore.waterBillRecordKeys(billJson?.toString().orEmpty()))

    @JvmOverloads
    fun latestSince(
        billJson: JSONObject?,
        sinceMillis: Long,
        expectedDeviceId: String = "",
        excludedRecordKeys: Set<String> = emptySet(),
        includeZero: Boolean = false
    ): WaterConsumption? = parseConsumption(
        RustCore.waterBillLatestSince(
            billJson?.toString().orEmpty(),
            sinceMillis,
            expectedDeviceId,
            excludedRecordKeys,
            includeZero
        )
    )

    /**
     * 解析 /bill/view-full 的单张账单。账单列表不一定带积分抵扣字段，
     * 列表上金额为 0 的已结算账单要靠这里补出真实花费。
     */
    @JvmOverloads
    fun fromViewFull(
        viewJson: JSONObject?,
        billId: String,
        sinceMillis: Long,
        expectedDeviceId: String = "",
        includeZero: Boolean = false
    ): WaterConsumption? = parseConsumption(
        RustCore.waterBillFromViewFull(
            viewJson?.toString().orEmpty(),
            billId,
            sinceMillis,
            expectedDeviceId,
            includeZero
        )
    )

    /**
     * 监测开始后是否出现了新的已结算账单。
     *
     * 只回答「本次会话结束了没有」，不看金额：启动后没实际接水时 payment 是 0，
     * 列表上的积分抵扣也可能读不到，光靠 [latestSince] 会一直轮询到十分钟超时。
     */
    fun hasSettledRecordSince(
        billJson: JSONObject?,
        sinceMillis: Long,
        expectedDeviceId: String = "",
        excludedRecordKeys: Set<String> = emptySet()
    ): Boolean = settledBillIdSince(billJson, sinceMillis, expectedDeviceId, excludedRecordKeys) != null

    /** 本次会话新结算账单的 id（账单无 id 时为空串）；没有则返回 null。 */
    fun settledBillIdSince(
        billJson: JSONObject?,
        sinceMillis: Long,
        expectedDeviceId: String = "",
        excludedRecordKeys: Set<String> = emptySet()
    ): String? = RustCore.waterBillSettledIdSince(
        billJson?.toString().orEmpty(),
        sinceMillis,
        expectedDeviceId,
        excludedRecordKeys
    )
}

/**
 * 积分流水中的饮水消费识别。规则已迁移到 Rust
 * （`rust/water-core/src/water_consumption.rs`）。
 */
object WaterConsumptionParser {
    fun recordKeys(scoreJson: JSONObject?): Set<String> =
        parseStringSet(RustCore.waterConsumptionRecordKeys(scoreJson?.toString().orEmpty()))

    fun latestSince(
        scoreJson: JSONObject?,
        sinceMillis: Long,
        expectedDeviceId: String = "",
        excludedRecordKeys: Set<String> = emptySet()
    ): WaterConsumption? = parseConsumption(
        RustCore.waterConsumptionLatestSince(
            scoreJson?.toString().orEmpty(),
            sinceMillis,
            expectedDeviceId,
            excludedRecordKeys
        )
    )
}
