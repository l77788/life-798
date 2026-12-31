package com.water.widget

import org.json.JSONArray
import org.json.JSONObject

/**
 * 将账户划分为可并发运行的执行通道。
 * 任意两个属于同一账户、共享 uid、主 Token 或 App Token 的记录会被放入同一通道，通道内按原顺序串行执行。
 *
 * 并查集分组逻辑已迁移到 Rust（`rust/water-core/src/account_planner.rs`），
 * Kotlin 侧只负责账户字段编解码与对象映射。
 */
data class AccountExecutionLane(val accounts: List<Account>)

object AccountExecutionPlanner {
    fun plan(accounts: List<Account>): List<AccountExecutionLane> {
        if (accounts.isEmpty()) return emptyList()
        val input = JSONArray()
        for (account in accounts) {
            input.put(
                JSONObject()
                    .put("phone", account.phone ?: JSONObject.NULL)
                    .put("uid", account.uid ?: JSONObject.NULL)
                    .put("token", account.token ?: JSONObject.NULL)
                    .put("appToken", account.appToken ?: JSONObject.NULL)
            )
        }
        val lanes = JSONArray(RustCore.accountExecutionPlan(input.toString()))
        val out = ArrayList<AccountExecutionLane>(lanes.length())
        for (i in 0 until lanes.length()) {
            val indices = lanes.getJSONArray(i)
            val laneAccounts = ArrayList<Account>(indices.length())
            for (j in 0 until indices.length()) {
                laneAccounts += accounts[indices.getInt(j)]
            }
            out += AccountExecutionLane(laneAccounts)
        }
        return out
    }
}
