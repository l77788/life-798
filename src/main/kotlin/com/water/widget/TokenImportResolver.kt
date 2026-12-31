package com.water.widget

import org.json.JSONArray
import org.json.JSONObject

enum class ImportedTokenPlatform { MAIN, APP, UNKNOWN }

data class InspectedToken(
    val token: String,
    val valid: Boolean,
    val platform: ImportedTokenPlatform,
    val uid: String = "",
    val eid: String = "",
    val phone: String = "",
    val name: String = "",
    val error: String = ""
)

data class TokenImportCandidate(
    val inspection: InspectedToken,
    val requestedPlatforms: Set<ImportedTokenPlatform>
)

data class TokenImportResolution(
    val success: Boolean,
    val mainToken: String = "",
    val appToken: String = "",
    val uid: String = "",
    val eid: String = "",
    val phone: String = "",
    val name: String = "",
    val notices: List<String> = emptyList(),
    val error: String = ""
)

/**
 * 手动导入登录信息的在线探测结果解析与合并决策。
 *
 * 平台判定、冲突校验、自动纠正、去重与提示文案已迁移到 Rust
 * （`rust/water-core/src/token_import.rs`），本类只保留数据类与 JSON/JNI 适配。
 */
object TokenImportResolver {
    fun inspect(token: String, probe: JSONObject?, requestError: String?): InspectedToken {
        val obj = JSONObject(
            RustCore.tokenImportInspect(token, probe?.toString().orEmpty(), requestError.orEmpty())
        )
        return InspectedToken(
            token = obj.getString("token"),
            valid = obj.getBoolean("valid"),
            platform = ImportedTokenPlatform.valueOf(obj.getString("platform")),
            uid = obj.optString("uid", ""),
            eid = obj.optString("eid", ""),
            phone = obj.optString("phone", ""),
            name = obj.optString("name", ""),
            error = obj.optString("error", "")
        )
    }

    fun resolve(
        candidates: List<TokenImportCandidate>,
        expectedPhone: String,
        existingMainToken: String = "",
        existingAppToken: String = ""
    ): TokenImportResolution {
        val input = JSONArray()
        for (candidate in candidates) {
            val inspection = candidate.inspection
            val requested = JSONArray()
            for (platform in candidate.requestedPlatforms) requested.put(platform.name)
            input.put(
                JSONObject()
                    .put("token", inspection.token)
                    .put("valid", inspection.valid)
                    .put("platform", inspection.platform.name)
                    .put("uid", inspection.uid)
                    .put("eid", inspection.eid)
                    .put("phone", inspection.phone)
                    .put("name", inspection.name)
                    .put("error", inspection.error)
                    .put("requestedPlatforms", requested)
            )
        }
        val obj = JSONObject(
            RustCore.tokenImportResolve(
                input.toString(), expectedPhone, existingMainToken, existingAppToken
            )
        )
        val noticesArray = obj.optJSONArray("notices") ?: JSONArray()
        val notices = ArrayList<String>(noticesArray.length())
        for (i in 0 until noticesArray.length()) notices += noticesArray.getString(i)
        return TokenImportResolution(
            success = obj.getBoolean("success"),
            mainToken = obj.optString("mainToken", ""),
            appToken = obj.optString("appToken", ""),
            uid = obj.optString("uid", ""),
            eid = obj.optString("eid", ""),
            phone = obj.optString("phone", ""),
            name = obj.optString("name", ""),
            notices = notices,
            error = obj.optString("error", "")
        )
    }
}
