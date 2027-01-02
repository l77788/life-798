package com.water.widget

import android.app.Application
import android.content.Context
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.IOException
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

/**
 * 应用发布版本号（如 `v5.6.2-personal.10`）。
 *
 * 解析与排序规则已迁移到 Rust（`rust/water-core/src/app_updates.rs`），
 * 本类保留字段与 JSON/JNI 适配。
 */
data class ReleaseVersion(val major: Long, val minor: Long, val patch: Long, val suffix: String?, val revision: Long) : Comparable<ReleaseVersion> {
    override fun compareTo(other: ReleaseVersion): Int =
        RustCore.appUpdatesCompareVersions(toJson().toString(), other.toJson().toString())

    internal fun toJson(): JSONObject = JSONObject()
        .put("major", major)
        .put("minor", minor)
        .put("patch", patch)
        .put("suffix", suffix ?: JSONObject.NULL)
        .put("revision", revision)

    companion object {
        fun parse(value: String): ReleaseVersion? {
            val raw = RustCore.appUpdatesParseVersion(value) ?: return null
            return fromJson(JSONObject(raw))
        }

        internal fun fromJson(obj: JSONObject): ReleaseVersion {
            val suffix = if (obj.isNull("suffix")) null else obj.optString("suffix", "").ifBlank { null }
            return ReleaseVersion(
                major = obj.getLong("major"),
                minor = obj.getLong("minor"),
                patch = obj.getLong("patch"),
                suffix = suffix,
                revision = obj.getLong("revision")
            )
        }
    }
}

data class AppRelease(
    val tag: String,
    val version: ReleaseVersion,
    val notes: String,
    val prerelease: Boolean,
    val apkUrl: String = "",
    val apkSize: Long = 0L,
    val apkSha256: String? = null
) {
    val url: String get() = "${AppUpdates.REPOSITORY_URL}/releases/tag/$tag"

    /** GitHub release asset URL; older API payloads without it fall back to the standard layout. */
    val downloadUrl: String
        get() = apkUrl.ifBlank { "${AppUpdates.REPOSITORY_URL}/releases/download/$tag/WaterWidget-$tag-release.apk" }
}

object AppUpdates {
    const val REPOSITORY_URL = "https://github.com/l77788/life-798"
    private const val API_URL = "https://api.github.com/repos/l77788/life-798/releases?per_page=100"
    fun prefs(context: Context) = context.getSharedPreferences("app_updates", Context.MODE_PRIVATE)
    fun policy(context: Context) = prefs(context).getString("policy", "DAILY").let { saved ->
        UpdatePolicy.entries.firstOrNull { it.name == saved } ?: UpdatePolicy.DAILY
    }
    // 个人版 Release 全部以 GitHub Pre-release 发布（tag 形如 v5.6.2-personal.N），所以默认纳入
    // 预发布；用户仍可在「自动检查更新」里手动关闭。
    fun includePrereleases(context: Context) = prefs(context).getBoolean("prereleases", true)

    fun shouldCheck(policy: UpdatePolicy, now: Long, last: Long) =
        RustCore.appUpdatesShouldCheck(policy.name, now, last)

    fun newest(releases: JSONArray, includePrereleases: Boolean): AppRelease? {
        val raw = RustCore.appUpdatesNewest(releases.toString(), includePrereleases) ?: return null
        val obj = JSONObject(raw)
        val digest = obj.optString("apkDigest")
        val sha256 = digest.removePrefix("sha256:")
            .takeIf { digest.startsWith("sha256:") && it.length == 64 && it.all { c -> c.isDigit() || c in 'a'..'f' || c in 'A'..'F' } }
            ?.lowercase()
        return AppRelease(
            tag = obj.getString("tag"),
            version = ReleaseVersion.fromJson(obj.getJSONObject("version")),
            notes = obj.optString("notes", ""),
            prerelease = obj.getBoolean("prerelease"),
            apkUrl = obj.optString("apkUrl", ""),
            apkSize = obj.optLong("apkSize", 0L),
            apkSha256 = sha256
        )
    }

