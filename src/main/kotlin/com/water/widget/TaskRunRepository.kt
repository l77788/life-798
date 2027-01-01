package com.water.widget

import android.os.Handler
import android.os.Looper
import com.water.widget.ui.TaskLogFormatter
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import org.json.JSONArray
import org.json.JSONObject

/**
 * 任务批次的进程级权威状态。
 *
 * 所有写入最终都归一到主线程，Activity、前台服务和 Compose 只观察同一个 StateFlow，
 * 避免页面重建或离开前台后丢失执行状态。
 */
enum class TaskLanePhase {
    PREPARING,
    LOADING,
    SIGNING_IN,
    LOADING_MISSIONS,
    RUNNING_MISSION,
    WAITING,
    COMPLETED,
    FAILED
}

enum class TaskRunResult {
    NONE,
    COMPLETED,
    PARTIAL,
    CANCELLED,
    FAILED
}

data class TaskLaneState(
    val laneId: Int,
    val laneCount: Int,
    val accountIndex: Int = 0,
    val accountCount: Int,
    val accountLabel: String = "",
    val currentTask: String = "准备运行",
    val phase: TaskLanePhase = TaskLanePhase.PREPARING,
    val gained: Int = 0
)

data class TaskRunState(
    val running: Boolean = false,
    val totalGained: Int = 0,
    val logs: List<String> = emptyList(),
    val lanes: List<TaskLaneState> = emptyList(),
    val result: TaskRunResult = TaskRunResult.NONE
)

/**
 * 纯状态归约器，Android 之外的 JVM 测试可直接验证任务状态与日志聚合。
 *
 * 归约规则已迁移到 Rust（`rust/water-core/src/task_run.rs`），本类负责
 * 数据类与 JSON 的编解码并通过 RustCore JNI 调用。
 */
object TaskRunReducer {
    fun start(lanes: List<TaskLaneState>): TaskRunState {
        val array = JSONArray()
        for (lane in lanes) array.put(laneJson(lane))
        return parseState(RustCore.taskRunStart(array.toString()))
    }

    fun appendLog(state: TaskRunState, rawLine: String): TaskRunState =
        parseState(RustCore.taskRunAppendLog(stateJson(state), rawLine))

    fun updateLane(
        state: TaskRunState,
        laneId: Int,
        accountIndex: Int? = null,
        accountLabel: String? = null,
        currentTask: String? = null,
        phase: TaskLanePhase? = null
    ): TaskRunState {
        val patch = JSONObject()
        if (accountIndex != null) patch.put("accountIndex", accountIndex)
        if (accountLabel != null) patch.put("accountLabel", accountLabel)
        if (currentTask != null) patch.put("currentTask", currentTask)
        if (phase != null) patch.put("phase", phase.name)
        return parseState(RustCore.taskRunUpdateLane(stateJson(state), laneId, patch.toString()))
    }

    fun addPoints(state: TaskRunState, laneId: Int, points: Int): TaskRunState =
        parseState(RustCore.taskRunAddPoints(stateJson(state), laneId, points))

    fun completeLane(state: TaskRunState, laneId: Int): TaskRunState =
        parseState(RustCore.taskRunCompleteLane(stateJson(state), laneId))

    fun finish(state: TaskRunState, partial: Boolean = false): TaskRunState =
        parseState(RustCore.taskRunFinish(stateJson(state), partial))

    fun cancel(state: TaskRunState, message: String): TaskRunState =
        parseState(RustCore.taskRunCancel(stateJson(state), message))

    fun fail(state: TaskRunState, message: String): TaskRunState =
        parseState(RustCore.taskRunFail(stateJson(state), message))

    private fun laneJson(lane: TaskLaneState): JSONObject = JSONObject()
        .put("laneId", lane.laneId)
        .put("laneCount", lane.laneCount)
        .put("accountIndex", lane.accountIndex)
        .put("accountCount", lane.accountCount)
        .put("accountLabel", lane.accountLabel)
        .put("currentTask", lane.currentTask)
        .put("phase", lane.phase.name)
        .put("gained", lane.gained)

    private fun stateJson(state: TaskRunState): String {
        val lanes = JSONArray()
        for (lane in state.lanes) lanes.put(laneJson(lane))
        val logs = JSONArray()
        for (line in state.logs) logs.put(line)
        return JSONObject()
            .put("running", state.running)
            .put("totalGained", state.totalGained)
            .put("logs", logs)
            .put("lanes", lanes)
            .put("result", state.result.name)
            .toString()
    }

    private fun parseState(raw: String): TaskRunState {
        val obj = JSONObject(raw)
        val lanesArr = obj.optJSONArray("lanes") ?: JSONArray()
        val lanes = ArrayList<TaskLaneState>(lanesArr.length())
        for (i in 0 until lanesArr.length()) {
            val lane = lanesArr.getJSONObject(i)
            lanes += TaskLaneState(
                laneId = lane.getInt("laneId"),
                laneCount = lane.getInt("laneCount"),
                accountIndex = lane.optInt("accountIndex", 0),
                accountCount = lane.getInt("accountCount"),
                accountLabel = lane.optString("accountLabel", ""),
                currentTask = lane.optString("currentTask", "准备运行"),
                phase = TaskLanePhase.valueOf(lane.optString("phase", "PREPARING")),
                gained = lane.optInt("gained", 0)
            )
        }
        val logsArr = obj.optJSONArray("logs") ?: JSONArray()
        val logs = ArrayList<String>(logsArr.length())
        for (i in 0 until logsArr.length()) logs += logsArr.getString(i)
        return TaskRunState(
            running = obj.getBoolean("running"),
            totalGained = obj.optInt("totalGained", 0),
            logs = logs,
            lanes = lanes,
            result = TaskRunResult.valueOf(obj.optString("result", "NONE"))
        )
    }
}

object TaskRunRepository {
    private val mainHandler = Handler(Looper.getMainLooper())
    private val _state = MutableStateFlow(TaskRunState())
    val state: StateFlow<TaskRunState> = _state.asStateFlow()

    fun start(lanes: List<TaskLaneState>) = mutate { TaskRunReducer.start(lanes) }

    fun appendLog(line: String) = mutate { TaskRunReducer.appendLog(it, line) }

    fun updateLane(
        laneId: Int,
        accountIndex: Int? = null,
        accountLabel: String? = null,
        currentTask: String? = null,
        phase: TaskLanePhase? = null
    ) = mutate {
        TaskRunReducer.updateLane(
            state = it,
            laneId = laneId,
            accountIndex = accountIndex,
            accountLabel = accountLabel,
            currentTask = currentTask,
            phase = phase
        )
    }

    fun addPoints(laneId: Int, points: Int) = mutate {
        TaskRunReducer.addPoints(it, laneId, points)
    }

    fun completeLane(laneId: Int) = mutate { TaskRunReducer.completeLane(it, laneId) }

    fun finish(partial: Boolean = false) = mutate { TaskRunReducer.finish(it, partial) }

    fun cancel(message: String) = mutate { TaskRunReducer.cancel(it, message) }

    fun fail(message: String) = mutate { TaskRunReducer.fail(it, message) }

    private fun mutate(reducer: (TaskRunState) -> TaskRunState) {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            _state.value = reducer(_state.value)
        } else {
            mainHandler.post { _state.value = reducer(_state.value) }
        }
    }
}
