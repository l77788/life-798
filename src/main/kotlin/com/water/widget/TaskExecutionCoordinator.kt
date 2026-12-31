package com.water.widget

import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit

/**
 * 进程内任务批次的独占协调器。
 *
 * 同一批次会占有账户 phone、uid 和所有非空 Token；任一标识重合时，后续入口不能重复调度。
 * Token 限速器同样在进程内共享，避免不同 Activity 对同一个凭据各自计时。
 *
 * 账户标识生成、冲突检测、原子占用与按所有者释放已迁移到 Rust
 * （`rust/water-core/src/task_lease.rs`），本类保留延迟释放调度与共享限速器。
 */
object TaskExecutionCoordinator {
    // IlifeApi 的连接超时和读取超时各为 15 秒，窗口需覆盖最坏的串行超时。
    private const val IN_FLIGHT_NETWORK_GRACE_MILLIS = 31_000L
    private val releaseExecutor = Executors.newSingleThreadScheduledExecutor { runnable ->
        Thread(runnable, "water-task-lease-release").apply { isDaemon = true }
    }

    class Lease internal constructor(
        internal val ownerId: Long,
        internal val keys: Set<String>
    )

    private val delayedReleases = mutableMapOf<Long, ScheduledFuture<*>>()

    /** 所有任务入口共用，确保跨 Activity 的同 Token 请求仍保持间隔。 */
    val tokenRateLimiter = TokenTaskRateLimiter()

    @Synchronized
    fun tryAcquire(accounts: List<Account>): Lease? {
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
        val raw = RustCore.taskLeaseTryAcquire(input.toString()) ?: return null
        val obj = JSONObject(raw)
        val keysArray = obj.getJSONArray("keys")
        val keys = LinkedHashSet<String>(keysArray.length())
        for (i in 0 until keysArray.length()) keys += keysArray.getString(i)
        return Lease(obj.getLong("ownerId"), keys)
    }

    /** 正常完成时立即释放批次所有权。重复释放安全。 */
    @Synchronized
    fun release(lease: Lease) {
        delayedReleases.remove(lease.ownerId)?.cancel(false)
        RustCore.taskLeaseRelease(lease.ownerId, JSONArray(lease.keys.toList()).toString())
    }

    /**
     * 页面销毁时无法取消已经送出的 HttpURLConnection，因此保留一个读超时窗口。
     * 未发出的 Handler 任务会由 Activity 清除，随后才允许相同凭据的新批次获取 lease。
     */
    @Synchronized
    fun releaseAfterInFlightNetworkGrace(lease: Lease) {
        if (delayedReleases.containsKey(lease.ownerId)) return
        val future = releaseExecutor.schedule(
            { release(lease) },
            IN_FLIGHT_NETWORK_GRACE_MILLIS,
            TimeUnit.MILLISECONDS
        )
        delayedReleases[lease.ownerId] = future
    }
}
