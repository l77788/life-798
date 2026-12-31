package com.water.widget.ui

import com.water.widget.RustCore
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

data class PaymentPartUiState(val label: String, val value: String)

data class WaterBillPaymentUiState(val totalText: String, val parts: List<PaymentPartUiState>)

data class WaterBillLogUiState(
    val id: String,
    val timeText: String,
    val title: String,
    val payment: WaterBillPaymentUiState? = null,
    val loading: Boolean = false,
    val error: String? = null
)

/**
 * 接水消费记录。/bill/lst-owner 只说明有哪些接水账单，
 * 金额与支付明细要逐张从 /bill/view-full 取。
 * 解析失败抛 [IllegalStateException]，message 即界面文案。
 *
 * 列表过滤/去重/排序与支付明细拆分（礼品金/现金/积分抵扣、渠道文案、金额校验）
 * 已迁移到 Rust（`rust/water-core/src/water_bill_log.rs`）；时间文本仍由 Kotlin
 * 用原 `SimpleDateFormat("MM-dd HH:mm", Locale.CHINA)` 预格式化后传入。
 */
object WaterBillLogParser {
    fun list(json: JSONObject?): List<WaterBillLogUiState> {
        val timeTexts = JSONArray()
        val records = json?.optJSONArray("data")
        if (records != null) {
            val fmt = SimpleDateFormat("MM-dd HH:mm", Locale.CHINA)
            for (i in 0 until records.length()) {
                val bill = records.optJSONObject(i)
                timeTexts.put(if (bill == null) "" else fmt.format(Date(occurredAt(bill))))
            }
        }
        val input = JSONObject()
            .put("json", json?.toString() ?: JSONObject.NULL)
            .put("timeTexts", timeTexts)
        val arr = JSONArray(RustCore.waterBillLogList(input.toString()))
        val out = ArrayList<WaterBillLogUiState>(arr.length())
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            out += WaterBillLogUiState(
                id = obj.getString("id"),
                timeText = obj.getString("timeText"),
                title = obj.getString("title")
            )
        }
        return out
    }

    fun payment(json: JSONObject?, billId: String): WaterBillPaymentUiState {
        val obj = JSONObject(RustCore.waterBillLogPayment(json?.toString().orEmpty(), billId))
        val partsArr = obj.optJSONArray("parts") ?: JSONArray()
        val parts = ArrayList<PaymentPartUiState>(partsArr.length())
        for (i in 0 until partsArr.length()) {
            val part = partsArr.getJSONObject(i)
            parts += PaymentPartUiState(part.getString("label"), part.getString("value"))
        }
        return WaterBillPaymentUiState(totalText = obj.getString("totalText"), parts = parts)
    }

    private fun occurredAt(bill: JSONObject): Long {
        val updated = millis(bill.optLong("utime", 0L))
        return if (updated > 0L) updated else millis(bill.optLong("ctime", 0L))
    }

    private fun millis(value: Long) = if (value in 1 until 10_000_000_000L) value * 1000L else value
}
