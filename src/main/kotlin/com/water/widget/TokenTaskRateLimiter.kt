package com.water.widget

/**
 * 为提交积分和签到请求保留每个 Token 的最早可执行时间。
 * 调用方在发起网络请求前调用 reserveDelayMillis，再延迟对应时长执行请求。
 *
 * 调度计算已迁移到 Rust（`rust/water-core/src/rate_limiter.rs`），
 * Kotlin 侧保留线程安全的状态 Map。
 */
class TokenTaskRateLimiter(private val minimumIntervalMillis: Long = MINIMUM_INTERVAL_MILLIS) {
    private val nextAllowedAt = mutableMapOf<String, Long>()

    @Synchronized
    fun reserveDelayMillis(token: String, nowMillis: Long): Long {
        val normalized = token.trim()
        require(normalized.isNotEmpty())
        val previous = nextAllowedAt[normalized]
        val result = RustCore.rateLimiterReserve(
            previous != null,
            previous ?: 0L,
            nowMillis,
            minimumIntervalMillis
        )
        nextAllowedAt[normalized] = result[1]
        return result[0]
    }

    @Synchronized
    fun clear() {
        nextAllowedAt.clear()
    }

    companion object {
        const val MINIMUM_INTERVAL_MILLIS = 30_000L
    }
}
