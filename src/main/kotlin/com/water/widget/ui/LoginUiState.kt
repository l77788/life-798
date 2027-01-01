package com.water.widget.ui

import com.water.widget.RustCore
import org.json.JSONObject

enum class LoginPlatform(val title: String, val description: String, val actionLabel: String) {
    APP("App 账号登录", "接水、钱包和积分任务共用这项登录", "完成登录"),
    ALIPAY("App 账号登录", "接水、钱包和积分任务共用这项登录", "完成登录")
}

data class LoginUiState(
    val platform: LoginPlatform,
    val platformTitle: String,
    val platformDescription: String,
    val actionLabel: String,
    val nextHint: String,
    val canLoadCaptcha: Boolean,
    val canSendSms: Boolean,
    val canLogin: Boolean
)

/**
 * 登录页提示与按钮可用状态推导。规则已迁移到 Rust
 * （`rust/water-core/src/login_ui.rs`），本类只保留枚举/数据类与 JSON/JNI 适配。
 */
object LoginUiStateFactory {
    fun from(
        platform: LoginPlatform,
        captchaLoaded: Boolean,
        smsSent: Boolean,
        phone: String,
        graphCode: String,
        smsCode: String
    ): LoginUiState {
        val input = JSONObject()
            .put("platform", platform.name)
            .put("captchaLoaded", captchaLoaded)
            .put("smsSent", smsSent)
            .put("phone", phone)
            .put("graphCode", graphCode)
            .put("smsCode", smsCode)
        val out = JSONObject(RustCore.loginUiStateBuild(input.toString()))
        return LoginUiState(
            platform = platform,
            platformTitle = out.getString("platformTitle"),
            platformDescription = out.getString("platformDescription"),
            actionLabel = out.getString("actionLabel"),
            nextHint = out.getString("nextHint"),
            canLoadCaptcha = out.getBoolean("canLoadCaptcha"),
            canSendSms = out.getBoolean("canSendSms"),
            canLogin = out.getBoolean("canLogin")
        )
    }
}
