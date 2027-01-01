//! Widget text and device-action label derivation.
//!
//! Migrated from the pure parts of `WidgetSupport.readInfo` /
//! `WidgetSupport.deviceActionLabel` in `WidgetSupport.kt`. Android
//! RemoteViews and data-source lookups stay in Kotlin.

use serde_json::{json, Map, Value};

fn format_grouped(value: i64) -> String {
    let digits = value.abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    let first = digits.len() % 3;
    let mut index = 0;
    if first > 0 {
        out.push_str(&digits[..first]);
        index = first;
    }
    while index < digits.len() {
        if !out.is_empty() {
            out.push(',');
        }
        out.push_str(&digits[index..index + 3]);
        index += 3;
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Mirrors `WidgetSupport.deviceActionLabel`: when the active session belongs
/// to `did`, show the phase label; otherwise show "启动设备".
pub fn device_action_label(
    has_session: bool,
    session_device_id: &str,
    phase_label: &str,
    did: Option<&str>,
) -> String {
    match did {
        Some(did) if has_session && !did.is_empty() && session_device_id == did => {
            phase_label.to_string()
        }
        _ => "启动设备".to_string(),
    }
}

/// Mirrors `deviceAction.removeSuffix("设备")`.
pub fn short_label(action: &str) -> String {
    action.strip_suffix("设备").unwrap_or(action).to_string()
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn value_to_i64(value: &Value) -> i64 {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

/// Input JSON: `score`, `running`, `result`, `totalGained`,
/// `lanes: [{phase, currentTask}]`, `todayWaterText`, `todayCostText`.
/// Returns `{scoreText, taskStatus, taskCompact, taskDetail, usageText}`.
pub fn build_texts(input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let input = value
        .as_object()
        .ok_or_else(|| "widget input must be an object".to_string())?;
    let score = input.get("score").map(value_to_i64).unwrap_or(0);
    let running = input.get("running").and_then(Value::as_bool).unwrap_or(false);
    let result = opt_string(input, "result", "NONE");
    let total_gained = input.get("totalGained").map(value_to_i64).unwrap_or(0);
    let today_water_text = opt_string(input, "todayWaterText", "--");
    let today_cost_text = opt_string(input, "todayCostText", "--");

    let score_text = if score > 0 {
        format_grouped(score)
    } else {
        "--".to_string()
    };
    let finished_with_gain = !running && result != "NONE" && total_gained > 0;
    let task_status = if running {
        format!("运行中 +{total_gained}")
    } else if finished_with_gain {
        format!("{score_text} · 本次 +{total_gained}")
    } else {
        score_text.clone()
    };
    let task_compact = if running {
        format!("运行中 +{total_gained}")
    } else if finished_with_gain {
        format!("积分 {score_text} · +{total_gained}")
    } else {
        format!("积分 {score_text}")
    };
    let task_detail = if running {
        let lanes = input
            .get("lanes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let active_task = lanes.iter().find_map(|lane| {
            let obj = lane.as_object()?;
            let phase = opt_string(obj, "phase", "PREPARING");
            if phase == "COMPLETED" || phase == "FAILED" {
                None
            } else {
                Some(opt_string(obj, "currentTask", "准备运行"))
            }
        });
        active_task.unwrap_or_else(|| "正在执行积分任务".to_string())
    } else {
        match result.as_str() {
            "COMPLETED" => "本次任务已完成".to_string(),
            "PARTIAL" => "部分任务未完成，可在应用内查看".to_string(),
            "FAILED" => "任务失败，可在应用内查看".to_string(),
            "CANCELLED" => "任务已停止".to_string(),
            _ => "点击执行积分任务".to_string(),
        }
    };
    let usage_text = if today_water_text == "--" {
        "今日暂无用水".to_string()
    } else {
        format!("今日 {today_water_text} · {today_cost_text}")
    };
    Ok(json!({
        "scoreText": score_text,
        "taskStatus": task_status,
        "taskCompact": task_compact,
        "taskDetail": task_detail,
        "usageText": usage_text,
    })
    .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_action_label_follows_session_and_phase() {
        assert_eq!(
            "启动设备",
            device_action_label(false, "", "", Some("dev-1"))
        );
        assert_eq!(
            "启动中",
            device_action_label(true, "dev-1", "启动中", Some("dev-1"))
        );
        assert_eq!(
            "启动设备",
            device_action_label(true, "dev-1", "启动中", Some("dev-2"))
        );
        assert_eq!(
            "启动设备",
            device_action_label(true, "dev-1", "启动中", None)
        );
        assert_eq!(
            "停止设备",
            device_action_label(true, "dev-1", "停止设备", Some("dev-1"))
        );
    }

    #[test]
    fn short_label_drops_device_suffix_only() {
        assert_eq!("启动", short_label("启动设备"));
        assert_eq!("停止", short_label("停止设备"));
        assert_eq!("启动中", short_label("启动中"));
        assert_eq!("结算中", short_label("结算中"));
    }

    fn texts(input: Value) -> Value {
        serde_json::from_str(&build_texts(&input.to_string()).unwrap()).unwrap()
    }

    #[test]
    fn formats_running_and_idle_task_status() {
        let out = texts(json!({
            "score": 12345, "running": true, "result": "NONE", "totalGained": 15,
            "lanes": [{"phase": "COMPLETED", "currentTask": "本通道已完成"},
                      {"phase": "RUNNING_MISSION", "currentTask": "[APP] 每日浏览（2/3）"}],
            "todayWaterText": "500 ml", "todayCostText": "¥0.16"
        }));
        assert_eq!("12,345", out["scoreText"]);
        assert_eq!("运行中 +15", out["taskStatus"]);
        assert_eq!("运行中 +15", out["taskCompact"]);
        assert_eq!("[APP] 每日浏览（2/3）", out["taskDetail"]);
        assert_eq!("今日 500 ml · ¥0.16", out["usageText"]);
    }

    #[test]
    fn formats_finished_states_and_score_fallback() {
        let out = texts(json!({
            "score": 0, "running": false, "result": "COMPLETED", "totalGained": 35,
            "lanes": [], "todayWaterText": "--", "todayCostText": "--"
        }));
        assert_eq!("--", out["scoreText"]);
        assert_eq!("-- · 本次 +35", out["taskStatus"]);
        assert_eq!("积分 -- · +35", out["taskCompact"]);
        assert_eq!("本次任务已完成", out["taskDetail"]);
        assert_eq!("今日暂无用水", out["usageText"]);
        let out = texts(json!({
            "score": 23980, "running": false, "result": "PARTIAL", "totalGained": 20,
            "lanes": [], "todayWaterText": "1.0 L", "todayCostText": "¥0.32"
        }));
        assert_eq!("23,980", out["scoreText"]);
        assert_eq!("23,980 · 本次 +20", out["taskStatus"]);
        assert_eq!("部分任务未完成，可在应用内查看", out["taskDetail"]);
        let out = texts(json!({
            "score": 100, "running": false, "result": "FAILED", "totalGained": 0,
            "lanes": [], "todayWaterText": "500 ml", "todayCostText": "¥0.16"
        }));
        assert_eq!("任务失败，可在应用内查看", out["taskDetail"]);
        assert_eq!("100", out["scoreText"]);
        assert_eq!("100", out["taskStatus"]);
        assert_eq!("积分 100", out["taskCompact"]);
        let out = texts(json!({"score": 100, "running": false, "result": "CANCELLED", "totalGained": 0, "lanes": []}));
        assert_eq!("任务已停止", out["taskDetail"]);
        let out = texts(json!({"score": 100, "running": false, "result": "NONE", "totalGained": 0, "lanes": []}));
        assert_eq!("点击执行积分任务", out["taskDetail"]);
    }

    #[test]
    fn running_without_active_lane_uses_default_detail() {
        let out = texts(json!({"score": 0, "running": true, "result": "NONE", "totalGained": 0,
            "lanes": [{"phase": "COMPLETED", "currentTask": "本通道已完成"}]}));
        assert_eq!("正在执行积分任务", out["taskDetail"]);
        assert_eq!("运行中 +0", out["taskCompact"]);
    }

    #[test]
    fn grouped_number_formatting() {
        assert_eq!("0", format_grouped(0));
        assert_eq!("999", format_grouped(999));
        assert_eq!("1,000", format_grouped(1000));
        assert_eq!("12,345", format_grouped(12345));
        assert_eq!("123,456,789", format_grouped(123456789));
    }
}
