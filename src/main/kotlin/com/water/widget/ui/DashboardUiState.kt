package com.water.widget.ui

import com.water.widget.Account
import com.water.widget.RustCore
import com.water.widget.TokenValidity
import com.water.widget.WaterEstimate
import org.json.JSONArray
import org.json.JSONObject
import java.util.Calendar

data class DashboardSummaryUiState(
    val accountTitle: String,
    val accountSubtitle: String,
    val scoreTitle: String,
    val scoreSubtitle: String,
    val hasAccount: Boolean,
    val hasAppToken: Boolean,
    val hasDevices: Boolean,
    val accountCount: Int,
    val devices: List<DeviceUiState> = emptyList(),
    val usage: WaterUsageUiState = WaterUsageUiState(),
    /** 设备（用水）登录的检测结果文案，未检测过时回落为"已完成/未完成"。 */
    val appLoginStatusText: String = "未完成"
)

data class DeviceUiState(
    val id: String,
    val name: String,
    val isControlCenterDevice: Boolean = false
)

data class WaterUsageUiState(
    val todayCostText: String = "--",
    val monthCostText: String = "--",
    val yearCostText: String = "--",
    val todayWaterText: String = "--",
    val monthWaterText: String = "--",
    val yearWaterText: String = "--",
    val showWaterEstimate: Boolean = true,
    /** 统计口径说明：哪些记录被计入。 */
    val syncNote: String = "仅统计已获取的记录"
)

data class DashboardAccountUiState(
    val phone: String,
    val title: String,
    val subtitle: String,
    val tokenSummary: String,
    val deviceSummary: String,
    val isCurrent: Boolean
)

/**
 * 主页摘要与账号列表状态推导。纯逻辑（账号标题/登录文案、积分钱包金额、
 * 设备列表、今日/本月/本年用水汇总、账号列表）已迁移到 Rust
 * （`rust/water-core/src/dashboard_ui.rs`）；本对象只负责 JSON/JNI 适配。
 * 本地零点与本地日期键仍由 Android 设备日历计算后传给 Rust。
 */
