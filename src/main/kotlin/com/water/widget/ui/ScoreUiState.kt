package com.water.widget.ui

import com.water.widget.Account
import com.water.widget.RustCore
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

data class ScoreUiState(
    val accountName: String,
    val validScore: Int,
    val totalScore: Int,
    val validMoneyText: String,
    val totalMoneyText: String,
    val logs: List<ScoreLogUiState>,
    val isReady: Boolean,
    val message: String,
    val bills: List<WaterBillLogUiState> = emptyList(),
    val billLoading: Boolean = false,
    val billMessage: String = "",
    /** 已加载到第几页（服务端从 0 开始）；-1 表示还没加载过。 */
    val billPage: Int = -1,
    val hasMoreBills: Boolean = false
)

data class ScoreLogUiState(
    val timeText: String,
    val scoreText: String,
    val title: String,
    val isIncome: Boolean
)

/**
 * 积分看板状态推导。积分摘要、流水解析、收入/支出方向判定、标题清理与金额文案
 * 已迁移到 Rust（`rust/water-core/src/score_ui.rs`）；时间文本仍由 Kotlin 用原
 * `SimpleDateFormat("MM-dd HH:mm", Locale.CHINA)` 预格式化后传入，保持设备时区一致。
 */
object ScoreUiStateFactory {
    fun loading(account: Account): ScoreUiState =
        build(account, "loading", null, null, null)

    fun from(
        account: Account,
        missionJson: JSONObject?,
        scoreJson: JSONObject?,
        error: String?
    ): ScoreUiState = build(account, "from", missionJson, scoreJson, error)

    private fun build(
        account: Account,
        mode: String,
        missionJson: JSONObject?,
        scoreJson: JSONObject?,
        error: String?
    ): ScoreUiState {
        val timeTexts = JSONArray()
        if (mode == "from" && scoreJson != null) {
            val records = scoreJson.optJSONArray("data")
            val format = SimpleDateFormat("MM-dd HH:mm", Locale.CHINA)
            if (records != null) {
                for (i in 0 until minOf(records.length(), 20)) {
                    val item = records.optJSONObject(i)
                    timeTexts.put(
                        if (item == null) "" else format.format(Date(item.optLong("ctime", 0L)))
                    )
                }
            }
        }
        val input = JSONObject()
            .put("mode", mode)
            .put("accountName", account.name.orEmpty())
            .put("accountPhone", account.phone.orEmpty())
            .put("error", error ?: JSONObject.NULL)
            .put("missionJson", if (mode == "from") (missionJson?.toString() ?: JSONObject.NULL) else JSONObject.NULL)
            .put("scoreJson", if (mode == "from") (scoreJson?.toString() ?: JSONObject.NULL) else JSONObject.NULL)
            .put("timeTexts", timeTexts)
        return parse(JSONObject(RustCore.scoreUiStateBuild(input.toString())))
    }

    private fun parse(obj: JSONObject): ScoreUiState {
        val logsArr = obj.optJSONArray("logs") ?: JSONArray()
        val logs = ArrayList<ScoreLogUiState>(logsArr.length())
        for (i in 0 until logsArr.length()) {
            val item = logsArr.getJSONObject(i)
            logs += ScoreLogUiState(
                timeText = item.getString("timeText"),
                scoreText = item.getString("scoreText"),
                title = item.getString("title"),
                isIncome = item.getBoolean("isIncome")
            )
        }
        return ScoreUiState(
            accountName = obj.getString("accountName"),
            validScore = obj.getInt("validScore"),
            totalScore = obj.getInt("totalScore"),
            validMoneyText = obj.getString("validMoneyText"),
            totalMoneyText = obj.getString("totalMoneyText"),
            logs = logs,
            isReady = obj.getBoolean("isReady"),
            message = obj.getString("message")
        )
    }
}
