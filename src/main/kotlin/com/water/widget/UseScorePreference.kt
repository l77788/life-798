package com.water.widget

import android.content.Context
import androidx.core.content.edit
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow

/**
 * 服务端账号偏好「使用积分」的本地镜像。
 *
 * 官方链路：POST /acc/upt {useScore:0|1}，服务端在结算时据此自动抵扣积分；
 * 它不是积分余额，也不改 dev/start 的 ptype。
 *
 * 设计约束：
 * - 本地状态记录用户期望值，写完必须读回确认才算生效；
 * - 读回不符时以服务端实际值为准，不谎报成功；
 * - 每个账号独立保存，避免切换账号后串偏好。
 */
object UseScorePreference {
    private const val PREFS = "use_score_preference"
    private const val KEY_ENABLED = "enabled"
    private const val KEY_CONFIRMED = "confirmed"

    /** 新账号默认开启积分抵扣。@JvmField 供 Java 侧读取。 */
    @JvmField val DEFAULT_ENABLED = true

    private val mutableRevision = MutableStateFlow(0L)
    val revision = mutableRevision.asStateFlow()

    /** 状态仅用于 UI 展示与启动前核对；真实基准始终以服务端 master.account.useScore 为准。 */
    data class Status(val enabled: Boolean, val confirmed: Boolean)

    fun accountKey(account: Account?): String =
        account?.phone?.takeIf { it.isNotBlank() }
            ?: account?.uid?.takeIf { it.isNotBlank() }
            ?: ""

    fun read(context: Context, accountKey: String): Status {
        val prefs = context.getSharedPreferences("$PREFS.$accountKey", Context.MODE_PRIVATE)
        return Status(
            enabled = prefs.getBoolean(KEY_ENABLED, DEFAULT_ENABLED),
            confirmed = prefs.getBoolean(KEY_CONFIRMED, false)
        )
    }

    fun markEnabled(context: Context, accountKey: String, enabled: Boolean, confirmed: Boolean) {
        if (accountKey.isBlank()) return
        context.getSharedPreferences("$PREFS.$accountKey", Context.MODE_PRIVATE).edit {
            putBoolean(KEY_ENABLED, enabled)
            putBoolean(KEY_CONFIRMED, confirmed)
        }
        mutableRevision.value += 1
    }

    /**
     * 根据服务端读回值修正本地状态。
     * 读回值缺失（null）不能当作已确认，也不改变期望值。
     */
    fun reconcile(context: Context, accountKey: String, serverValue: Int?): Status {
        val current = read(context, accountKey)
        val out = org.json.JSONObject(
            RustCore.useScoreReconcile(
                current.enabled, current.confirmed, accountKey.isBlank(), serverValue
            )
        )
        val synced = Status(enabled = out.getBoolean("enabled"), confirmed = out.getBoolean("confirmed"))
        if (out.getBoolean("changed")) {
            markEnabled(context, accountKey, synced.enabled, synced.confirmed)
        }
        return synced
    }
}

/**
 * 写入 useScore 前后的状态机，抽成纯逻辑便于单测。
 */
object UseScoreSync {
    enum class Outcome { ALREADY_ON, ENABLED, FAILED }

    fun evaluateWrite(json: org.json.JSONObject?): Boolean =
        json != null && RustCore.useScoreEvaluateWrite(json.toString())

    fun evaluateRead(json: org.json.JSONObject?): Int? =
        if (json == null) null else RustCore.useScoreEvaluateRead(json.toString())

    fun decide(serverBefore: Int?, desired: Boolean): Boolean =
        RustCore.useScoreDecide(serverBefore, desired)

    fun outcome(writeOk: Boolean, serverAfter: Int?, desired: Boolean): Outcome =
        Outcome.valueOf(RustCore.useScoreOutcome(writeOk, serverAfter, desired))
}
