package com.water.widget

/**
 * 官方 3.1.10/3.1.11 已核对过的请求签名。
 *
 * 签名与参数规范化已迁移到 Rust（`rust/water-core/src/protocol.rs`），
 * Kotlin 侧只保留常量与 JNI 封装；旧 MD5 盐值签名见 [Signer]（同样委托 Rust）。
 */
object ProtocolSign {
    const val LOGIN = "/api/v1/acc/login"
    const val START = "/api/v1/dev/start"
    const val END = "/api/v1/dev/end"
    const val SCORE = "/api/v1/acc/score/score-send"

    @JvmStatic
    fun login(phone: String, smsCode: String, timeMs: Long): String =
        RustCore.protocolLogin(phone, smsCode, timeMs)

    /** 身份或服务端时间不够时返回 null，调用方不得发送未签名的启停请求。 */
    @JvmStatic
    fun device(
        query: Map<String, String>,
        token: String,
        uid: String,
        endpoint: String,
        serverTimeMs: Long
    ): String? = RustCore.protocolDevice(query, token, uid, endpoint, serverTimeMs)

    /** App 通道积分上报。adId 按参数名排序后签名，不再使用 3.1.9 的 MD5 盐值。 */
    @JvmStatic
    fun score(adId: String, token: String, uid: String, serverTimeMs: Long): String =
        RustCore.protocolScore(adId, token, uid, serverTimeMs)
            ?: throw IllegalArgumentException("任务签名生成失败")
}
