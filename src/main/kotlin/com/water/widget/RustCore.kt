package com.water.widget

import org.json.JSONObject

/**
 * Kotlin/JNI bridge to the Rust core (`rust/water-core`).
 *
 * On Android the arm64 `libwater_core.so` is packaged in the APK. For host JVM
 * unit tests Gradle builds a native host library and passes its absolute path
 * through the `water.core.lib` system property.
 */
object RustCore {
    private val loadFailure: Throwable? = try {
        val explicit = System.getProperty("water.core.lib")?.takeIf { it.isNotBlank() }
            ?: System.getenv("WATER_CORE_LIB")?.takeIf { it.isNotBlank() }
        if (explicit != null) System.load(explicit) else System.loadLibrary("water_core")
        null
    } catch (t: Throwable) {
        t
    }

    private fun ensureLoaded() {
        loadFailure?.let {
            throw IllegalStateException("Rust core library is not available: ${it.message}", it)
        }
    }

    private external fun nativeOctSign(
        payload: String,
        keySource: String,
        endpoint: String,
        bucketSeconds: Long
    ): String

    private external fun nativeProtocolLogin(phone: String, smsCode: String, timeMs: Long): String

    private external fun nativeProtocolDevice(
        queryJson: String,
        token: String,
        uid: String,
        endpoint: String,
        serverTimeMs: Long
    ): String?

    private external fun nativeProtocolScore(
        adId: String,
        token: String,
        uid: String,
        serverTimeMs: Long
    ): String?

    private external fun nativeSignerSignAt(
        adId: String,
        token: String,
        uid: String,
        salt: String,
        nowMillis: Long
    ): String

    private external fun nativeTaskMergeMissions(mainJson: String, appJson: String): String

    private external fun nativeTaskBuildWork(
        missionsJson: String,
        doneCountJson: String,
        maxItems: Int
    ): String

    fun octSign(payload: String, keySource: String, endpoint: String, bucketSeconds: Long): String {
        ensureLoaded()
        return nativeOctSign(payload, keySource, endpoint, bucketSeconds)
    }

    fun protocolLogin(phone: String, smsCode: String, timeMs: Long): String {
        ensureLoaded()
        return nativeProtocolLogin(phone, smsCode, timeMs)
    }

    fun protocolDevice(
        query: Map<String, String>,
        token: String,
        uid: String,
        endpoint: String,
        serverTimeMs: Long
    ): String? {
        ensureLoaded()
        val json = JSONObject()
        for ((key, value) in query) json.put(key, value)
        return nativeProtocolDevice(json.toString(), token, uid, endpoint, serverTimeMs)
    }

    fun protocolScore(adId: String, token: String, uid: String, serverTimeMs: Long): String? {
        ensureLoaded()
        return nativeProtocolScore(adId, token, uid, serverTimeMs)
    }

    fun signerSignAt(adId: String, token: String, uid: String, salt: String, nowMillis: Long): String {
        ensureLoaded()
        return nativeSignerSignAt(adId, token, uid, salt, nowMillis)
    }

    fun taskMergeMissions(mainJson: String?, appJson: String?): String {
        ensureLoaded()
        return nativeTaskMergeMissions(mainJson.orEmpty(), appJson.orEmpty())
    }

    fun taskBuildWork(missionsJson: String, doneCountJson: String, maxItems: Int): String {
        ensureLoaded()
        return nativeTaskBuildWork(missionsJson, doneCountJson, maxItems)
    }
}
