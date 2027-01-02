package com.water.widget

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class AppUpdatesTest {
    private fun release(tag: String, preview: Boolean = false, draft: Boolean = false, size: Int = 100) =
        JSONObject().put("tag_name", tag).put("prerelease", preview).put("draft", draft)
            .put("assets", JSONArray().put(JSONObject().put("name", "WaterWidget-$tag-release.apk")
                .put("size", size).put("state", "uploaded")))

    @Test fun usesNumericVersionsInsteadOfReleaseOrderOrLexicographicOrdering() {
        val releases = JSONArray().put(release("v5.9.9")).put(release("v5.10.0")).put(release("v5.4.6"))
        assertEquals("v5.10.0", AppUpdates.newest(releases, false)?.tag)
        assertTrue(ReleaseVersion.parse("5.4.4")!! > ReleaseVersion.parse("5.4.4-personal.10")!!)
        assertTrue(ReleaseVersion.parse("5.4.4-personal.10")!! > ReleaseVersion.parse("5.4.4-personal.2")!!)
        assertNull(ReleaseVersion.parse("v5.4.6/../../external"))
        assertNull(ReleaseVersion.parse("v999999999999999999999.0.0"))
    }

    @Test fun ignoresDraftsAndMissingApksAndRequiresOptInForPreviews() {
        val releases = JSONArray().put(release("v5.4.2-personal.1", true, true))
            .put(release("v5.4.5", true)).put(release("v5.4.6", size = 0))
        assertNull(AppUpdates.newest(releases, false))
        assertEquals("v5.4.5", AppUpdates.newest(releases, true)?.tag)
        releases.put(release("v5.4.6"))
        assertEquals("v5.4.6", AppUpdates.newest(releases, false)?.tag)
        assertEquals("https://github.com/l77788/life-798/releases/tag/v5.4.6", AppUpdates.newest(releases, false)?.url)
    }

    @Test fun previewSuffixIsNotTreatedAsStableWhenGithubFlagIsWrong() {
        assertNull(AppUpdates.newest(JSONArray().put(release("v9.0.0-personal.1")), false))
    }

    @Test fun themeSuffixVersionsParseAndOrderByPersonalRevision() {
        val previous = ReleaseVersion.parse("5.6.2-personal.4-bocchi")!!
        val current = ReleaseVersion.parse("5.6.2-personal.5-liquid-glass")!!
        val next = ReleaseVersion.parse("5.6.2-personal.6")!!
        assertEquals(5, current.revision)
        assertTrue(current > previous)
        assertTrue(next > current)
        val releases = JSONArray().put(release("v5.6.2-personal.4-bocchi", true))
            .put(release("v5.6.2-personal.5-liquid-glass", true))
            .put(release("v5.6.2-personal.6", true))
        assertEquals("v5.6.2-personal.6", AppUpdates.newest(releases, true)?.tag)
        assertNull("5.6.2-personal.5-liquid glass".let(ReleaseVersion::parse))
        assertNull(ReleaseVersion.parse("5.6.2-personal.5-../../etc"))
    }

    @Test fun newestCarriesDirectApkDownloadUrlSizeAndDigest() {
        val tag = "v5.6.2-personal.10"
        val url = "https://github.com/l77788/life-798/releases/download/$tag/WaterWidget-$tag-release.apk"
        val sha = "ab".repeat(32)
        val asset = JSONObject()
            .put("name", "WaterWidget-$tag-release.apk")
            .put("size", 20_000_000)
            .put("state", "uploaded")
            .put("browser_download_url", url)
            .put("digest", "sha256:$sha")
        val releases = JSONArray().put(
            JSONObject().put("tag_name", tag).put("prerelease", true).put("draft", false)
                .put("assets", JSONArray().put(asset))
        )
        val release = AppUpdates.newest(releases, true)!!
        assertEquals(url, release.downloadUrl)
        assertEquals(20_000_000L, release.apkSize)
        assertEquals(sha, release.apkSha256)
    }

    @Test fun releaseWithoutAssetUrlFallsBackToStandardGithubAssetUrl() {
        val tag = "v5.6.2-personal.10"
        val release = AppUpdates.newest(JSONArray().put(release(tag, true)), true)!!
        assertEquals(
            "https://github.com/l77788/life-798/releases/download/$tag/WaterWidget-$tag-release.apk",
            release.downloadUrl
        )
        assertNull(release.apkSha256)
    }

    @Test fun autoCheckPolicyHandlesIntervalsDisabledStateAndClockRollback() {
        assertFalse(AppUpdates.shouldCheck(UpdatePolicy.OFF, 100, 0))
        assertTrue(AppUpdates.shouldCheck(UpdatePolicy.DAILY, 100, 0))
        assertFalse(AppUpdates.shouldCheck(UpdatePolicy.DAILY, 200, 100))
        assertTrue(AppUpdates.shouldCheck(UpdatePolicy.DAILY, 86_400_100, 100))
        assertTrue(AppUpdates.shouldCheck(UpdatePolicy.DAILY, 50, 100))
        assertTrue(AppUpdates.shouldCheck(UpdatePolicy.ON_OPEN, 100, 100))
    }
}
