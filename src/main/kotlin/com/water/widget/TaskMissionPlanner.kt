package com.water.widget

import org.json.JSONArray
import org.json.JSONObject

enum class TaskPlatform { MAIN, APP }

data class PlannedMission(
    val refId: String,
    val name: String,
    val score: Int,
    val limit: Int,
    val platform: TaskPlatform
)

data class MissionWorkItem(
    val refId: String,
    val name: String,
    val score: Int,
    val round: Int,
    val total: Int,
    val platform: TaskPlatform
)

object TaskMissionPlanner {
    fun merge(mainMissions: JSONArray?, appMissions: JSONArray?): List<PlannedMission> {
        val arr = JSONArray(RustCore.taskMergeMissions(mainMissions?.toString(), appMissions?.toString()))
        val out = ArrayList<PlannedMission>(arr.length())
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            out += PlannedMission(
                refId = obj.getString("refId"),
                name = obj.getString("name"),
                score = obj.getInt("score"),
                limit = obj.getInt("limit"),
                platform = TaskPlatform.valueOf(obj.getString("platform"))
            )
        }
        return out
    }

    /**
     * 过滤与拆轮规则已迁移到 Rust（`rust/water-core/src/mission.rs`）：
     * 官方 3.1.11 起激励视频任务 1705776998 需广告平台 SSV 回调发分，直接跳过；
     * 名称含「免费权益 / 借贷 / 贷款」的任务同样过滤。
     */
    fun buildWork(missions: List<PlannedMission>, doneCount: Map<String, Int>, maxItems: Int = 30): List<MissionWorkItem> {
        val missionsJson = JSONArray()
        for (mission in missions) {
            missionsJson.put(
                JSONObject()
                    .put("refId", mission.refId)
                    .put("name", mission.name)
                    .put("score", mission.score)
                    .put("limit", mission.limit)
                    .put("platform", mission.platform.name)
            )
        }
        val countsJson = JSONObject()
        for ((refId, count) in doneCount) countsJson.put(refId, count)
        val arr = JSONArray(RustCore.taskBuildWork(missionsJson.toString(), countsJson.toString(), maxItems))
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
