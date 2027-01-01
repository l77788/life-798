package com.water.widget

/**
 * 3.1.10/3.1.11 登录、设备控制与积分上报共用的 keyed BLAKE3 摘要。
 *
 * 实现已迁移到 Rust：`rust/water-core/src/oct.rs`，通过 [RustCore] 的 JNI
 * 接口调用；本类只保留 Kotlin 侧的薄封装，避免两套算法漂移。
 */
internal object OctSignature {
    fun sign(payload: String, keySource: String, endpoint: String, bucketSeconds: Long): String =
        RustCore.octSign(payload, keySource, endpoint, bucketSeconds)
}
