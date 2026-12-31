package com.water.widget

import org.json.JSONObject

/**
 * Request identity is explicit; a token's text cannot identify its platform.
 *
 * 任务/签到请求体构造、版本拦截判断、剩余轮次跳过与失败文案脱敏已迁移到
 * Rust（`rust/water-core/src/task_protocol.rs`），本类保留平台身份辅助方法
 * 与 JSON 适配。
 */
object TaskProtocol {
    @JvmStatic fun appType(platform: TaskPlatform) = if (platform == TaskPlatform.APP) "1,1" else "1,5"
    @JvmStatic fun version(platform: TaskPlatform) =
        if (platform == TaskPlatform.APP) OfficialProtocol.APP else OfficialProtocol.MINI_TASK
    /** 统一使用官方 App 通道；支付宝小程序登录已移除。 */
    @Suppress("UNUSED_PARAMETER")
    fun preferredPlatform(account: Account) = TaskPlatform.APP
    /** 读取积分/流水统一使用官方 App 通道。 */
    @Suppress("UNUSED_PARAMETER")
    fun preferredReadPlatform(account: Account) = TaskPlatform.APP
    fun token(account: Account, platform: TaskPlatform): String =
        (if (platform == TaskPlatform.APP) account.appToken else account.token).orEmpty()

    @JvmStatic
    fun missionBody(adId: String, score: Int, platform: TaskPlatform): JSONObject =
        JSONObject(RustCore.taskMissionBody(adId, score, platform.name))

    @JvmStatic
    fun signInBody(adId: String, weekDay: Int, baseScore: Int, platform: TaskPlatform): JSONObject =
        JSONObject(RustCore.taskSignInBody(adId, weekDay, baseScore, platform.name))

    /** 服务端明确返回版本不兼容（如激励视频切至广告平台 SSV 回调后固定报「版本过低」）。 */
    fun isVersionBlockedFailure(json: JSONObject?): Boolean =
        RustCore.taskIsVersionBlockedFailure(json?.toString().orEmpty())

    /** 同一个任务在当前批次里继续尝试剩余轮次也必然失败（版本拦截 / 已达上限 / 已完成）。 */
    fun shouldSkipRemainingRounds(json: JSONObject?): Boolean =
        RustCore.taskShouldSkipRemainingRounds(json?.toString().orEmpty())

    fun failure(json: JSONObject?, error: String?, token: String): String =
        RustCore.taskFailure(json?.toString().orEmpty(), error.orEmpty(), error != null, token)
}
