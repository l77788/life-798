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

    private external fun nativeDailySignInPlan(
        weekMask: Int,
        weekDay: Int,
        adId: String,
        score: Int,
        rulesJson: String
    ): String

    private external fun nativeDeviceDetailParse(jsonText: String, fallbackId: String): String?

    private external fun nativeDeviceDetailErrorMessage(jsonText: String, err: String): String

    private external fun nativeTaskMissionBody(adId: String, score: Int, platform: String): String

    private external fun nativeTaskSignInBody(
        adId: String,
        weekDay: Int,
        baseScore: Int,
        platform: String
    ): String

    private external fun nativeTaskIsVersionBlockedFailure(jsonText: String): Boolean

    private external fun nativeTaskShouldSkipRemainingRounds(jsonText: String): Boolean

    private external fun nativeTaskFailure(
        jsonText: String,
        errorText: String,
        hasError: Boolean,
        token: String
    ): String

    private external fun nativeTaskPassCountByKey(
        missionsJson: String,
        mainCountsJson: String,
        appCountsJson: String
    ): String

    private external fun nativeTaskPassBuildRunnableWork(
        missionsJson: String,
        mainCountsJson: String,
        appCountsJson: String,
        blockedKeysJson: String,
        maxItems: Int
    ): String

    private external fun nativeTaskPassDecideNextPass(inputJson: String): String

    private external fun nativeAccountExecutionPlan(accountsJson: String): String

    private external fun nativeWaterBillIsSupportedPaymentType(paymentType: Int): Boolean

    private external fun nativeWaterBillIsWaterBillRecord(recordJson: String): Boolean

    private external fun nativeWaterBillRecordKeys(jsonText: String): String

    private external fun nativeWaterBillLatestSince(
        jsonText: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        excludedKeysJson: String,
        includeZero: Boolean
    ): String?

    private external fun nativeWaterBillFromViewFull(
        jsonText: String,
        billId: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        includeZero: Boolean
    ): String?

    private external fun nativeWaterBillSettledIdSince(
        jsonText: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        excludedKeysJson: String
    ): String?

    private external fun nativeWaterConsumptionRecordKeys(jsonText: String): String

    private external fun nativeWaterConsumptionLatestSince(
        jsonText: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        excludedKeysJson: String
    ): String?

    private external fun nativeDeviceIdNormalize(raw: String): String

    private external fun nativeTokenValidityFrom(jsonText: String): String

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

    fun dailySignInPlan(weekMask: Int, weekDay: Int, adId: String, score: Int, rulesJson: String): String {
        ensureLoaded()
        return nativeDailySignInPlan(weekMask, weekDay, adId, score, rulesJson)
    }

    fun deviceDetailParse(jsonText: String, fallbackId: String): String? {
        ensureLoaded()
        return nativeDeviceDetailParse(jsonText, fallbackId)
    }

    fun deviceDetailErrorMessage(jsonText: String, err: String): String {
        ensureLoaded()
        return nativeDeviceDetailErrorMessage(jsonText, err)
    }

    fun taskMissionBody(adId: String, score: Int, platform: String): String {
        ensureLoaded()
        return nativeTaskMissionBody(adId, score, platform)
    }

    fun taskSignInBody(adId: String, weekDay: Int, baseScore: Int, platform: String): String {
        ensureLoaded()
        return nativeTaskSignInBody(adId, weekDay, baseScore, platform)
    }

    fun taskIsVersionBlockedFailure(jsonText: String): Boolean {
        ensureLoaded()
        return nativeTaskIsVersionBlockedFailure(jsonText)
    }

    fun taskShouldSkipRemainingRounds(jsonText: String): Boolean {
        ensureLoaded()
        return nativeTaskShouldSkipRemainingRounds(jsonText)
    }

    fun taskFailure(jsonText: String, errorText: String, hasError: Boolean, token: String): String {
        ensureLoaded()
        return nativeTaskFailure(jsonText, errorText, hasError, token)
    }

    fun taskPassCountByKey(missionsJson: String, mainCountsJson: String, appCountsJson: String): String {
        ensureLoaded()
        return nativeTaskPassCountByKey(missionsJson, mainCountsJson, appCountsJson)
    }

    fun taskPassBuildRunnableWork(
        missionsJson: String,
        mainCountsJson: String,
        appCountsJson: String,
        blockedKeysJson: String,
        maxItems: Int
    ): String {
        ensureLoaded()
        return nativeTaskPassBuildRunnableWork(
            missionsJson, mainCountsJson, appCountsJson, blockedKeysJson, maxItems
        )
    }

    fun taskPassDecideNextPass(inputJson: String): String {
        ensureLoaded()
        return nativeTaskPassDecideNextPass(inputJson)
    }

    fun accountExecutionPlan(accountsJson: String): String {
        ensureLoaded()
        return nativeAccountExecutionPlan(accountsJson)
    }

    private fun excludedKeysJson(excludedRecordKeys: Set<String>): String {
        val arr = org.json.JSONArray()
        for (key in excludedRecordKeys) arr.put(key)
        return arr.toString()
    }

    fun waterBillIsSupportedPaymentType(paymentType: Int): Boolean {
        ensureLoaded()
        return nativeWaterBillIsSupportedPaymentType(paymentType)
    }

    fun waterBillIsWaterBillRecord(recordJson: String): Boolean {
        ensureLoaded()
        return nativeWaterBillIsWaterBillRecord(recordJson)
    }

    fun waterBillRecordKeys(jsonText: String): String {
        ensureLoaded()
        return nativeWaterBillRecordKeys(jsonText)
    }

    fun waterBillLatestSince(
        jsonText: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        excludedRecordKeys: Set<String>,
        includeZero: Boolean
    ): String? {
        ensureLoaded()
        return nativeWaterBillLatestSince(
            jsonText, sinceMillis, expectedDeviceId, excludedKeysJson(excludedRecordKeys), includeZero
        )
    }

    fun waterBillFromViewFull(
        jsonText: String,
        billId: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        includeZero: Boolean
    ): String? {
        ensureLoaded()
        return nativeWaterBillFromViewFull(jsonText, billId, sinceMillis, expectedDeviceId, includeZero)
    }

    fun waterBillSettledIdSince(
        jsonText: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        excludedRecordKeys: Set<String>
    ): String? {
        ensureLoaded()
        return nativeWaterBillSettledIdSince(
            jsonText, sinceMillis, expectedDeviceId, excludedKeysJson(excludedRecordKeys)
        )
    }

    fun waterConsumptionRecordKeys(jsonText: String): String {
        ensureLoaded()
        return nativeWaterConsumptionRecordKeys(jsonText)
    }

    fun waterConsumptionLatestSince(
        jsonText: String,
        sinceMillis: Long,
        expectedDeviceId: String,
        excludedRecordKeys: Set<String>
    ): String? {
        ensureLoaded()
        return nativeWaterConsumptionLatestSince(
            jsonText, sinceMillis, expectedDeviceId, excludedKeysJson(excludedRecordKeys)
        )
    }

    fun deviceIdNormalize(raw: String): String {
        ensureLoaded()
        return nativeDeviceIdNormalize(raw)
    }

    fun tokenValidityFrom(jsonText: String): String {
        ensureLoaded()
        return nativeTokenValidityFrom(jsonText)
    }

    private external fun nativeTokenImportInspect(
        token: String,
        probeJson: String,
        requestError: String
    ): String

    private external fun nativeTokenImportResolve(
        candidatesJson: String,
        expectedPhone: String,
        existingMainToken: String,
        existingAppToken: String
    ): String

    private external fun nativeRateLimiterReserve(
        hasPrevious: Boolean,
        previousAllowedAt: Long,
        nowMillis: Long,
        minimumIntervalMillis: Long
    ): LongArray

    fun tokenImportInspect(token: String, probeJson: String, requestError: String): String {
        ensureLoaded()
        return nativeTokenImportInspect(token, probeJson, requestError)
    }

    fun tokenImportResolve(
        candidatesJson: String,
        expectedPhone: String,
        existingMainToken: String,
        existingAppToken: String
    ): String {
        ensureLoaded()
        return nativeTokenImportResolve(candidatesJson, expectedPhone, existingMainToken, existingAppToken)
    }

    fun rateLimiterReserve(
        hasPrevious: Boolean,
        previousAllowedAt: Long,
        nowMillis: Long,
        minimumIntervalMillis: Long
    ): LongArray {
        ensureLoaded()
        return nativeRateLimiterReserve(hasPrevious, previousAllowedAt, nowMillis, minimumIntervalMillis)
    }

    private external fun nativeAppUpdatesParseVersion(value: String): String?

    private external fun nativeAppUpdatesCompareVersions(leftJson: String, rightJson: String): Int

    private external fun nativeAppUpdatesNewest(
        releasesJson: String,
        includePrereleases: Boolean
    ): String?

    private external fun nativeAppUpdatesShouldCheck(policy: String, now: Long, last: Long): Boolean

    fun appUpdatesParseVersion(value: String): String? {
        ensureLoaded()
        return nativeAppUpdatesParseVersion(value)
    }

    fun appUpdatesCompareVersions(leftJson: String, rightJson: String): Int {
        ensureLoaded()
        return nativeAppUpdatesCompareVersions(leftJson, rightJson)
    }

    fun appUpdatesNewest(releasesJson: String, includePrereleases: Boolean): String? {
        ensureLoaded()
        return nativeAppUpdatesNewest(releasesJson, includePrereleases)
    }

    fun appUpdatesShouldCheck(policy: String, now: Long, last: Long): Boolean {
        ensureLoaded()
        return nativeAppUpdatesShouldCheck(policy, now, last)
    }

    private external fun nativeAuthRedactorIsSensitiveKey(key: String): Boolean

    private external fun nativeAuthRedactorIsSensitivePath(path: String): Boolean

    private external fun nativeAuthRedactorScrubFreeText(text: String): String

    private external fun nativeAuthRedactorMaskUrl(url: String): String

    private external fun nativeAuthRedactorSummarize(body: String): String

    private external fun nativeAuthRedactorRedact(value: String): String

    fun authRedactorIsSensitiveKey(key: String): Boolean {
        ensureLoaded()
        return nativeAuthRedactorIsSensitiveKey(key)
    }

    fun authRedactorIsSensitivePath(path: String): Boolean {
        ensureLoaded()
        return nativeAuthRedactorIsSensitivePath(path)
    }

    fun authRedactorScrubFreeText(text: String): String {
        ensureLoaded()
        return nativeAuthRedactorScrubFreeText(text)
    }

    fun authRedactorMaskUrl(url: String): String {
        ensureLoaded()
        return nativeAuthRedactorMaskUrl(url)
    }

    fun authRedactorSummarize(body: String): String {
        ensureLoaded()
        return nativeAuthRedactorSummarize(body)
    }

    fun authRedactorRedact(value: String): String {
        ensureLoaded()
        return nativeAuthRedactorRedact(value)
    }

    private external fun nativeDeviceStatusIsInUse(hasStatus: Boolean, status: Int): Boolean

    private external fun nativeDeviceStatusIsStandby(hasStatus: Boolean, status: Int): Boolean

    private external fun nativeDeviceStatusIsAbnormal(hasStatus: Boolean, status: Int): Boolean

    private external fun nativeDeviceStatusParse(jsonText: String, expectedDid: String): String?

    private external fun nativeTaskNotificationFormat(inputJson: String): String

    fun deviceStatusIsInUse(status: Int?): Boolean {
        ensureLoaded()
        return nativeDeviceStatusIsInUse(status != null, status ?: 0)
    }

    fun deviceStatusIsStandby(status: Int?): Boolean {
        ensureLoaded()
        return nativeDeviceStatusIsStandby(status != null, status ?: 0)
    }

    fun deviceStatusIsAbnormal(status: Int?): Boolean {
        ensureLoaded()
        return nativeDeviceStatusIsAbnormal(status != null, status ?: 0)
    }

    fun deviceStatusParse(jsonText: String, expectedDid: String): String? {
        ensureLoaded()
        return nativeDeviceStatusParse(jsonText, expectedDid)
    }

    fun taskNotificationFormat(inputJson: String): String {
        ensureLoaded()
        return nativeTaskNotificationFormat(inputJson)
    }

    private external fun nativeTaskLogReadableText(message: String): String

    private external fun nativeTaskLogFormat(raw: String): String?

    private external fun nativeTaskLogAppend(logsJson: String, raw: String, maxEntries: Int): String

    private external fun nativeTaskLogGroupByAccount(logsJson: String): String

    private external fun nativeTaskLogIsFailure(line: String): Boolean

    fun taskLogReadableText(message: String): String {
        ensureLoaded()
        return nativeTaskLogReadableText(message)
    }

    fun taskLogFormat(raw: String): String? {
        ensureLoaded()
        return nativeTaskLogFormat(raw)
    }

    fun taskLogAppend(logsJson: String, raw: String, maxEntries: Int): String {
        ensureLoaded()
        return nativeTaskLogAppend(logsJson, raw, maxEntries)
    }

    fun taskLogGroupByAccount(logsJson: String): String {
        ensureLoaded()
        return nativeTaskLogGroupByAccount(logsJson)
    }

    fun taskLogIsFailure(line: String): Boolean {
        ensureLoaded()
        return nativeTaskLogIsFailure(line)
    }

    private external fun nativeTaskRunStart(lanesJson: String): String

    private external fun nativeTaskRunAppendLog(stateJson: String, rawLine: String): String

    private external fun nativeTaskRunUpdateLane(stateJson: String, laneId: Int, patchJson: String): String

    private external fun nativeTaskRunAddPoints(stateJson: String, laneId: Int, points: Int): String

    private external fun nativeTaskRunCompleteLane(stateJson: String, laneId: Int): String

    private external fun nativeTaskRunFinish(stateJson: String, partial: Boolean): String

    private external fun nativeTaskRunCancel(stateJson: String, message: String): String

    private external fun nativeTaskRunFail(stateJson: String, message: String): String

    fun taskRunStart(lanesJson: String): String {
        ensureLoaded()
        return nativeTaskRunStart(lanesJson)
    }

    fun taskRunAppendLog(stateJson: String, rawLine: String): String {
        ensureLoaded()
        return nativeTaskRunAppendLog(stateJson, rawLine)
    }

    fun taskRunUpdateLane(stateJson: String, laneId: Int, patchJson: String): String {
        ensureLoaded()
        return nativeTaskRunUpdateLane(stateJson, laneId, patchJson)
    }

    fun taskRunAddPoints(stateJson: String, laneId: Int, points: Int): String {
        ensureLoaded()
        return nativeTaskRunAddPoints(stateJson, laneId, points)
    }

    fun taskRunCompleteLane(stateJson: String, laneId: Int): String {
        ensureLoaded()
        return nativeTaskRunCompleteLane(stateJson, laneId)
    }

    fun taskRunFinish(stateJson: String, partial: Boolean): String {
        ensureLoaded()
        return nativeTaskRunFinish(stateJson, partial)
    }

    fun taskRunCancel(stateJson: String, message: String): String {
        ensureLoaded()
        return nativeTaskRunCancel(stateJson, message)
    }

    fun taskRunFail(stateJson: String, message: String): String {
        ensureLoaded()
        return nativeTaskRunFail(stateJson, message)
    }

    private external fun nativeWaterEstimateText(
        scoreEquivalent: Int,
        volumeMl: Double,
        amountYuan: Double
    ): String

    private external fun nativeWidgetPaletteHsv(h: Double, s: Double, v: Double): Int

    private external fun nativeWidgetPaletteContainer(hue: Double, dark: Boolean): Int

    private external fun nativeWidgetPaletteOnContainer(hue: Double, dark: Boolean): Int

    private external fun nativeWidgetPaletteWithOpacity(color: Int, percent: Int): Int

    fun waterEstimateText(scoreEquivalent: Int, volumeMl: Double, amountYuan: Double): String {
        ensureLoaded()
        return nativeWaterEstimateText(scoreEquivalent, volumeMl, amountYuan)
    }

    fun widgetPaletteHsv(h: Double, s: Double, v: Double): Int {
        ensureLoaded()
        return nativeWidgetPaletteHsv(h, s, v)
    }

    fun widgetPaletteContainer(hue: Double, dark: Boolean): Int {
        ensureLoaded()
        return nativeWidgetPaletteContainer(hue, dark)
    }

    fun widgetPaletteOnContainer(hue: Double, dark: Boolean): Int {
        ensureLoaded()
        return nativeWidgetPaletteOnContainer(hue, dark)
    }

    fun widgetPaletteWithOpacity(color: Int, percent: Int): Int {
        ensureLoaded()
        return nativeWidgetPaletteWithOpacity(color, percent)
    }

    private external fun nativeWalletParseWallets(responseJson: String): String

    private external fun nativeWalletDashboardBalance(responseJson: String, endpointId: String): String

    private external fun nativeWalletParseProducts(responseJson: String): String

    private external fun nativeWalletParseOrderId(responseJson: String): String

    private external fun nativeWalletParsePaymentString(responseJson: String): String

    private external fun nativeWalletRechargeStatus(responseJson: String, orderId: String): Int

    private external fun nativeWalletNormalizeRechargeText(text: String): String

    private external fun nativeWalletDisplayDescription(name: String, description: String): String?

    private external fun nativeWalletHasDiscount(
        price: Double,
        hasOriginal: Boolean,
        originalPrice: Double
    ): Boolean

    private external fun nativeWalletParseAlipayResult(resultJson: String): String

    private external fun nativeScoreExchangeRequestBody(endpointId: String, score: Int): String

    private external fun nativeScoreExchangeTotalScore(unitScore: Int, quantity: Int, available: Int): String

    private external fun nativeScoreExchangeAvailableScore(responseJson: String): Int

    private external fun nativeScoreExchangeBillId(responseJson: String): String

    private external fun nativeScoreExchangeIsCompleted(responseJson: String, expectedBillId: String): Boolean

    fun walletParseWallets(responseJson: String): String {
        ensureLoaded()
        return nativeWalletParseWallets(responseJson)
    }

    fun walletDashboardBalance(responseJson: String, endpointId: String): String {
        ensureLoaded()
        return nativeWalletDashboardBalance(responseJson, endpointId)
    }

    fun walletParseProducts(responseJson: String): String {
        ensureLoaded()
        return nativeWalletParseProducts(responseJson)
    }

    fun walletParseOrderId(responseJson: String): String {
        ensureLoaded()
        return nativeWalletParseOrderId(responseJson)
    }

    fun walletParsePaymentString(responseJson: String): String {
        ensureLoaded()
        return nativeWalletParsePaymentString(responseJson)
    }

    fun walletRechargeStatus(responseJson: String, orderId: String): Int {
        ensureLoaded()
        return nativeWalletRechargeStatus(responseJson, orderId)
    }

    fun walletNormalizeRechargeText(text: String): String {
        ensureLoaded()
        return nativeWalletNormalizeRechargeText(text)
    }

    fun walletDisplayDescription(name: String, description: String): String? {
        ensureLoaded()
        return nativeWalletDisplayDescription(name, description)
    }

    fun walletHasDiscount(price: Double, originalPrice: Double?): Boolean {
        ensureLoaded()
        return nativeWalletHasDiscount(price, originalPrice != null, originalPrice ?: 0.0)
    }

    fun walletParseAlipayResult(resultJson: String): String {
        ensureLoaded()
        return nativeWalletParseAlipayResult(resultJson)
    }

    fun scoreExchangeRequestBody(endpointId: String, score: Int): String {
        ensureLoaded()
        return nativeScoreExchangeRequestBody(endpointId, score)
    }

    fun scoreExchangeTotalScore(unitScore: Int, quantity: Int, available: Int): String {
        ensureLoaded()
        return nativeScoreExchangeTotalScore(unitScore, quantity, available)
    }

    fun scoreExchangeAvailableScore(responseJson: String): Int {
        ensureLoaded()
        return nativeScoreExchangeAvailableScore(responseJson)
    }

    fun scoreExchangeBillId(responseJson: String): String {
        ensureLoaded()
        return nativeScoreExchangeBillId(responseJson)
    }

    fun scoreExchangeIsCompleted(responseJson: String, expectedBillId: String): Boolean {
        ensureLoaded()
        return nativeScoreExchangeIsCompleted(responseJson, expectedBillId)
    }

    private external fun nativeUsageLedgerMerge(stateJson: String, scoreJson: String): String

    private external fun nativeUsageLedgerRecordLocal(
        stateJson: String,
        historyKey: String,
        timeMillis: Long,
        amount: Int
    ): String

    private external fun nativeUsageLedgerHasBillTotal(stateJson: String, billKey: String): Boolean

    private external fun nativeUsageLedgerMarkBillWithoutCharge(stateJson: String, billKey: String): String

    private external fun nativeUsageLedgerToUiState(
        stateJson: String,
        todayKey: String,
        monthPrefix: String,
        yearPrefix: String,
        visible: Boolean,
        volumeMl: Double,
        amountYuan: Double
    ): String

    fun usageLedgerMerge(stateJson: String, scoreJson: String): String {
        ensureLoaded()
        return nativeUsageLedgerMerge(stateJson, scoreJson)
    }

    fun usageLedgerRecordLocal(stateJson: String, historyKey: String, timeMillis: Long, amount: Int): String {
        ensureLoaded()
        return nativeUsageLedgerRecordLocal(stateJson, historyKey, timeMillis, amount)
    }

    fun usageLedgerHasBillTotal(stateJson: String, billKey: String): Boolean {
        ensureLoaded()
        return nativeUsageLedgerHasBillTotal(stateJson, billKey)
    }

    fun usageLedgerMarkBillWithoutCharge(stateJson: String, billKey: String): String {
        ensureLoaded()
        return nativeUsageLedgerMarkBillWithoutCharge(stateJson, billKey)
    }

    fun usageLedgerToUiState(
        stateJson: String,
        todayKey: String,
        monthPrefix: String,
        yearPrefix: String,
        visible: Boolean,
        volumeMl: Double,
        amountYuan: Double
    ): String {
        ensureLoaded()
        return nativeUsageLedgerToUiState(
            stateJson, todayKey, monthPrefix, yearPrefix, visible, volumeMl, amountYuan
        )
    }

    private external fun nativeTaskLeaseTryAcquire(accountsJson: String): String?

    private external fun nativeTaskLeaseRelease(ownerId: Long, keysJson: String): Boolean

    fun taskLeaseTryAcquire(accountsJson: String): String? {
        ensureLoaded()
        return nativeTaskLeaseTryAcquire(accountsJson)
    }

    fun taskLeaseRelease(ownerId: Long, keysJson: String): Boolean {
        ensureLoaded()
        return nativeTaskLeaseRelease(ownerId, keysJson)
    }

    private external fun nativeTaskUiStateBuild(inputJson: String): String

    fun taskUiStateBuild(inputJson: String): String {
        ensureLoaded()
        return nativeTaskUiStateBuild(inputJson)
    }

    private external fun nativeLoginUiStateBuild(inputJson: String): String

    private external fun nativeScoreUiStateBuild(inputJson: String): String

    fun loginUiStateBuild(inputJson: String): String {
        ensureLoaded()
        return nativeLoginUiStateBuild(inputJson)
    }

    fun scoreUiStateBuild(inputJson: String): String {
        ensureLoaded()
        return nativeScoreUiStateBuild(inputJson)
    }

    private external fun nativeUseScoreEvaluateWrite(jsonText: String): Boolean

    private external fun nativeUseScoreEvaluateRead(jsonText: String): String

    private external fun nativeUseScoreDecide(hasServer: Boolean, serverBefore: Int, desired: Boolean): Boolean

    private external fun nativeUseScoreOutcome(
        writeOk: Boolean,
        hasServer: Boolean,
        serverAfter: Int,
        desired: Boolean
    ): String

    private external fun nativeUseScoreReconcile(
        currentEnabled: Boolean,
        currentConfirmed: Boolean,
        accountKeyBlank: Boolean,
        hasServer: Boolean,
        serverValue: Int
    ): String

    private external fun nativeIlifeRechargeOrderBody(endpointId: String, ownerId: String, productId: String): String

    private external fun nativeIlifeSetUseScoreBody(enabled: Boolean): String

    private external fun nativeIlifeIsRetryable(method: String, url: String, hasUrl: Boolean): Boolean

    private external fun nativeIlifeClockOffset(serverDateMillis: Long, nowMillis: Long): String

    fun useScoreEvaluateWrite(jsonText: String): Boolean {
        ensureLoaded()
        return nativeUseScoreEvaluateWrite(jsonText)
    }

    fun useScoreEvaluateRead(jsonText: String): Int? {
        ensureLoaded()
        val raw = nativeUseScoreEvaluateRead(jsonText)
        return if (raw == "null") null else raw.toInt()
    }

    fun useScoreDecide(serverBefore: Int?, desired: Boolean): Boolean {
        ensureLoaded()
        return nativeUseScoreDecide(serverBefore != null, serverBefore ?: 0, desired)
    }

    fun useScoreOutcome(writeOk: Boolean, serverAfter: Int?, desired: Boolean): String {
        ensureLoaded()
        return nativeUseScoreOutcome(writeOk, serverAfter != null, serverAfter ?: 0, desired)
    }

    fun useScoreReconcile(
        currentEnabled: Boolean,
        currentConfirmed: Boolean,
        accountKeyBlank: Boolean,
        serverValue: Int?
    ): String {
        ensureLoaded()
        return nativeUseScoreReconcile(
            currentEnabled, currentConfirmed, accountKeyBlank, serverValue != null, serverValue ?: 0
        )
    }

    fun ilifeRechargeOrderBody(endpointId: String, ownerId: String, productId: String): String {
        ensureLoaded()
        return nativeIlifeRechargeOrderBody(endpointId, ownerId, productId)
    }

    fun ilifeSetUseScoreBody(enabled: Boolean): String {
        ensureLoaded()
        return nativeIlifeSetUseScoreBody(enabled)
    }

    fun ilifeIsRetryable(method: String, url: String?): Boolean {
        ensureLoaded()
        return nativeIlifeIsRetryable(method, url ?: "", url != null)
    }

    fun ilifeClockOffset(serverDateMillis: Long, nowMillis: Long): Long? {
        ensureLoaded()
        val raw = nativeIlifeClockOffset(serverDateMillis, nowMillis)
        return if (raw == "null") null else raw.toLong()
    }

    private external fun nativeWaterBillLogList(inputJson: String): String

    private external fun nativeWaterBillLogPayment(jsonText: String, billId: String): String

    fun waterBillLogList(inputJson: String): String {
        ensureLoaded()
        return nativeWaterBillLogList(inputJson)
    }

    fun waterBillLogPayment(jsonText: String, billId: String): String {
        ensureLoaded()
        return nativeWaterBillLogPayment(jsonText, billId)
    }

    private external fun nativeRotatingLogAppend(
        dirPath: String,
        prefix: String,
        maxBytes: Long,
        count: Int,
        currentSize: Long,
        bytes: ByteArray
    ): Long

    private external fun nativeTruncatingLogAppend(
        filePath: String,
        maxBytes: Long,
        keepRatio: Double,
        currentSize: Long,
        bytes: ByteArray
    ): Long

    fun rotatingLogAppend(
        dirPath: String,
        prefix: String,
        maxBytes: Long,
        count: Int,
        currentSize: Long,
        bytes: ByteArray
    ): Long {
        ensureLoaded()
        return nativeRotatingLogAppend(dirPath, prefix, maxBytes, count, currentSize, bytes)
    }

    fun truncatingLogAppend(
        filePath: String,
        maxBytes: Long,
        keepRatio: Double,
        currentSize: Long,
        bytes: ByteArray
    ): Long {
        ensureLoaded()
        return nativeTruncatingLogAppend(filePath, maxBytes, keepRatio, currentSize, bytes)
    }

    private external fun nativeAccountFromJson(jsonText: String): String

    private external fun nativeAccountToJson(stateJson: String): String

    private external fun nativeAccountSelectedDeviceId(stateJson: String): String

    private external fun nativeAccountHasDevices(stateJson: String): Boolean

    private external fun nativeAccountRememberedDevices(stateJson: String): String

    private external fun nativeAccountDeviceDisplayName(stateJson: String, deviceId: String): String

    private external fun nativeAccountSelectDevice(stateJson: String, selected: String): String

    private external fun nativeAccountRememberDevice(stateJson: String, deviceId: String, deviceName: String): String

    private external fun nativeAccountSetDeviceAlias(stateJson: String, deviceId: String, alias: String): String

    private external fun nativeAccountForgetDevice(stateJson: String, deviceId: String): String

    private external fun nativeAccountUpdateScoreForToken(stateJson: String, expectedToken: String, value: Int): String

    private external fun nativeAccountInvalidateToken(stateJson: String, expectedToken: String, app: Boolean): String

    private external fun nativeAccountToString(stateJson: String): String

    fun accountFromJson(jsonText: String): String {
        ensureLoaded()
        return nativeAccountFromJson(jsonText)
    }

    fun accountToJson(stateJson: String): String {
        ensureLoaded()
        return nativeAccountToJson(stateJson)
    }

    fun accountSelectedDeviceId(stateJson: String): String {
        ensureLoaded()
        return nativeAccountSelectedDeviceId(stateJson)
    }

    fun accountHasDevices(stateJson: String): Boolean {
        ensureLoaded()
        return nativeAccountHasDevices(stateJson)
    }

    fun accountRememberedDevices(stateJson: String): String {
        ensureLoaded()
        return nativeAccountRememberedDevices(stateJson)
    }

    fun accountDeviceDisplayName(stateJson: String, deviceId: String): String {
        ensureLoaded()
        return nativeAccountDeviceDisplayName(stateJson, deviceId)
    }

    fun accountSelectDevice(stateJson: String, selected: String): String {
        ensureLoaded()
        return nativeAccountSelectDevice(stateJson, selected)
    }

    fun accountRememberDevice(stateJson: String, deviceId: String, deviceName: String): String {
        ensureLoaded()
        return nativeAccountRememberDevice(stateJson, deviceId, deviceName)
    }

    fun accountSetDeviceAlias(stateJson: String, deviceId: String, alias: String): String {
        ensureLoaded()
        return nativeAccountSetDeviceAlias(stateJson, deviceId, alias)
    }

    fun accountForgetDevice(stateJson: String, deviceId: String): String {
        ensureLoaded()
        return nativeAccountForgetDevice(stateJson, deviceId)
    }

    fun accountUpdateScoreForToken(stateJson: String, expectedToken: String, value: Int): String {
        ensureLoaded()
        return nativeAccountUpdateScoreForToken(stateJson, expectedToken, value)
    }

    fun accountInvalidateToken(stateJson: String, expectedToken: String, app: Boolean): String {
        ensureLoaded()
        return nativeAccountInvalidateToken(stateJson, expectedToken, app)
    }

    fun accountToString(stateJson: String): String {
        ensureLoaded()
        return nativeAccountToString(stateJson)
    }

    private external fun nativeIlifeDeviceStartResult(jsonText: String): String

    private external fun nativeIlifeDeviceStopResult(jsonText: String, token: String): String

    fun ilifeDeviceStartResult(jsonText: String): String {
        ensureLoaded()
        return nativeIlifeDeviceStartResult(jsonText)
    }

    fun ilifeDeviceStopResult(jsonText: String, token: String): String {
        ensureLoaded()
        return nativeIlifeDeviceStopResult(jsonText, token)
    }

    private external fun nativeWidgetDeviceActionLabel(
        hasSession: Boolean,
        sessionDeviceId: String,
        phaseLabel: String,
        hasDid: Boolean,
        did: String
    ): String

    private external fun nativeWidgetShortLabel(action: String): String

    private external fun nativeWidgetTaskTexts(inputJson: String): String

    fun widgetDeviceActionLabel(
        hasSession: Boolean,
        sessionDeviceId: String,
        phaseLabel: String,
        did: String?
    ): String {
        ensureLoaded()
        return nativeWidgetDeviceActionLabel(hasSession, sessionDeviceId, phaseLabel, did != null, did ?: "")
    }

    fun widgetShortLabel(action: String): String {
        ensureLoaded()
        return nativeWidgetShortLabel(action)
    }

    fun widgetTaskTexts(inputJson: String): String {
        ensureLoaded()
        return nativeWidgetTaskTexts(inputJson)
    }

    private external fun nativeWaterNextPollDelayMillis(elapsedMillis: Long, fastPolls: Int): Long

    private external fun nativeWaterScoreSinceMillis(startedAt: Long, baselineCaptured: Boolean): Long

    private external fun nativeWaterIsSuccessStatus(status: String, hasStatus: Boolean): Boolean

    private external fun nativeWaterStartFailureDetail(status: String, hasStatus: Boolean): String

    private external fun nativeDiagRepeatProcess(text: String, at: Long): String

    private external fun nativeDiagRepeatReset()

    fun waterNextPollDelayMillis(elapsedMillis: Long, fastPolls: Int): Long {
        ensureLoaded()
        return nativeWaterNextPollDelayMillis(elapsedMillis, fastPolls)
    }

    fun waterScoreSinceMillis(startedAt: Long, baselineCaptured: Boolean): Long {
        ensureLoaded()
        return nativeWaterScoreSinceMillis(startedAt, baselineCaptured)
    }

    fun waterIsSuccessStatus(status: String?): Boolean {
        ensureLoaded()
        return nativeWaterIsSuccessStatus(status ?: "", status != null)
    }

    fun waterStartFailureDetail(status: String?): String {
        ensureLoaded()
        return nativeWaterStartFailureDetail(status ?: "", status != null)
    }

    fun diagRepeatProcess(text: String, at: Long): String {
        ensureLoaded()
        return nativeDiagRepeatProcess(text, at)
    }

    fun diagRepeatReset() {
        ensureLoaded()
        nativeDiagRepeatReset()
    }

    private external fun nativeTaskTodayDoneCounts(scoreJson: String, startMillis: Long): String

    private external fun nativeIlifeFavoriteResult(jsonText: String, remove: Boolean): String

    private external fun nativeWalletAccountKey(phone: String, appToken: String): String

    private external fun nativeWalletAccountDisplayName(
        name: String,
        hasName: Boolean,
        phone: String,
        hasPhone: Boolean
    ): String

    private external fun nativeWalletMoneyText(value: Double): String

    fun taskTodayDoneCounts(scoreJson: String, startMillis: Long): String {
        ensureLoaded()
        return nativeTaskTodayDoneCounts(scoreJson, startMillis)
    }

    fun ilifeFavoriteResult(jsonText: String, remove: Boolean): String {
        ensureLoaded()
        return nativeIlifeFavoriteResult(jsonText, remove)
    }

    fun walletAccountKey(phone: String, appToken: String): String {
        ensureLoaded()
        return nativeWalletAccountKey(phone, appToken)
    }

    fun walletAccountDisplayName(name: String?, phone: String?): String {
        ensureLoaded()
        return nativeWalletAccountDisplayName(name ?: "", name != null, phone ?: "", phone != null)
    }

    fun walletMoneyText(value: Double): String {
        ensureLoaded()
        return nativeWalletMoneyText(value)
    }

    private external fun nativeDashboardSummaryFrom(inputJson: String): String

    private external fun nativeDashboardAccountsFrom(inputJson: String): String

    fun dashboardSummaryFrom(inputJson: String): String {
        ensureLoaded()
        return nativeDashboardSummaryFrom(inputJson)
    }

    fun dashboardAccountsFrom(inputJson: String): String {
        ensureLoaded()
        return nativeDashboardAccountsFrom(inputJson)
    }

    private external fun nativeAutoTasksClampMinute(value: Int): Int

    private external fun nativeAutoTasksNetworkRecoveryAllowed(elapsedMillis: Long): Boolean

    private external fun nativeAutoTasksCatchUpPlan(enabled: Boolean, attempt: Int): String

    private external fun nativeWaterControlCanStop(
        sessionAccountKey: String,
        sessionDeviceId: String,
        sessionPhase: String,
        account: String,
        device: String
    ): Boolean

    private external fun nativeWaterControlIsCurrent(
        hasCurrent: Boolean,
        currentId: Long,
        reservationId: Long
    ): Boolean

    fun autoTasksClampMinute(value: Int): Int {
        ensureLoaded()
        return nativeAutoTasksClampMinute(value)
    }

    fun autoTasksNetworkRecoveryAllowed(elapsedMillis: Long): Boolean {
        ensureLoaded()
        return nativeAutoTasksNetworkRecoveryAllowed(elapsedMillis)
    }

    fun autoTasksCatchUpPlan(enabled: Boolean, attempt: Int): String {
        ensureLoaded()
        return nativeAutoTasksCatchUpPlan(enabled, attempt)
    }

    fun waterControlCanStop(
        sessionAccountKey: String,
        sessionDeviceId: String,
        sessionPhase: String,
        account: String,
        device: String
    ): Boolean {
        ensureLoaded()
        return nativeWaterControlCanStop(sessionAccountKey, sessionDeviceId, sessionPhase, account, device)
    }

    fun waterControlIsCurrent(currentReservationId: Long?, reservationId: Long): Boolean {
        ensureLoaded()
        return nativeWaterControlIsCurrent(
            currentReservationId != null,
            currentReservationId ?: 0L,
            reservationId
        )
    }

    private external fun nativeMaskToken(token: String): String

    fun maskToken(token: String): String {
        ensureLoaded()
        return nativeMaskToken(token)
    }
}
