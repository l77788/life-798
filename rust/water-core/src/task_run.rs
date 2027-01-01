//! Pure task-run state reducer.
//!
//! Migrated from `TaskRunReducer` in `TaskRunRepository.kt`. The Android
//! `TaskRunRepository` (Handler / StateFlow) stays in Kotlin and calls these
//! operations through JNI. State and lanes are passed as JSON.

use crate::task_log;
use serde_json::{json, Map, Value};

fn value_to_i64(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn opt_int(obj: &Map<String, Value>, key: &str, default: i64) -> i64 {
    obj.get(key).and_then(value_to_i64).unwrap_or(default)
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn normalize_lane(value: &Value) -> Value {
    let obj = value.as_object().cloned().unwrap_or_default();
    json!({
        "laneId": opt_int(&obj, "laneId", 0),
        "laneCount": opt_int(&obj, "laneCount", 0),
        "accountIndex": opt_int(&obj, "accountIndex", 0),
        "accountCount": opt_int(&obj, "accountCount", 0),
        "accountLabel": opt_string(&obj, "accountLabel", ""),
        "currentTask": opt_string(&obj, "currentTask", "准备运行"),
        "phase": opt_string(&obj, "phase", "PREPARING"),
        "gained": opt_int(&obj, "gained", 0),
    })
}

fn parse_state(state_json: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_str(state_json).map_err(|e| e.to_string())?;
    if !value.is_object() {
        return Err("state must be an object".to_string());
    }
    Ok(value)
}

fn lane_phase(lane: &Value) -> String {
    lane.get("phase")
        .and_then(Value::as_str)
        .unwrap_or("PREPARING")
        .to_string()
}

fn lane_id(lane: &Value) -> i64 {
    lane.get("laneId").and_then(value_to_i64).unwrap_or(0)
}

/// Mirrors `TaskRunReducer.start`.
pub fn start(lanes_json: &str) -> Result<String, String> {
    let lanes: Vec<Value> = serde_json::from_str(lanes_json).map_err(|e| e.to_string())?;
    let lanes: Vec<Value> = lanes.iter().map(normalize_lane).collect();
    let state = json!({
        "running": true,
        "totalGained": 0,
        "logs": [],
        "lanes": lanes,
        "result": "NONE",
    });
    serde_json::to_string(&state).map_err(|e| e.to_string())
}

fn append_log_value(mut state: Value, raw: &str) -> Result<Value, String> {
    let logs = state.get("logs").cloned().unwrap_or_else(|| json!([]));
    let updated_json = task_log::append(&logs.to_string(), raw, 80)?;
    let updated: Value = serde_json::from_str(&updated_json).map_err(|e| e.to_string())?;
    state["logs"] = updated;
    Ok(state)
}

/// Mirrors `TaskRunReducer.appendLog`.
pub fn append_log(state_json: &str, raw: &str) -> Result<String, String> {
    let state = parse_state(state_json)?;
    let updated = append_log_value(state, raw)?;
    serde_json::to_string(&updated).map_err(|e| e.to_string())
}

fn update_lane_value(mut state: Value, lane_id_value: i64, patch: &Map<String, Value>) -> Value {
    if let Some(lanes) = state.get_mut("lanes").and_then(Value::as_array_mut) {
        for lane in lanes.iter_mut() {
            if lane_id(lane) != lane_id_value {
                continue;
            }
            if let Some(obj) = lane.as_object_mut() {
                for field in ["accountIndex", "accountLabel", "currentTask", "phase"] {
                    if let Some(replacement) = patch.get(field) {
                        obj.insert(field.to_string(), replacement.clone());
                    }
                }
            }
        }
    }
    state
}

/// Mirrors `TaskRunReducer.updateLane`: `patch_json` only carries the
/// non-null replacement fields from Kotlin.
pub fn update_lane(state_json: &str, lane_id_value: i64, patch_json: &str) -> Result<String, String> {
    let state = parse_state(state_json)?;
    let patch: Value = serde_json::from_str(patch_json).map_err(|e| e.to_string())?;
    let patch = patch
        .as_object()
        .ok_or_else(|| "patch must be an object".to_string())?;
    let updated = update_lane_value(state, lane_id_value, patch);
    serde_json::to_string(&updated).map_err(|e| e.to_string())
}

/// Mirrors `TaskRunReducer.addPoints`.
pub fn add_points(state_json: &str, lane_id_value: i64, points: i64) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    if points <= 0 {
        return serde_json::to_string(&state).map_err(|e| e.to_string());
    }
    let total = state.get("totalGained").and_then(value_to_i64).unwrap_or(0);
    state["totalGained"] = json!(total + points);
    if let Some(lanes) = state.get_mut("lanes").and_then(Value::as_array_mut) {
        for lane in lanes.iter_mut() {
            if lane_id(lane) == lane_id_value {
                if let Some(obj) = lane.as_object_mut() {
                    let gained = obj.get("gained").and_then(value_to_i64).unwrap_or(0);
                    obj.insert("gained".to_string(), json!(gained + points));
                }
            }
        }
    }
    serde_json::to_string(&state).map_err(|e| e.to_string())
}

/// Mirrors `TaskRunReducer.completeLane`.
pub fn complete_lane(state_json: &str, lane_id_value: i64) -> Result<String, String> {
    let state = parse_state(state_json)?;
    let mut patch = Map::new();
    patch.insert("currentTask".to_string(), json!("本通道已完成"));
    patch.insert("phase".to_string(), json!("COMPLETED"));
    let updated = update_lane_value(state, lane_id_value, &patch);
    serde_json::to_string(&updated).map_err(|e| e.to_string())
}

/// Mirrors `TaskRunReducer.finish`.
pub fn finish(state_json: &str, partial: bool) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    state["running"] = json!(false);
    if let Some(lanes) = state.get_mut("lanes").and_then(Value::as_array_mut) {
        for lane in lanes.iter_mut() {
            if let Some(obj) = lane.as_object_mut() {
                obj.insert("currentTask".to_string(), json!("已完成"));
                obj.insert("phase".to_string(), json!("COMPLETED"));
            }
        }
    }
    state["result"] = json!(if partial { "PARTIAL" } else { "COMPLETED" });
    serde_json::to_string(&state).map_err(|e| e.to_string())
}

