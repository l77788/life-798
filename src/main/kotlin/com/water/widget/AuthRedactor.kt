package com.water.widget

/**
 * 诊断日志的**脱敏与摘要**逻辑。
 *
 * 核心规则已迁移到 Rust（`rust/water-core/src/auth_redactor.rs`），
 * 至少包含：
 *  1. 字段名命中敏感名单（含嵌套路径任意一段）→ 整个值替换为脱敏标记；
 *  2. 兜底扫描自由文本，抹掉手机号（含服务端已打码的 138******99）、身份证、
 *     短信验证码、IP、精确经纬度，以及括号里带「楼/栋/校/院/公司」等字样的地址。
 *
 * 默认**不记录任何可关联的哈希**；只有用户在设置里打开「详细模式」时，才由
 * DiagLog 注入 [tagger]（HMAC(本机随机密钥, 值) 的前 8 位），用于判断
 * "日志里这两处是不是同一个值"。[tagFor] 作为 JNI 回调供 Rust 侧调用。
 */
object AuthRedactor {

    /**
     * 脱敏规则版本。规则一旦收紧就 +1，DiagLog 会据此清掉按旧规则写的历史日志，
     * 避免旧明文（例如未脱敏的 IP/经纬度）长期留在设备上被导出。
     */
    const val VERSION = 2

    /**
     * 详细模式下的「同值判定」钩子；null 表示不记录任何哈希（默认）。
     * 由 DiagLog 在开关变化时注入/清除。
     */
    @Volatile
    var tagger: ((String) -> String)? = null

    /** JNI callback used by the Rust redactor in verbose mode. */
    @JvmStatic
    fun tagFor(value: String): String? = tagger?.invoke(value)

    fun isSensitiveKey(key: String): Boolean = RustCore.authRedactorIsSensitiveKey(key)

    /** 路径（`a.b.c`）里任意一段命中敏感名单即视为敏感。 */
    fun isSensitivePath(path: String): Boolean = RustCore.authRedactorIsSensitivePath(path)

    fun scrubFreeText(s: String): String = RustCore.authRedactorScrubFreeText(s)

    fun maskUrl(url: String): String = RustCore.authRedactorMaskUrl(url)

    fun summarize(body: String?): String = RustCore.authRedactorSummarize(body.orEmpty())

    /**
     * 敏感值统一替换为「长度」，默认不含任何哈希。
     * 详细模式下（[tagger] 非空）追加 tag，用于判断两处日志是不是同一个值。
     */
    fun redact(value: String): String = RustCore.authRedactorRedact(value)
}
