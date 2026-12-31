package com.water.widget.ui

import com.water.widget.RustCore
import org.json.JSONArray
import org.json.JSONObject

/**
 * 将执行层的诊断信息转换成适合直接展示给用户的运行记录。
 * 调度、并发和 Token 复用策略仍由执行层负责，但不占用界面日志空间。
 *
 * 格式化、成功记录聚合与按账号分组规则已迁移到 Rust
 * （`rust/water-core/src/task_log.rs`），本类只保留数据类与 JSON/JNI 适配。
 */
data class TaskLogGroup(val account: String?, val lines: List<String>)

object TaskLogFormatter {
    fun readableText(message: String): String = RustCore.taskLogReadableText(message)

    fun format(raw: String): String? = RustCore.taskLogFormat(raw)

    fun append(logs: List<String>, raw: String, maxEntries: Int = 80): List<String> {
        val out = JSONArray(RustCore.taskLogAppend(JSONArray(logs).toString(), raw, maxEntries))
        val result = ArrayList<String>(out.length())
        for (i in 0 until out.length()) result += out.getString(i)
        return result
    }

    fun groupByAccount(logs: List<String>): List<TaskLogGroup> {
        val arr = JSONArray(RustCore.taskLogGroupByAccount(JSONArray(logs).toString()))
        val result = ArrayList<TaskLogGroup>(arr.length())
        for (i in 0 until arr.length()) {
            val obj = arr.getJSONObject(i)
            val account = if (obj.isNull("account")) null else obj.getString("account")
            val linesArr = obj.getJSONArray("lines")
            val lines = ArrayList<String>(linesArr.length())
            for (j in 0 until linesArr.length()) lines += linesArr.getString(j)
            result += TaskLogGroup(account, lines)
        }
        return result
    }

    fun isFailure(line: String): Boolean = RustCore.taskLogIsFailure(line)
}
