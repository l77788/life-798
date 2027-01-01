package com.water.widget.ui

import com.water.widget.Account
import com.water.widget.RustCore
import com.water.widget.TaskLaneState
import com.water.widget.TaskRunResult
import org.json.JSONArray
import org.json.JSONObject

data class TaskUiState(
    val totalAccounts: Int,
    val runnableAccounts: Int,
    val dualPlatformAccounts: Int,
    val running: Boolean,
    val totalGainedText: String,
    val canRun: Boolean,
    val summary: String,
    val logs: List<String>,
    val hasFailures: Boolean,
    val lanes: List<TaskLaneState> = emptyList(),
    val result: TaskRunResult = TaskRunResult.NONE,
    val accountLabels: Map<String, String> = emptyMap()
)

/**
 * 任务页面展示状态推导。可运行账号数、启动条件、摘要文案、失败标记与
 * 账号显示名映射已迁移到 Rust（`rust/water-core/src/task_ui.rs`）。
 */
object TaskUiStateFactory {
    fun from(
        accounts: List<Account>,
        running: Boolean,
        totalGained: Int,
        logs: List<String>,
        lanes: List<TaskLaneState> = emptyList(),
        result: TaskRunResult = TaskRunResult.NONE
    ): TaskUiState {
        val accountsJson = JSONArray()
        for (account in accounts) {
            accountsJson.put(
                JSONObject()
                    .put("phone", account.phone.orEmpty())
                    .put("name", account.name.orEmpty())
                    .put("token", account.token.orEmpty())
                    .put("appToken", account.appToken.orEmpty())
            )
        }
        val logsJson = JSONArray()
        for (line in logs) logsJson.put(line)
        val input = JSONObject()
            .put("accounts", accountsJson)
            .put("running", running)
            .put("totalGained", totalGained)
            .put("logs", logsJson)
        val out = JSONObject(RustCore.taskUiStateBuild(input.toString()))
        val labelsObj = out.optJSONObject("accountLabels") ?: JSONObject()
        val labels = LinkedHashMap<String, String>()
        val keys = labelsObj.keys()
        while (keys.hasNext()) {
            val key = keys.next()
            labels[key] = labelsObj.optString(key, "")
        }
        return TaskUiState(
            totalAccounts = out.getInt("totalAccounts"),
            runnableAccounts = out.getInt("runnableAccounts"),
            dualPlatformAccounts = out.getInt("dualPlatformAccounts"),
            running = out.getBoolean("running"),
            totalGainedText = out.getString("totalGainedText"),
            canRun = out.getBoolean("canRun"),
            summary = out.getString("summary"),
            logs = logs,
            hasFailures = out.getBoolean("hasFailures"),
            lanes = lanes,
            result = result,
            accountLabels = labels
        )
    }
}