    suspend fun fetch(includePrereleases: Boolean): AppRelease? = withContext(Dispatchers.IO) {
        val connection = URL(API_URL).openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = 15_000
            connection.readTimeout = 15_000
            connection.setRequestProperty("Accept", "application/vnd.github+json")
            connection.setRequestProperty("User-Agent", "WaterWidget/${BuildConfig.VERSION_NAME}")
            // No account token is ever attached to GitHub requests.
            val code = connection.responseCode
            if (code == 403 || code == 429) throw IOException("GitHub 暂时限流，请稍后重试或打开项目发布页")
            if (code != 200) throw IOException("更新检查失败（HTTP $code）")
            val body = connection.inputStream.bufferedReader().use { it.readText() }
            newest(JSONArray(body), includePrereleases)
        } finally {
            connection.disconnect()
        }
    }
}

enum class UpdatePolicy(val label: String, val interval: Long) {
    OFF("关闭", Long.MAX_VALUE), ON_OPEN("每次打开", 0), DAILY("每天一次", 86_400_000), WEEKLY("每周一次", 604_800_000)
}

/** Progress of the in-app APK download for the available update. */
sealed interface UpdateDownloadState {
    data object Idle : UpdateDownloadState
    data class Downloading(val downloaded: Long, val total: Long) : UpdateDownloadState
    data class Ready(val file: java.io.File) : UpdateDownloadState
    data class Failed(val message: String) : UpdateDownloadState
}

data class UpdateState(
    val checking: Boolean = false,
    val message: String = "当前版本 v${BuildConfig.VERSION_NAME}",
    val available: AppRelease? = null,
    val download: UpdateDownloadState = UpdateDownloadState.Idle
)

class AppUpdateViewModel(application: Application) : AndroidViewModel(application) {
    private val mutableState = MutableStateFlow(UpdateState())
    val state = mutableState.asStateFlow()
    private var downloadJob: kotlinx.coroutines.Job? = null

    fun check(manual: Boolean = false) {
        val context = getApplication<Application>()
        if (state.value.checking) return
        val prefs = AppUpdates.prefs(context)
        if (!manual && !AppUpdates.shouldCheck(AppUpdates.policy(context), System.currentTimeMillis(), prefs.getLong("last_attempt", 0))) return
        prefs.edit().putLong("last_attempt", System.currentTimeMillis()).apply()
        mutableState.value = state.value.copy(checking = true, message = "正在检查更新…")
        viewModelScope.launch {
            try {
                val release = AppUpdates.fetch(AppUpdates.includePrereleases(context))
                val current = ReleaseVersion.parse(BuildConfig.VERSION_NAME)
                if (current == null) {
                    mutableState.value = UpdateState(message = "无法识别当前版本 v${BuildConfig.VERSION_NAME}，请前往发布页手动检查")
                    return@launch
                }
                val previous = mutableState.value
                val newer = release?.takeIf { it.version > current }
                // Keep a finished/ongoing download for the same release when re-checking.
                val keepDownload = newer != null && previous.available?.tag == newer.tag &&
                    previous.download !is UpdateDownloadState.Failed
                mutableState.value = UpdateState(message = when {
                    newer != null -> "发现${if (newer.prerelease) "预发布" else "正式"}版本 ${newer.tag}"
                    release == null -> "没有可用的${if (AppUpdates.includePrereleases(context)) "已发布" else "正式"}版本（草稿不会显示）"
                    else -> "已是最新版本，仓库最新为 ${release.tag}"
                }, available = newer, download = if (keepDownload) previous.download else UpdateDownloadState.Idle)
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                mutableState.value = UpdateState(message = error.message ?: "检查更新失败，请稍后重试")
            }
        }
    }

