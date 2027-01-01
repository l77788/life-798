package com.water.widget

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** JNI 冒烟测试：任务完成数、设备收藏结果与钱包页辅助函数。 */
class WalletTaskHelpersTest {
    @Test
    fun todayDoneCountsAggregatesFromMidnight() {
        val start = 1_700_000_000_000L
        val response = JSONObject()
            .put("code", 0)
            .put(
                "data",
                JSONArray()
                    .put(JSONObject().put("ctime", start - 1).put("data", JSONObject().put("adId", "old")))
                    .put(JSONObject().put("ctime", start).put("data", JSONObject().put("adId", "a")))
                    .put(JSONObject().put("ctime", start + 5).put("data", JSONObject().put("adId", "a")))
                    .put(JSONObject().put("ctime", start + 7).put("data", JSONObject().put("adId", "b")))
                    .put(JSONObject().put("ctime", start + 8).put("data", JSONObject().put("adId", "  ")))
            )
        val out = JSONObject(RustCore.taskTodayDoneCounts(response.toString(), start))
        assertEquals(2, out.length())
        assertEquals(2, out.getInt("a"))
        assertEquals(1, out.getInt("b"))
        assertEquals("{}", RustCore.taskTodayDoneCounts("{\"code\":-99}", start))
    }

    @Test
    fun favoriteResultMapsCode() {
        val added = JSONObject(RustCore.ilifeFavoriteResult("{\"code\":0}", false))
        assertEquals("已同步收藏", added.getString("text"))
        assertTrue(added.isNull("error"))
        val removed = JSONObject(RustCore.ilifeFavoriteResult("{\"code\":0}", true))
        assertEquals("已移除", removed.getString("text"))
        assertTrue(removed.isNull("error"))
        val expired = JSONObject(RustCore.ilifeFavoriteResult("{\"code\":-99}", false))
        assertEquals("TOKEN_EXPIRED", expired.getString("error"))
        assertTrue(expired.isNull("text"))
        val fallback = JSONObject(RustCore.ilifeFavoriteResult("{\"code\":-7,\"msg\":\"\"}", false))
        assertEquals("code=-7", fallback.getString("error"))
        val server = JSONObject(RustCore.ilifeFavoriteResult("{\"code\":-7,\"msg\":\"设备不存在\"}", true))
        assertEquals("设备不存在", server.getString("error"))
    }

    @Test
    fun walletAccountKeyDisplayNameAndMoneyMatchOriginalBehavior() {
        assertEquals(
            "13800000000\u0000ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            RustCore.walletAccountKey("13800000000", "abc")
        )
        assertEquals("小明", RustCore.walletAccountDisplayName("小明", "13800000000"))
        assertEquals("13800000000", RustCore.walletAccountDisplayName("  ", "13800000000"))
        assertEquals("当前账户", RustCore.walletAccountDisplayName(null, null))
        assertEquals("当前账户", RustCore.walletAccountDisplayName("", "   "))
        assertEquals("12.50", RustCore.walletMoneyText(12.5))
        assertEquals("2.68", RustCore.walletMoneyText(2.675))
        assertEquals("1000.00", RustCore.walletMoneyText(1000.0))
    }
}
