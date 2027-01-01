//! Task mission merging and work-item planning.
//!
//! Migrated from `TaskMissionPlanner.kt`. Kotlin keeps the `PlannedMission` /
//! `MissionWorkItem` data classes and converts them to/from JSON at the JNI
//! boundary; all filtering and planning rules live here.

use serde_json::{json, Map, Value};
use std::collections::HashSet;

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
        Value::Bool(b) => i64::from(*b),
        _ => 0,
    }
}

fn opt_int(obj: &Map<String, Value>, key: &str) -> i64 {
    obj.get(key).map(value_to_i64).unwrap_or(0)
}

fn parse_optional_array(json_text: &str) -> Result<Option<Vec<Value>>, String> {
    if json_text.trim().is_empty() {
        return Ok(None);
    }
    let value: Value = serde_json::from_str(json_text).map_err(|e| e.to_string())?;
    match value {
        Value::Null => Ok(None),
        Value::Array(items) => Ok(Some(items)),
        _ => Ok(None),
    }
}

/// Mirrors `TaskMissionPlanner.merge`: main-platform missions first, then App
/// missions, de-duplicated by `refId`.
pub fn merge_missions(main_json: &str, app_json: &str) -> Result<String, String> {
    let main = parse_optional_array(main_json)?;
    let app = parse_optional_array(app_json)?;
    let mut out: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for (items, platform) in [(main, "MAIN"), (app, "APP")] {
        let Some(items) = items else { continue };
        for item in items {
            let Some(obj) = item.as_object() else { continue };
            let ref_id = opt_string(obj, "refId", "");
            if ref_id.trim().is_empty() || !seen.insert(ref_id.clone()) {
                continue;
            }
            let name = if obj.contains_key("name") {
                opt_string(obj, "name", "")
            } else if obj.contains_key("title") {
                opt_string(obj, "title", "")
            } else {
                "任务".to_string()
            };
            out.push(json!({
                "refId": ref_id,
                "name": name,
                "score": opt_int(obj, "score"),
                "limit": opt_int(obj, "limit"),
                "platform": platform,
            }));
        }
    }
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

/// Mirrors `TaskMissionPlanner.shouldSkip`.
fn should_skip(ref_id: &str, name: &str) -> bool {
    ref_id == "1705776998"
        || ["免费权益", "借贷", "贷款"]
            .iter()
            .any(|keyword| name.contains(keyword))
}

/// Mirrors `TaskMissionPlanner.buildWork`: filter, expand remaining rounds,
/// stop once `max_items` items have been produced.
pub fn build_work(
    missions_json: &str,
    done_count_json: &str,
    max_items: i64,
) -> Result<String, String> {
    let missions: Vec<Value> = serde_json::from_str(missions_json).map_err(|e| e.to_string())?;
    let done: Map<String, Value> = if done_count_json.trim().is_empty() {
        Map::new()
    } else {
        serde_json::from_str(done_count_json).map_err(|e| e.to_string())?
    };

    let mut out: Vec<Value> = Vec::new();
    for mission in missions {
        let Some(obj) = mission.as_object() else { continue };
        let ref_id = opt_string(obj, "refId", "");
        let name = opt_string(obj, "name", "任务");
        let score = opt_int(obj, "score");
        let limit = opt_int(obj, "limit");
        let platform = opt_string(obj, "platform", "APP");
        if should_skip(&ref_id, &name) {
            continue;
        }
        if ref_id.trim().is_empty() || score <= 0 || limit <= 0 {
            continue;
        }
        let completed = done.get(&ref_id).map(value_to_i64).unwrap_or(0);
        let remaining = (limit - completed).max(0);
        if remaining <= 0 {
            continue;
        }
        for round in 1..=remaining {
            out.push(json!({
                "refId": ref_id,
                "name": name,
                "score": score,
                "round": round,
                "total": remaining,
                "platform": platform,
            }));
            if out.len() as i64 >= max_items {
                return serde_json::to_string(&out).map_err(|e| e.to_string());
            }
        }
    }
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_keeps_platform_and_deduplicates_by_ref_id() {
        let main = r#"[{"refId":"A","name":"支付宝任务","score":10,"limit":1},{"refId":"C","title":"重复","score":5,"limit":2}]"#;
        let app = r#"[{"refId":"B","name":"App任务","score":20,"limit":1},{"refId":"C","name":"App重复","score":99,"limit":9},{"refId":" ","name":"空","score":1,"limit":1}]"#;
        let merged: Value = serde_json::from_str(&merge_missions(main, app).unwrap()).unwrap();
        let arr = merged.as_array().unwrap();
        assert_eq!(3, arr.len());
        assert_eq!("MAIN", arr[0]["platform"]);
        assert_eq!("支付宝任务", arr[0]["name"]);
        // Main-platform tasks are emitted first, so main's C precedes app's B;
        // app's duplicate C is dropped.
        assert_eq!("MAIN", arr[1]["platform"]);
        assert_eq!("C", arr[1]["refId"]);
        assert_eq!("重复", arr[1]["name"]);
        assert_eq!("APP", arr[2]["platform"]);
        assert_eq!("B", arr[2]["refId"]);
    }

    #[test]
    fn merge_accepts_missing_sides_and_titles() {
        let app = r#"[{"refId":"B","title":"标题任务","score":20,"limit":2}]"#;
        let merged: Value = serde_json::from_str(&merge_missions("", app).unwrap()).unwrap();
        let arr = merged.as_array().unwrap();
        assert_eq!(1, arr.len());
        assert_eq!("标题任务", arr[0]["name"]);
        assert_eq!("APP", arr[0]["platform"]);
        assert_eq!("[]", merge_missions("", "").unwrap());
    }

    #[test]
    fn build_work_filters_ssv_loan_zero_and_completed_tasks() {
        let missions = r#"[
            {"refId":"A","name":"观看广告","score":10,"limit":2,"platform":"MAIN"},
            {"refId":"B","name":"免费权益领取","score":20,"limit":1,"platform":"MAIN"},
            {"refId":"C","name":"无积分","score":0,"limit":1,"platform":"APP"},
            {"refId":"D","name":"已完成","score":30,"limit":1,"platform":"APP"},
            {"refId":"1705776998","name":"观看视频，领取积分","score":30,"limit":5,"platform":"APP"},
            {"refId":"popsreen","name":"插屏广告","score":10,"limit":3,"platform":"APP"},
            {"refId":"loan","name":"借贷任务","score":10,"limit":3,"platform":"APP"},
            {"refId":"loan2","name":"贷款任务","score":10,"limit":3,"platform":"APP"}
        ]"#;
        let work: Value = serde_json::from_str(&build_work(missions, r#"{"A":1,"D":1}"#, 30).unwrap()).unwrap();
        let arr = work.as_array().unwrap();
        assert_eq!(4, arr.len());
        assert_eq!("A", arr[0]["refId"]);
        assert_eq!(1, arr[0]["round"]);
        assert_eq!(1, arr[0]["total"]);
        assert_eq!("MAIN", arr[0]["platform"]);
        assert!(arr[1..].iter().all(|v| v["refId"] == "popsreen"));
        assert_eq!(3, arr[1]["total"]);
        assert_eq!(3, arr[3]["round"]);
        assert!(arr.iter().all(|v| v["refId"] != "1705776998"));
    }

    #[test]
    fn build_work_caps_at_thirty_items_by_default_limit() {
        let missions = r#"[{"refId":"A","name":"广告","score":1,"limit":50,"platform":"MAIN"}]"#;
        let work: Value = serde_json::from_str(&build_work(missions, "", 30).unwrap()).unwrap();
        let arr = work.as_array().unwrap();
        assert_eq!(30, arr.len());
        assert!(arr.iter().all(|v| v["refId"] == "A"));
        assert_eq!(50, arr[0]["total"]);
    }

    #[test]
    fn build_work_with_zero_max_items_mirrors_kotlin_add_then_check() {
        let missions = r#"[{"refId":"A","name":"广告","score":1,"limit":50,"platform":"APP"}]"#;
        let work: Value = serde_json::from_str(&build_work(missions, "", 0).unwrap()).unwrap();
        assert_eq!(1, work.as_array().unwrap().len());
    }
}
