package com.water.widget

import org.json.JSONArray
import org.json.JSONObject

data class RechargeWallet(
    val endpointId: String,
    val name: String,
    val ownerId: String,
    val balance: Double
)

data class RechargeProduct(
    val id: String,
    val name: String,
    val price: Double,
    val originalPrice: Double?,
    val description: String
) {
    val hasDiscount: Boolean
        get() = RustCore.walletHasDiscount(price, originalPrice)

    val displayName: String
        get() = RustCore.walletNormalizeRechargeText(name)

    val displayDescription: String?
        get() = RustCore.walletDisplayDescription(name, description)

    val displayKey: List<Any?>
        get() = listOf(
            displayName,
            price,
            originalPrice,
            displayDescription?.let { RustCore.walletNormalizeRechargeText(it) }
        )
}

enum class AlipayResultKind {
    SUCCESS,
    PROCESSING,
    CANCELLED,
    FAILED
}

data class AlipayResult(
    val kind: AlipayResultKind,
    val message: String
)

/**
 * 钱包/充值响应解析。解析、去重与文案规范化已迁移到 Rust
 * （`rust/water-core/src/wallet.rs`），本类只负责数据类映射与 JNI 调用。
 */
object WalletResponseParser {
    fun dashboardBalance(response: JSONObject, endpointId: String?): Double? {
        val raw = RustCore.walletDashboardBalance(response.toString(), endpointId.orEmpty())
        return if (raw == "null") null else raw.toDouble()
    }

    fun parseWallets(response: JSONObject): List<RechargeWallet> {
        val arr = JSONArray(RustCore.walletParseWallets(response.toString()))
        val out = ArrayList<RechargeWallet>(arr.length())
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            out += RechargeWallet(
                endpointId = obj.getString("endpointId"),
                name = obj.getString("name"),
                ownerId = obj.getString("ownerId"),
                balance = obj.getDouble("balance")
            )
        }
        return out
    }

    fun parseProducts(response: JSONObject): List<RechargeProduct> {
        val arr = JSONArray(RustCore.walletParseProducts(response.toString()))
        val out = ArrayList<RechargeProduct>(arr.length())
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            out += RechargeProduct(
                id = obj.getString("id"),
                name = obj.getString("name"),
                price = obj.getDouble("price"),
                originalPrice = if (obj.isNull("originalPrice")) null else obj.getDouble("originalPrice"),
                description = obj.optString("description", "")
            )
        }
        return out
    }

    fun parseOrderId(response: JSONObject): String =
        RustCore.walletParseOrderId(response.toString())

    fun parsePaymentString(response: JSONObject): String =
        RustCore.walletParsePaymentString(response.toString())

    /**
     * 从账单详情里读充值订单状态。
     * 1/2/5 = 未确认，3 = 已付款，4 = 付款失败，9 = 已取消。
     */
    fun rechargeStatus(response: JSONObject, orderId: String): Int =
        RustCore.walletRechargeStatus(response.toString(), orderId)
}

object AlipayResultParser {
    fun parse(result: Map<String, String>): AlipayResult {
        val obj = JSONObject()
        for ((key, value) in result) obj.put(key, value)
        val out = JSONObject(RustCore.walletParseAlipayResult(obj.toString()))
        return AlipayResult(
            kind = AlipayResultKind.valueOf(out.getString("kind")),
            message = out.getString("message")
        )
    }
}

object ScoreExchangeParser {
    val amounts = listOf(100, 1000)

    fun requestBody(endpointId: String, score: Int): JSONObject =
        JSONObject(RustCore.scoreExchangeRequestBody(endpointId, score))

    fun totalScore(unitScore: Int, quantity: Int, available: Int): Int? {
        val raw = RustCore.scoreExchangeTotalScore(unitScore, quantity, available)
        return if (raw == "null") null else raw.toInt()
    }

    fun availableScore(response: JSONObject): Int =
        RustCore.scoreExchangeAvailableScore(response.toString())

    fun billId(response: JSONObject): String =
        RustCore.scoreExchangeBillId(response.toString())

    fun isCompleted(response: JSONObject, expectedBillId: String): Boolean =
        RustCore.scoreExchangeIsCompleted(response.toString(), expectedBillId)
}
