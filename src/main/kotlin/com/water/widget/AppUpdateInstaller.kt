package com.water.widget

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import java.io.File

/** Launches the system package installer for an update APK downloaded into the app cache. */
object AppUpdateInstaller {
    const val APK_MIME_TYPE = "application/vnd.android.package-archive"

    /**
     * Returns true when the system installer activity was launched. Returns false when the user
     * must first allow "install unknown apps" for this app; the matching settings page is opened.
     */
    fun install(context: Context, apk: File): Boolean {
        require(apk.isFile && apk.length() > 0L) { "安装包不存在或为空" }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !context.packageManager.canRequestPackageInstalls()) {
            val settings = Intent(
                Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:${context.packageName}")
            )
            context.startActivity(settings)
            return false
        }
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", apk)
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, APK_MIME_TYPE)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        context.startActivity(intent)
        return true
    }
}
