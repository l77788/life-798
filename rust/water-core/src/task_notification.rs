//! Task notification title/text formatting.
//!
//! Migrated from `TaskNotificationTextFormatter.kt`.

use serde_json::{json, Map, Value};

fn opt_int(obj: &Map<String, Value>, key: &str) -> i64 {
    match obj.get(key) {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn lane_text(lane: &Map<String, Value>, include_lane: bool) -> String {
    let prefix = if include_lane {
        format!("通道{}：", opt_int(lane, "laneId"))
    } else {
        String::new()
    };
    let label = opt_string(lane, "accountLabel", "");
    let account = if label.trim().is_empty() {
        String::new()
    } else {
        format!("{label} · ")
    };
    let current_task = opt_string(lane, "currentTask", "准备运行");
    format!("{prefix}{account}{current_task}")
}

/// Mirrors `TaskNotificationTextFormatter.format`. Input JSON holds
/// `running`, `totalGained`, `lastLog`, `result`, and `lanes`
/// (`laneId`, `accountLabel`, `currentTask`, `phase`).
pub fn format(input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let state = value
        .as_object()
        .ok_or_else(|| "notification state must be an object".to_string())?;
    let running = state.get("running").and_then(Value::as_bool).unwrap_or(false);
    let total_gained = opt_int(state, "totalGained");
    let result = opt_string(state, "result", "NONE");

    let (title, text) = if !running {
        match result.as_str() {
            "COMPLETED" => (
                "积分任务已完成".to_string(),
                format!("本次共获得 {total_gained} 分"),
            ),
            "PARTIAL" => (
                "积分任务已结束 · 部分未完成".to_string(),
                format!("本次已获得 {total_gained} 分，可在运行记录中查看详情"),
            ),
            "CANCELLED" => (
                "积分任务已停止".to_string(),
                format!("停止前共获得 {total_gained} 分"),
            ),
            "FAILED" => {
                let last_log = opt_string(state, "lastLog", "");
                let text = if !last_log.trim().is_empty() {
                    last_log
                } else {
                    format!("本次已获得 {total_gained} 分")
                };
                ("积分任务运行失败".to_string(), text)
            }
            _ => ("积分任务".to_string(), "等待开始".to_string()),
        }
    } else {
        let lanes: Vec<&Map<String, Value>> = state
            .get("lanes")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_object).collect())
            .unwrap_or_default();
        let active: Vec<&Map<String, Value>> = lanes
            .into_iter()
            .filter(|lane| {
                let phase = opt_string(lane, "phase", "PREPARING");
                phase != "COMPLETED" && phase != "FAILED"
            })
            .collect();
        let detail = if active.is_empty() {
            "正在收尾".to_string()
        } else if active.len() == 1 {
            lane_text(active[0], false)
        } else {
            let shown: Vec<String> = active
                .iter()
                .take(2)
                .map(|lane| lane_text(lane, true))
                .collect();
            let joined = shown.join("；");
            if active.len() > 2 {
                format!("{joined}；另有 {} 个通道", active.len() - 2)
            } else {
                joined
            }
        };
        (
            format!("积分任务运行中 · 已获得 {total_gained} 分"),
            detail,
        )
    };
    Ok(json!({ "title": title, "text": text }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn formatted(input: Value) -> (String, String) {
        let raw = format(&input.to_string()).unwrap();
        let obj: Value = serde_json::from_str(&raw).unwrap();
        (
            obj["title"].as_str().unwrap().to_string(),
            obj["text"].as_str().unwrap().to_string(),
        )
    }

    #[test]
    fn formats_single_lane_with_current_account_and_task() {
        let input = json!({
            "running": true,
            "totalGained": 15,
            "result": "NONE",
            "lanes": [
                {"laneId": 1, "accountLabel": "测试账号", "currentTask": "[APP] 每日浏览（2/3）", "phase": "RUNNING_MISSION"}
            ]
        });
        let (title, text) = formatted(input);
        assert_eq!("积分任务运行中 · 已获得 15 分", title);
        assert_eq!("测试账号 · [APP] 每日浏览（2/3）", text);
    }

    #[test]
    fn formats_two_concurrent_lanes_without_losing_either_current_task() {
        let input = json!({
            "running": true,
            "totalGained": 10,
            "result": "NONE",
            "lanes": [
                {"laneId": 1, "accountLabel": "账号甲", "currentTask": "每日签到", "phase": "SIGNING_IN"},
                {"laneId": 2, "accountLabel": "账号乙", "currentTask": "[支付宝] 浏览商品", "phase": "RUNNING_MISSION"}
            ]
        });
        let (_, text) = formatted(input);
        assert_eq!("通道1：账号甲 · 每日签到；通道2：账号乙 · [支付宝] 浏览商品", text);
    }

    #[test]
    fn formats_terminal_states() {
        assert_eq!(
            ("积分任务已完成".to_string(), "本次共获得 35 分".to_string()),
            formatted(json!({"running": false, "totalGained": 35, "result": "COMPLETED", "lanes": []}))
        );
        assert_eq!(
            (
                "积分任务已结束 · 部分未完成".to_string(),
                "本次已获得 20 分，可在运行记录中查看详情".to_string()
            ),
            formatted(json!({"running": false, "totalGained": 20, "result": "PARTIAL", "lanes": []}))
        );
        assert_eq!(
            ("积分任务已停止".to_string(), "停止前共获得 8 分".to_string()),
            formatted(json!({"running": false, "totalGained": 8, "result": "CANCELLED", "lanes": []}))
        );
        assert_eq!(
            ("积分任务".to_string(), "等待开始".to_string()),
            formatted(json!({"running": false, "totalGained": 0, "result": "NONE", "lanes": []}))
        );
    }

    #[test]
    fn formats_failure_with_actionable_reason_or_fallback() {
        let input = json!({
            "running": false, "totalGained": 5, "result": "FAILED",
            "lastLog": "上一次任务请求仍在收尾，请约半分钟后重试。", "lanes": []
        });
        assert_eq!(
            (
                "积分任务运行失败".to_string(),
                "上一次任务请求仍在收尾，请约半分钟后重试。".to_string()
            ),
            formatted(input)
        );
        let input = json!({"running": false, "totalGained": 5, "result": "FAILED", "lastLog": " ", "lanes": []});
        assert_eq!(
            ("积分任务运行失败".to_string(), "本次已获得 5 分".to_string()),
            formatted(input)
        );
    }

    #[test]
    fn wrap_up_text_only_exists_while_still_running() {
        let running = json!({
            "running": true, "totalGained": 0, "result": "NONE",
            "lanes": [{"laneId": 1, "accountLabel": "", "currentTask": "准备运行", "phase": "COMPLETED"}]
        });
        let (title, text) = formatted(running);
        assert_eq!("积分任务运行中 · 已获得 0 分", title);
        assert_eq!("正在收尾", text);
        let finished = json!({"running": false, "totalGained": 0, "result": "COMPLETED", "lanes": []});
        assert_eq!("积分任务已完成", formatted(finished).0);
    }

    #[test]
    fn more_than_two_active_lanes_are_summarized() {
        let input = json!({
            "running": true, "totalGained": 3, "result": "NONE",
            "lanes": [
                {"laneId": 1, "accountLabel": "A", "currentTask": "签到", "phase": "SIGNING_IN"},
                {"laneId": 2, "accountLabel": "B", "currentTask": "浏览", "phase": "RUNNING_MISSION"},
                {"laneId": 3, "accountLabel": "C", "currentTask": "任务", "phase": "LOADING"}
            ]
        });
        let (_, text) = formatted(input);
        assert_eq!(
            "通道1：A · 签到；通道2：B · 浏览；另有 1 个通道",
            text
        );
    }
}

