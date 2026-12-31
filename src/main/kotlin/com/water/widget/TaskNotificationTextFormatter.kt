package com.water.widget

import org.json.JSONArray
import org.json.JSONObject

data class TaskNotificationText(
    val title: String,
    val text: String
)

/**
 * 只负责把结构化任务状态压缩成通知栏可读的单行/双通道摘要。
 *
 * 文案规则已迁移到 Rust（`rust/water-core/src/task_notification.rs`），
 * 本类只负责把 [TaskRunState] 编成 JSON 并解析结果。
 */
object TaskNotificationTextFormatter {
    fun format(state: TaskRunState): TaskNotificationText {
        val lanes = JSONArray()
        for (lane in state.lanes) {
            lanes.put(
                JSONObject()
                    .put("laneId", lane.laneId)
                    .put("accountLabel", lane.accountLabel)
                    .put("currentTask", lane.currentTask)
                    .put("phase", lane.phase.name)
            )
        }
        val input = JSONObject()
            .put("running", state.running)
            .put("totalGained", state.totalGained)
            .put("lastLog", state.logs.lastOrNull() ?: JSONObject.NULL)
            .put("result", state.result.name)
            .put("lanes", lanes)
        val obj = JSONObject(RustCore.taskNotificationFormat(input.toString()))
        return TaskNotificationText(
            title = obj.getString("title"),
            text = obj.getString("text")
        )
    }
}
