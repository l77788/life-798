package com.water.widget

import org.json.JSONArray
import org.json.JSONObject

data class DailySignInRule(
    val weekMask: Int,
    val score: Int,
    val description: String
)

data class DailySignInReward(
    val score: Int,
    val description: String
)

data class DailySignInPlan(
    val weekDay: Int,
    val adId: String,
    val alreadySigned: Boolean,
    val newWeek: Int,
    val baseScore: Int,
    val bonusScore: Int,
    val totalScore: Int,
    val rewards: List<DailySignInReward>
) {
    val shouldSignIn: Boolean
        get() = adId.isNotBlank() && !alreadySigned
}

/**
 * 每日签到与连签奖励规划。核心规则已迁移到 Rust
 * （`rust/water-core/src/daily_sign_in.rs`），本类只负责 JNI 入参/结果适配。
 */
object DailySignInPlanner {
    fun plan(
        weekMask: Int,
        weekDay: Int,
        adId: String?,
        score: Int,
        rules: List<DailySignInRule> = emptyList()
    ): DailySignInPlan {
        val rulesJson = JSONArray()
        for (rule in rules) {
            rulesJson.put(
                JSONObject()
                    .put("weekMask", rule.weekMask)
                    .put("score", rule.score)
                    .put("description", rule.description)
            )
        }
        val obj = JSONObject(
            RustCore.dailySignInPlan(weekMask, weekDay, adId.orEmpty(), score, rulesJson.toString())
        )
        val rewardArray = obj.optJSONArray("rewards") ?: JSONArray()
        val rewards = ArrayList<DailySignInReward>(rewardArray.length())
        for (i in 0 until rewardArray.length()) {
            val reward = rewardArray.getJSONObject(i)
            rewards += DailySignInReward(
                score = reward.getInt("score"),
                description = reward.getString("description")
            )
        }
        return DailySignInPlan(
            weekDay = obj.getInt("weekDay"),
            adId = obj.getString("adId"),
            alreadySigned = obj.getBoolean("alreadySigned"),
            newWeek = obj.getInt("newWeek"),
            baseScore = obj.getInt("baseScore"),
            bonusScore = obj.getInt("bonusScore"),
            totalScore = obj.getInt("totalScore"),
            rewards = rewards
        )
    }
}