object DashboardUiStateFactory {
    fun from(
        account: Account?,
        accountCount: Int,
        validScore: Int? = null,
        scoreJson: JSONObject? = null,
        usageOverride: WaterUsageUiState? = null,
        walletBalance: Double? = null,
        waterEstimate: WaterEstimate = WaterEstimate(),
        walletMessage: String? = null,
        appStatus: TokenValidity = TokenValidity.UNCHECKED,
        alipayStatus: TokenValidity = TokenValidity.UNCHECKED
    ): DashboardSummaryUiState {
        val input = JSONObject()
            .put("account", account?.stateJson() ?: JSONObject.NULL)
            .put("accountCount", accountCount)
            .put("validScore", validScore ?: JSONObject.NULL)
            .put("scoreJson", scoreJson?.toString() ?: JSONObject.NULL)
            .put("usageOverride", usageOverride?.toJson() ?: JSONObject.NULL)
            .put("walletBalance", walletBalance ?: JSONObject.NULL)
            .put(
                "waterEstimate",
                JSONObject()
                    .put("visible", waterEstimate.visible)
                    .put("volumeMl", waterEstimate.volumeMl)
                    .put("amountYuan", waterEstimate.amountYuan)
            )
            .put("walletMessage", walletMessage ?: JSONObject.NULL)
            .put("appStatus", appStatus.name)
            .put("alipayStatus", alipayStatus.name)
        if (account != null && usageOverride == null) {
            val now = Calendar.getInstance()
            input.put(
                "todayStartMillis",
                Calendar.getInstance().apply {
                    set(Calendar.HOUR_OF_DAY, 0)
                    set(Calendar.MINUTE, 0)
                    set(Calendar.SECOND, 0)
                    set(Calendar.MILLISECOND, 0)
                }.timeInMillis
            )
            val todayKey = UsageHistoryStore.dayKeyFor(now.timeInMillis)
            input.put("todayMonthPrefix", todayKey.take(7))
            input.put("todayYearPrefix", todayKey.take(4))
        }
        val out = JSONObject(RustCore.dashboardSummaryFrom(input.toString()))
        val devicesJson = out.optJSONArray("devices") ?: JSONArray()
        val devices = ArrayList<DeviceUiState>(devicesJson.length())
        for (i in 0 until devicesJson.length()) {
            val d = devicesJson.optJSONObject(i) ?: continue
            devices.add(
                DeviceUiState(
                    id = d.optString("id", ""),
                    name = d.optString("name", ""),
                    isControlCenterDevice = d.optBoolean("isControlCenterDevice", false)
                )
            )
        }
        val usageObj = out.optJSONObject("usage") ?: JSONObject()
        val usage = WaterUsageUiState(
            todayCostText = usageObj.optString("todayCostText", "--"),
            monthCostText = usageObj.optString("monthCostText", "--"),
            yearCostText = usageObj.optString("yearCostText", "--"),
            todayWaterText = usageObj.optString("todayWaterText", "--"),
            monthWaterText = usageObj.optString("monthWaterText", "--"),
            yearWaterText = usageObj.optString("yearWaterText", "--"),
            showWaterEstimate = usageObj.optBoolean("showWaterEstimate", true),
            syncNote = usageObj.optString("syncNote", "仅统计已获取的记录")
        )
        return DashboardSummaryUiState(
            accountTitle = out.optString("accountTitle", ""),
            accountSubtitle = out.optString("accountSubtitle", ""),
            scoreTitle = out.optString("scoreTitle", "--"),
            scoreSubtitle = out.optString("scoreSubtitle", ""),
            hasAccount = out.optBoolean("hasAccount", account != null),
            hasAppToken = out.optBoolean("hasAppToken", false),
            hasDevices = out.optBoolean("hasDevices", false),
            accountCount = out.optInt("accountCount", accountCount),
            devices = devices,
            usage = usage,
            appLoginStatusText = out.optString("appLoginStatusText", "未完成")
        )
    }

    fun accountsFrom(
        accounts: List<Account>,
        currentPhone: String?,
        loginStatus: (Account, Boolean) -> TokenValidity = { _, _ -> TokenValidity.UNCHECKED }
    ): List<DashboardAccountUiState> {
        val accountItems = JSONArray()
        for (account in accounts) {
            accountItems.put(
                JSONObject()
                    .put("account", account.stateJson())
                    .put("phoneNull", account.phone == null)
                    .put("appStatus", loginStatus(account, true).name)
                    .put("alipayStatus", loginStatus(account, false).name)
            )
        }
        val input = JSONObject()
            .put("accounts", accountItems)
            .put("currentPhone", currentPhone ?: JSONObject.NULL)
        val arr = JSONArray(RustCore.dashboardAccountsFrom(input.toString()))
        val out = ArrayList<DashboardAccountUiState>(arr.length())
        for (i in 0 until arr.length()) {
            val o = arr.optJSONObject(i) ?: continue
            out.add(
                DashboardAccountUiState(
                    phone = o.optString("phone", ""),
                    title = o.optString("title", ""),
                    subtitle = o.optString("subtitle", ""),
                    tokenSummary = o.optString("tokenSummary", ""),
                    deviceSummary = o.optString("deviceSummary", ""),
                    isCurrent = o.optBoolean("isCurrent", false)
                )
            )
        }
        return out
    }

    private fun WaterUsageUiState.toJson(): JSONObject = JSONObject()
        .put("todayCostText", todayCostText)
        .put("monthCostText", monthCostText)
        .put("yearCostText", yearCostText)
        .put("todayWaterText", todayWaterText)
        .put("monthWaterText", monthWaterText)
        .put("yearWaterText", yearWaterText)
        .put("showWaterEstimate", showWaterEstimate)
        .put("syncNote", syncNote)
}