/// Mirrors `TaskRunReducer.cancel`.
pub fn cancel(state_json: &str, message: &str) -> Result<String, String> {
    let state = parse_state(state_json)?;
    let mut updated = append_log_value(state, message)?;
    updated["running"] = json!(false);
    updated["result"] = json!("CANCELLED");
    serde_json::to_string(&updated).map_err(|e| e.to_string())
}

/// Mirrors `TaskRunReducer.fail`.
pub fn fail(state_json: &str, message: &str) -> Result<String, String> {
    let state = parse_state(state_json)?;
    let mut updated = append_log_value(state, message)?;
    updated["running"] = json!(false);
    if let Some(lanes) = updated.get_mut("lanes").and_then(Value::as_array_mut) {
        for lane in lanes.iter_mut() {
            if lane_phase(lane) == "COMPLETED" {
                continue;
            }
            if let Some(obj) = lane.as_object_mut() {
                obj.insert("currentTask".to_string(), json!("运行失败"));
                obj.insert("phase".to_string(), json!("FAILED"));
            }
        }
    }
    updated["result"] = json!("FAILED");
    serde_json::to_string(&updated).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn lanes_json() -> String {
        json!([
            {"laneId": 1, "laneCount": 2, "accountCount": 1},
            {"laneId": 2, "laneCount": 2, "accountCount": 1}
        ])
        .to_string()
    }

    fn parse(raw: String) -> Value {
        serde_json::from_str(&raw).unwrap()
    }

    #[test]
    fn accumulates_points_per_lane_and_for_whole_run() {
        let state = start(&lanes_json()).unwrap();
        let state = add_points(&state, 1, 5).unwrap();
        let state = parse(add_points(&state, 2, 10).unwrap());
        assert_eq!(15, state["totalGained"]);
        let lanes = state["lanes"].as_array().unwrap();
        assert_eq!(5, lanes[0]["gained"]);
        assert_eq!(10, lanes[1]["gained"]);
        let unchanged = parse(add_points(&state.to_string(), 1, 0).unwrap());
        assert_eq!(state, unchanged);
    }

    #[test]
    fn keeps_per_account_log_lines() {
        let state = start(&lanes_json()).unwrap();
        let state = append_log(&state, "[账号甲] 签到成功 +5分").unwrap();
        let state = parse(append_log(&state, "[账号乙] 签到成功 +5分").unwrap());
        assert_eq!(
            json!(["[账号甲] 签到成功 +5分", "[账号乙] 签到成功 +5分"]),
            state["logs"]
        );
    }

    #[test]
    fn tracks_structured_lane_task_and_completion() {
        let state = start(&lanes_json()).unwrap();
        let patch = json!({
            "accountIndex": 1,
            "accountLabel": "账号乙",
            "currentTask": "[APP] 浏览任务",
            "phase": "RUNNING_MISSION"
        });
        let state = update_lane(&state, 2, &patch.to_string()).unwrap();
        let state = parse(complete_lane(&state, 2).unwrap());
        let lane = state["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|lane| lane["laneId"] == 2)
            .unwrap();
        assert_eq!("账号乙", lane["accountLabel"]);
        assert_eq!("COMPLETED", lane["phase"]);
        assert_eq!("本通道已完成", lane["currentTask"]);
        assert_eq!("PREPARING", state["lanes"][0]["phase"]);
    }

    #[test]
    fn cancel_retains_progress_and_makes_run_restartable() {
        let state = start(&lanes_json()).unwrap();
        let state = add_points(&state, 1, 5).unwrap();
        let state = parse(cancel(&state, "任务达到系统运行时限，已安全停止。").unwrap());
        assert_eq!(false, state["running"]);
        assert_eq!(5, state["totalGained"]);
        assert_eq!("CANCELLED", state["result"]);
        assert!(state["logs"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .as_str()
            .unwrap()
            .contains("系统运行时限"));
    }

    #[test]
    fn partial_finish_retains_points_and_marks_result() {
        let state = start(&lanes_json()).unwrap();
        let state = add_points(&state, 1, 15).unwrap();
        let state = parse(finish(&state, true).unwrap());
        assert_eq!(false, state["running"]);
        assert_eq!(15, state["totalGained"]);
        assert_eq!("PARTIAL", state["result"]);
        assert!(state["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|lane| lane["phase"] == "COMPLETED" && lane["currentTask"] == "已完成"));
    }

    #[test]
    fn lease_conflict_failure_is_visible_and_restartable() {
        let message = "上一次任务请求仍在收尾，请约半分钟后重试。";
        let state = start(&lanes_json()).unwrap();
        let state = parse(fail(&state, message).unwrap());
        assert_eq!(false, state["running"]);
        assert_eq!("FAILED", state["result"]);
        assert_eq!(message, state["logs"].as_array().unwrap().last().unwrap());
        assert!(state["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|lane| lane["phase"] == "FAILED" && lane["currentTask"] == "运行失败"));
    }

    #[test]
    fn fail_keeps_already_completed_lanes() {
        let state = start(&lanes_json()).unwrap();
        let state = parse(complete_lane(&state, 1).unwrap());
        let state = parse(fail(&state.to_string(), "boom").unwrap());
        let lanes = state["lanes"].as_array().unwrap();
        assert_eq!("COMPLETED", lanes[0]["phase"]);
        assert_eq!("FAILED", lanes[1]["phase"]);
    }
}