    /** Starts (or retries) downloading the available update APK into app cache. */
    fun download() {
        val release = state.value.available ?: return
        if (state.value.download is UpdateDownloadState.Downloading) return
        val context = getApplication<Application>()
        val directory = File(context.cacheDir, "updates").apply { mkdirs() }
        val target = File(directory, "WaterWidget-${release.tag}-release.apk")
        // Drop stale partial / older update files so the cache does not grow indefinitely.
        directory.listFiles()
            ?.filter { it != target && (it.name.endsWith(".apk") || it.name.endsWith(".part")) }
            ?.forEach { runCatching { it.delete() } }
        mutableState.value = state.value.copy(
            download = UpdateDownloadState.Downloading(0L, release.apkSize)
        )
        downloadJob = viewModelScope.launch {
            try {
                val file = withContext(Dispatchers.IO) {
                    downloadApk(context, release, target) { done, total ->
                        mutableState.value = mutableState.value.copy(
                            download = UpdateDownloadState.Downloading(done, total)
                        )
                    }
                }
                mutableState.value = mutableState.value.copy(download = UpdateDownloadState.Ready(file))
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                mutableState.value = mutableState.value.copy(
                    download = UpdateDownloadState.Failed(error.message ?: "下载失败，请检查网络后重试")
                )
            }
        }
    }

    private fun downloadApk(
        context: Application,
        release: AppRelease,
        target: File,
        onProgress: (Long, Long) -> Unit
    ): File {
        // Reuse a verified download from an earlier attempt.
        if (target.isFile && (release.apkSize <= 0L || target.length() == release.apkSize) &&
            sha256Matches(target, release.apkSha256)
        ) {
            return target
        }
        target.delete()
        val temp = File(target.parentFile, target.name + ".part")
        temp.delete()
        val connection = URL(release.downloadUrl).openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = 20_000
            connection.readTimeout = 45_000
            connection.instanceFollowRedirects = true
            connection.setRequestProperty("Accept", "application/octet-stream")
            connection.setRequestProperty("User-Agent", "WaterWidget/${BuildConfig.VERSION_NAME}")
            val code = connection.responseCode
            if (code != HttpURLConnection.HTTP_OK) throw IOException("下载失败（HTTP $code）")
            val total = when {
                release.apkSize > 0L -> release.apkSize
                connection.contentLengthLong > 0L -> connection.contentLengthLong
                else -> -1L
            }
            var downloaded = 0L
            var lastReported = 0L
            connection.inputStream.use { input ->
                FileOutputStream(temp).use { output ->
                    val buffer = ByteArray(64 * 1024)
                    while (true) {
                        val read = input.read(buffer)
                        if (read < 0) break
                        output.write(buffer, 0, read)
                        downloaded += read
                        if (downloaded - lastReported >= 256 * 1024) {
                            lastReported = downloaded
                            onProgress(downloaded, total)
                        }
                    }
                    output.flush()
                }
            }
            if (release.apkSize > 0L && downloaded != release.apkSize) {
                throw IOException("下载不完整（$downloaded / ${release.apkSize} 字节），请重试")
            }
            if (!sha256Matches(temp, release.apkSha256)) {
                throw IOException("安装包 SHA-256 校验失败，请重试或前往发布页下载")
            }
            if (!temp.renameTo(target)) {
                temp.copyTo(target, overwrite = true)
                temp.delete()
            }
            onProgress(downloaded, total)
            return target
        } catch (error: Exception) {
            temp.delete()
            throw error
        } finally {
            connection.disconnect()
        }
    }

    private fun sha256Matches(file: File, expected: String?): Boolean {
        if (expected.isNullOrBlank()) return true
        return try {
            val digest = MessageDigest.getInstance("SHA-256")
            file.inputStream().use { input ->
                val buffer = ByteArray(64 * 1024)
                while (true) {
                    val read = input.read(buffer)
                    if (read < 0) break
                    digest.update(buffer, 0, read)
                }
            }
            val actual = digest.digest().joinToString("") { "%02x".format(it) }
            actual.equals(expected, ignoreCase = true)
        } catch (_: Exception) {
            false
        }
    }
}
