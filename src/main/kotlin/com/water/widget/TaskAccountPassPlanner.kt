package com.water.widget

import org.json.JSONArray
import org.json.JSONObject

data class TaskMissionKey(val platform: TaskPlatform, val refId: String)

data class TaskPassExecutionSummary(
    val attemptedKeys: Set<TaskMissionKey>,
    val permanentlyFailedKeys: Set<TaskMissionKey>
)

enum class TaskPassStopReason { ALL_COMPLETED, STALLED_OR_BLOCKED, MAX_PASSES_REACHED }

data class TaskFollowUpDecision(
    val shouldContinue: Boolean,
    val nextWork: List<MissionWorkItem>,
    val blockedKeys: Set<TaskMissionKey>,
    val unfinishedCount: Int,
    val stopReason: TaskPassStopReason?
)

/**
 * 多轮任务复查与阻塞键规划。核心逻辑已迁移到 Rust
 * （`rust/water-core/src/task_pass.rs`），本类保留数据类与 JNI/JSON 适配。
 */
object TaskAccountPassPlanner {
    const val MAX_PASSES = 4

    fun countByKey(
        missions: List<PlannedMission>,
        mainCounts: Map<String, Int>,
        appCounts: Map<String, Int>
    ): Map<TaskMissionKey, Int> {
        val arr = JSONArray(
            RustCore.taskPassCountByKey(
                missionsJson(missions),
                countsJson(mainCounts),
                countsJson(appCounts)
            )
        )
        val out = LinkedHashMap<TaskMissionKey, Int>()
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            out[TaskMissionKey(TaskPlatform.valueOf(obj.getString("platform")), obj.getString("refId"))] =
                obj.getInt("count")
        }
        return out
    }

    fun buildRunnableWork(
        missions: List<PlannedMission>,
        mainCounts: Map<String, Int>,
        appCounts: Map<String, Int>,
        blockedKeys: Set<TaskMissionKey> = emptySet(),
        maxItems: Int = 30
    ): List<MissionWorkItem> {
        val raw = RustCore.taskPassBuildRunnableWork(
            missionsJson(missions),
            countsJson(mainCounts),
            countsJson(appCounts),
            keysJson(blockedKeys),
            maxItems
        )
        return parseWork(JSONArray(raw))
    }

    fun decideNextPass(
        completedPass: Int,
        beforeCounts: Map<TaskMissionKey, Int>,
        afterMissions: List<PlannedMission>,
        afterMainCounts: Map<String, Int>,
        afterAppCounts: Map<String, Int>,
        summary: TaskPassExecutionSummary,
        existingBlockedKeys: Set<TaskMissionKey>,
        maxPasses: Int = MAX_PASSES,
        maxItemsPerPass: Int = 30
    ): TaskFollowUpDecision {
        val beforeArr = JSONArray()
        for ((key, count) in beforeCounts) {
            beforeArr.put(keyJson(key).put("count", count))
        }
        val input = JSONObject()
            .put("completedPass", completedPass)
            .put("beforeCounts", beforeArr)
            .put("afterMissions", JSONArray(missionsJson(afterMissions)))
            .put("afterMainCounts", JSONObject(countsJson(afterMainCounts)))
            .put("afterAppCounts", JSONObject(countsJson(afterAppCounts)))
            .put("attemptedKeys", JSONArray(keysJson(summary.attemptedKeys)))
            .put("permanentlyFailedKeys", JSONArray(keysJson(summary.permanentlyFailedKeys)))
            .put("existingBlockedKeys", JSONArray(keysJson(existingBlockedKeys)))
            .put("maxPasses", maxPasses)
            .put("maxItemsPerPass", maxItemsPerPass)
        val obj = JSONObject(RustCore.taskPassDecideNextPass(input.toString()))
        val stopReason = if (obj.isNull("stopReason")) {
            null
        } else {
            TaskPassStopReason.valueOf(obj.getString("stopReason"))
        }
        return TaskFollowUpDecision(
            shouldContinue = obj.getBoolean("shouldContinue"),
            nextWork = parseWork(obj.optJSONArray("nextWork") ?: JSONArray()),
            blockedKeys = parseKeys(obj.optJSONArray("blockedKeys") ?: JSONArray()),
            unfinishedCount = obj.getInt("unfinishedCount"),
            stopReason = stopReason
        )
    }

    private fun missionsJson(missions: List<PlannedMission>): String {
        val arr = JSONArray()
        for (mission in missions) {
            arr.put(
                JSONObject()
                    .put("refId", mission.refId)
                    .put("name", mission.name)
                    .put("score", mission.score)
                    .put("limit", mission.limit)
                    .put("platform", mission.platform.name)
            )
        }
        return arr.toString()
    }

    private fun countsJson(counts: Map<String, Int>): String {
        val obj = JSONObject()
        for ((key, value) in counts) obj.put(key, value)
        return obj.toString()
    }

    private fun keyJson(key: TaskMissionKey): JSONObject =
        JSONObject().put("platform", key.platform.name).put("refId", key.refId)

    private fun keysJson(keys: Collection<TaskMissionKey>): String {
        val arr = JSONArray()
        for (key in keys) arr.put(keyJson(key))
        return arr.toString()
    }

    private fun parseKeys(arr: JSONArray): Set<TaskMissionKey> {
        val out = LinkedHashSet<TaskMissionKey>()
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            out += TaskMissionKey(TaskPlatform.valueOf(obj.getString("platform")), obj.getString("refId"))
        }
        return out
    }

    private fun parseWork(arr: JSONArray): List<MissionWorkItem> {
        val out = ArrayList<MissionWorkItem>(arr.length())
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            out += MissionWorkItem(
                refId = obj.getString("refId"),
                name = obj.getString("name"),
                score = obj.getInt("score"),
                round = obj.getInt("round"),
                total = obj.getInt("total"),
                platform = TaskPlatform.valueOf(obj.getString("platform"))
            )
        }
        return out
    }
}
