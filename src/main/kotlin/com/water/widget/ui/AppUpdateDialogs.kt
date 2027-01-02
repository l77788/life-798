package com.water.widget.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.water.widget.UpdateDownloadState
import com.water.widget.UpdatePolicy
import com.water.widget.UpdateState
import java.io.File

/**
 * 自动检查更新频率选择。
 *
 * 上游用 AutoUpdateCheck 枚举，本地对应类型是 UpdatePolicy（OFF / ON_OPEN / DAILY / WEEKLY），
 * 语义与文案一致，这里只做类型映射。
 */
@Composable
fun AutoUpdateSettingsDialog(policy: UpdatePolicy, onSelect: (UpdatePolicy) -> Unit, onDismiss: () -> Unit) {
    AlertDialog(onDismissRequest = onDismiss, title = { Text("自动检查更新") }, text = {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("打开应用时，按所选频率检查新版本。", color = MaterialTheme.colorScheme.onSurfaceVariant)
            UpdatePolicy.entries.forEach { item ->
                Row(modifier = Modifier.fillMaxWidth().selectable(selected = item == policy,
                    role = Role.RadioButton, onClick = { onSelect(item) }).padding(vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically) {
                    RadioButton(selected = item == policy, onClick = null)
                    Text(item.label, modifier = Modifier.padding(start = 8.dp))
                }
            }
        }
    }, confirmButton = { TextButton(onClick = onDismiss) { Text("完成") } })
}

/**
 * 检查更新结果 / 应用内直接下载安装。
 *
 * 发现新版本时不再只跳转网页：可直接在弹窗内下载 APK（带进度），完成后一键拉起系统安装器；
 * 「前往发布页」保留为备用入口。没有新版本或检查失败时显示结果说明。
 */
@Composable
fun AppUpdateResultDialog(
    state: UpdateState,
    onDownload: () -> Unit,
    onInstall: (File) -> Unit,
    onOpenRelease: (String) -> Unit,
    onDismiss: () -> Unit
) {
    val release = state.available
    if (release != null) {
        val download = state.download
        AlertDialog(
            onDismissRequest = onDismiss,
            title = { Text("发现新版本 ${release.tag}") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(
                        release.notes.ifBlank { "新版本已发布，可直接在应用内下载安装。" },
                        modifier = Modifier.heightIn(max = 220.dp).verticalScroll(rememberScrollState()),
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                    when (download) {
                        UpdateDownloadState.Idle -> Text(
                            if (release.apkSize > 0L) {
                                "安装包 ${formatUpdateBytes(release.apkSize)}，点击「立即下载」直接安装，无需再翻网页。"
                            } else {
                                "点击「立即下载」在应用内下载并安装，无需再翻网页。"
                            },
                            color = MaterialTheme.colorScheme.onSurface
                        )
                        is UpdateDownloadState.Downloading -> {
                            val fraction = if (download.total > 0L) {
                                (download.downloaded.toFloat() / download.total).coerceIn(0f, 1f)
                            } else {
                                null
                            }
                            if (fraction != null) {
                                LinearProgressIndicator(
                                    progress = { fraction },
                                    modifier = Modifier.fillMaxWidth()
                                )
                            } else {
                                LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                            }
                            Text(
                                buildString {
                                    append("正在下载安装包… ")
                                    if (fraction != null) append("${(fraction * 100).toInt()}% · ")
                                    append(formatUpdateBytes(download.downloaded))
                                    if (download.total > 0L) append(" / ${formatUpdateBytes(download.total)}")
                                },
                                color = MaterialTheme.colorScheme.onSurface,
                                fontWeight = FontWeight.Medium
                            )
                            Text(
                                "下载在后台继续，请保持应用运行；完成后点「立即安装」。",
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                style = MaterialTheme.typography.bodySmall
                            )
                        }
                        is UpdateDownloadState.Ready -> Text(
                            "下载完成（${formatUpdateBytes(download.file.length())}），点击「立即安装」完成更新。",
                            color = MaterialTheme.colorScheme.primary,
                            fontWeight = FontWeight.SemiBold
                        )
                        is UpdateDownloadState.Failed -> Text(
                            "下载失败：${download.message}",
                            color = MaterialTheme.colorScheme.error
                        )
                    }
                    TextButton(onClick = { onOpenRelease(release.url) }) {
                        Text("打不开下载？前往发布页")
                    }
                }
            },
            confirmButton = {
                when (download) {
                    UpdateDownloadState.Idle -> TextButton(onClick = onDownload) { Text("立即下载") }
                    is UpdateDownloadState.Downloading -> TextButton(onClick = {}, enabled = false) { Text("下载中…") }
                    is UpdateDownloadState.Ready -> TextButton(onClick = { onInstall(download.file) }) { Text("立即安装") }
                    is UpdateDownloadState.Failed -> TextButton(onClick = onDownload) { Text("重试下载") }
                }
            },
            dismissButton = {
                TextButton(onClick = onDismiss) { Text(if (download is UpdateDownloadState.Ready) "关闭" else "稍后") }
            }
        )
    } else if (!state.checking && state.message.isNotBlank()) {
        AlertDialog(
            onDismissRequest = onDismiss,
            title = { Text("检查更新") },
            text = { Text(state.message) },
            confirmButton = { TextButton(onClick = onDismiss) { Text("知道了") } }
        )
    }
}

private fun formatUpdateBytes(bytes: Long): String = when {
    bytes >= 1024L * 1024L -> "%.1f MB".format(bytes / (1024.0 * 1024.0))
    bytes >= 1024L -> "%.0f KB".format(bytes / 1024.0)
    else -> "$bytes B"
}
