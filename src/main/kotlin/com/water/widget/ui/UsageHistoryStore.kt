package com.water.widget.ui

import android.content.Context
import com.water.widget.RustCore
import com.water.widget.WaterConsumption
import com.water.widget.WaterEstimate
import com.water.widget.WaterUsageSettings
import org.json.JSONObject
import java.security.MessageDigest
import java.util.Calendar
import java.util.Locale

/**
 * 将服务端当前可见的积分流水与本地确认的设备账单合并到日汇总。
 * 服务端缩短流水窗口时，已经记录到本地的历史不会随之减少。
 *
 * 账本核心（去重、撤销旧误计、账单差额补记、按日汇总与 UI 文案）已迁移到
 * Rust（`rust/water-core/src/usage_ledger.rs`），本对象只负责 SharedPreferences
 * 持久化与账户 key 摘要。
 */
object UsageHistoryStore {
    private const val PREFS = "usage_history_v1"

    fun mergeAndRead(context: Context, accountKey: String, scoreJson: JSONObject?): WaterUsageUiState {
        val estimate = WaterUsageSettings.read(context)
        if (accountKey.isBlank()) return WaterUsageUiState(showWaterEstimate = estimate.visible)
        return edit(context, accountKey) { it.merge(scoreJson) }.toUiState(estimate = estimate)
    }

    fun record(context: Context, accountKey: String, consumption: WaterConsumption) {
        if (accountKey.isBlank()) return
        edit(context, accountKey) {
            it.recordLocal(consumption.historyKey, consumption.occurredAt, consumption.scoreEquivalent)
        }
    }

    /** 还没按账单合计入账的账单 id，首页据此只补拉缺的那几张。 */
    fun missingBillIds(context: Context, accountKey: String, billIds: List<String>): List<String> {
        if (accountKey.isBlank()) return emptyList()
        val ledger = edit(context, accountKey) { false }
        return billIds.filterNot { ledger.hasBillTotal("bill:id:$it") }
    }

    fun markBillWithoutCharge(context: Context, accountKey: String, billId: String) {
        if (accountKey.isBlank()) return
        edit(context, accountKey) { it.markBillWithoutCharge("bill:id:$billId") }
    }

    private fun edit(
        context: Context,
        accountKey: String,
        change: (UsageHistoryLedger) -> Boolean
    ): UsageHistoryLedger {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val key = "account_${digest(accountKey)}"
        val ledger = UsageHistoryLedger.fromJson(
            runCatching { JSONObject(prefs.getString(key, "{}").orEmpty()) }.getOrDefault(JSONObject())
        )
        if (change(ledger)) {
            prefs.edit().putString(key, ledger.toJson().toString()).apply()
        }
        return ledger
    }

    private fun digest(value: String): String = MessageDigest.getInstance("SHA-256")
        .digest(value.toByteArray(Charsets.UTF_8))
        .joinToString("") { "%02x".format(it) }

    /** 本地时区日期键（yyyy-MM-dd），由 Rust 账本通过 JNI 回调。 */
    @JvmStatic
    fun dayKeyFor(timeMillis: Long): String {
        val date = Calendar.getInstance().apply { timeInMillis = timeMillis }
        return String.format(
            Locale.ROOT,
            "%04d-%02d-%02d",
            date.get(Calendar.YEAR),
            date.get(Calendar.MONTH) + 1,
            date.get(Calendar.DAY_OF_MONTH)
        )
    }
}

/**
 * 已入账账本的轻量适配器：状态保存在 JSON 字符串中，核心逻辑在 Rust。
 */
internal class UsageHistoryLedger() {
    private var state: String = "{}"

    fun merge(scoreJson: JSONObject?): Boolean {
        if (scoreJson == null) return false
        val out = JSONObject(RustCore.usageLedgerMerge(state, scoreJson.toString()))
        state = out.getJSONObject("state").toString()
        return out.getBoolean("changed")
    }

    fun recordLocal(historyKey: String, time: Long, amount: Int): Boolean {
        val out = JSONObject(RustCore.usageLedgerRecordLocal(state, historyKey, time, amount))
        state = out.getJSONObject("state").toString()
        return out.getBoolean("changed")
    }

    fun hasBillTotal(billKey: String): Boolean =
        RustCore.usageLedgerHasBillTotal(state, billKey)

    /** 账单没有产生扣费（启动后没接水）：只登记，免得首页每次都重新拉它的详情。 */
    fun markBillWithoutCharge(billKey: String): Boolean {
        val out = JSONObject(RustCore.usageLedgerMarkBillWithoutCharge(state, billKey))
        state = out.getJSONObject("state").toString()
        return out.getBoolean("changed")
    }

    fun toUiState(
        now: Calendar = Calendar.getInstance(),
        estimate: WaterEstimate = WaterEstimate()
    ): WaterUsageUiState {
        val todayKey = UsageHistoryStore.dayKeyFor(now.timeInMillis)
        val monthPrefix = String.format(
            Locale.ROOT, "%04d-%02d", now.get(Calendar.YEAR), now.get(Calendar.MONTH) + 1
        )
        val yearPrefix = String.format(Locale.ROOT, "%04d", now.get(Calendar.YEAR))
        val out = JSONObject(
            RustCore.usageLedgerToUiState(
                state, todayKey, monthPrefix, yearPrefix,
                estimate.visible, estimate.volumeMl, estimate.amountYuan
            )
        )
        if (!out.optBoolean("hasData", false)) {
            return WaterUsageUiState(showWaterEstimate = estimate.visible)
        }
        return WaterUsageUiState(
            todayCostText = out.getString("todayCostText"),
            monthCostText = out.getString("monthCostText"),
            yearCostText = out.getString("yearCostText"),
            todayWaterText = out.getString("todayWaterText"),
            monthWaterText = out.getString("monthWaterText"),
            yearWaterText = out.getString("yearWaterText"),
            showWaterEstimate = estimate.visible
        )
    }

    fun toJson(): JSONObject = JSONObject(state)

    companion object {
        fun fromJson(json: JSONObject): UsageHistoryLedger {
            val ledger = UsageHistoryLedger()
            ledger.state = json.toString()
            return ledger
        }
    }
}
