//! Multi-pass task re-check planning.
//!
//! Migrated from `TaskAccountPassPlanner.kt`. Kotlin keeps the data classes and
//! converts keys/counts/missions to JSON at the JNI boundary.

use crate::mission;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct MissionKey {
    platform: String,
    ref_id: String,
}

fn parse_key(value: &Value) -> Option<MissionKey> {
    let obj = value.as_object()?;
    Some(MissionKey {
        platform: obj.get("platform")?.as_str()?.to_string(),
        ref_id: obj.get("refId")?.as_str()?.to_string(),
    })
}

fn parse_keys(json_text: &str) -> Result<Vec<MissionKey>, String> {
    if json_text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let values: Vec<Value> = serde_json::from_str(json_text).map_err(|e| e.to_string())?;
    Ok(values.iter().filter_map(parse_key).collect())
}

fn key_json(key: &MissionKey) -> Value {
    json!({ "platform": key.platform, "refId": key.ref_id })
}

fn parse_counts_map(json_text: &str) -> Result<Map<String, Value>, String> {
    if json_text.trim().is_empty() {
        return Ok(Map::new());
    }
    serde_json::from_str(json_text).map_err(|e| e.to_string())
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

fn count_for(counts: &Map<String, Value>, ref_id: &str) -> i64 {
    counts.get(ref_id).map(value_to_i64).unwrap_or(0)
}

fn count_by_key_values(
    missions: &[Value],
    main_counts: &Map<String, Value>,
    app_counts: &Map<String, Value>,
) -> Result<Vec<(MissionKey, i64)>, String> {
    let mut out = Vec::new();
    for mission in missions {
        let obj = mission
            .as_object()
            .ok_or_else(|| "mission must be an object".to_string())?;
        let platform = obj
            .get("platform")
            .and_then(Value::as_str)
            .unwrap_or("APP")
            .to_string();
        let ref_id = obj
            .get("refId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let counts = if platform == "MAIN" {
            main_counts
        } else {
            app_counts
        };
        let count = count_for(counts, &ref_id);
        out.push((MissionKey { platform, ref_id }, count));
    }
    Ok(out)
}

fn build_runnable_work_values(
    missions: &[Value],
    main_counts: &Map<String, Value>,
    app_counts: &Map<String, Value>,
    blocked: &HashSet<MissionKey>,
    max_items: i64,
) -> Result<Vec<Value>, String> {
    let mut work: Vec<Value> = Vec::new();
    for mission in missions {
        if work.len() as i64 >= max_items {
            break;
        }
        let obj = mission
            .as_object()
            .ok_or_else(|| "mission must be an object".to_string())?;
        let platform = obj
            .get("platform")
            .and_then(Value::as_str)
            .unwrap_or("APP")
            .to_string();
        let ref_id = obj
            .get("refId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let key = MissionKey {
            platform: platform.clone(),
            ref_id: ref_id.clone(),
        };
        if blocked.contains(&key) {
            continue;
        }
        let counts = if platform == "MAIN" {
            main_counts
        } else {
            app_counts
        };
        let done_count = count_for(counts, &ref_id);
        let single = serde_json::to_string(&vec![mission.clone()]).map_err(|e| e.to_string())?;
        let mut done_map = Map::new();
        done_map.insert(ref_id, json!(done_count));
        let done_json = serde_json::to_string(&done_map).map_err(|e| e.to_string())?;
        let remaining_budget = max_items - work.len() as i64;
        let produced = mission::build_work(&single, &done_json, remaining_budget)?;
        let mut items: Vec<Value> = serde_json::from_str(&produced).map_err(|e| e.to_string())?;
        work.append(&mut items);
    }
    Ok(work)
}

/// Mirrors `TaskAccountPassPlanner.countByKey`.
pub fn count_by_key(
    missions_json: &str,
    main_counts_json: &str,
    app_counts_json: &str,
) -> Result<String, String> {
    let missions: Vec<Value> = serde_json::from_str(missions_json).map_err(|e| e.to_string())?;
    let main_counts = parse_counts_map(main_counts_json)?;
    let app_counts = parse_counts_map(app_counts_json)?;
    let pairs = count_by_key_values(&missions, &main_counts, &app_counts)?;
    let out: Vec<Value> = pairs
        .into_iter()
        .map(|(key, count)| {
            json!({
                "platform": key.platform,
                "refId": key.ref_id,
                "count": count,
            })
        })
        .collect();
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

/// Mirrors `TaskAccountPassPlanner.buildRunnableWork`.
pub fn build_runnable_work(
    missions_json: &str,
    main_counts_json: &str,
    app_counts_json: &str,
    blocked_keys_json: &str,
    max_items: i64,
) -> Result<String, String> {
    let missions: Vec<Value> = serde_json::from_str(missions_json).map_err(|e| e.to_string())?;
    let main_counts = parse_counts_map(main_counts_json)?;
    let app_counts = parse_counts_map(app_counts_json)?;
    let blocked: HashSet<MissionKey> = parse_keys(blocked_keys_json)?.into_iter().collect();
    let work = build_runnable_work_values(
        &missions,
        &main_counts,
        &app_counts,
        &blocked,
        max_items,
    )?;
    serde_json::to_string(&work).map_err(|e| e.to_string())
}

fn parse_before_counts(input: &Map<String, Value>) -> HashMap<MissionKey, i64> {
    let mut out = HashMap::new();
    if let Some(Value::Array(items)) = input.get("beforeCounts") {
        for item in items {
            if let Some(key) = parse_key(item) {
                let count = item.get("count").map(value_to_i64).unwrap_or(0);
                out.insert(key, count);
            }
        }
    }
    out
}

fn keys_from_input(input: &Map<String, Value>, field: &str) -> Vec<MissionKey> {
    match input.get(field) {
        Some(Value::Array(items)) => items.iter().filter_map(parse_key).collect(),
        _ => Vec::new(),
    }
}

/// Mirrors `TaskAccountPassPlanner.decideNextPass`. `input_json` contains:
/// `completedPass`, `beforeCounts`, `afterMissions`, `afterMainCounts`,
/// `afterAppCounts`, `attemptedKeys`, `permanentlyFailedKeys`,
/// `existingBlockedKeys`, `maxPasses`, `maxItemsPerPass`.
pub fn decide_next_pass(input_json: &str) -> Result<String, String> {
    let input: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let input = input
        .as_object()
        .ok_or_else(|| "decision input must be an object".to_string())?;
    let completed_pass = input.get("completedPass").map(value_to_i64).unwrap_or(0);
    let max_passes = input.get("maxPasses").map(value_to_i64).unwrap_or(4);
    let max_items_per_pass = input.get("maxItemsPerPass").map(value_to_i64).unwrap_or(30);
    let after_missions: Vec<Value> = match input.get("afterMissions") {
        Some(Value::Array(items)) => items.clone(),
        _ => Vec::new(),
    };
    let after_main = match input.get("afterMainCounts") {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };
    let after_app = match input.get("afterAppCounts") {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    };

    let after_counts: HashMap<MissionKey, i64> =
        count_by_key_values(&after_missions, &after_main, &after_app)?
            .into_iter()
            .collect();
    let before_counts = parse_before_counts(input);
    let attempted = keys_from_input(input, "attemptedKeys");
    let permanent = keys_from_input(input, "permanentlyFailedKeys");
    let existing = keys_from_input(input, "existingBlockedKeys");

    let stalled: Vec<MissionKey> = attempted
        .into_iter()
        .filter(|key| {
            after_counts.get(key).copied().unwrap_or(0)
                <= before_counts.get(key).copied().unwrap_or(0)
        })
        .collect();

    let mut updated_blocked: Vec<MissionKey> = Vec::new();
    let mut seen: HashSet<MissionKey> = HashSet::new();
    for key in existing.into_iter().chain(permanent).chain(stalled) {
        if seen.insert(key.clone()) {
            updated_blocked.push(key);
        }
    }
    let blocked_set: HashSet<MissionKey> = updated_blocked.iter().cloned().collect();

    let unfinished = build_runnable_work_values(
        &after_missions,
        &after_main,
        &after_app,
        &HashSet::new(),
        i64::from(i32::MAX),
    )?
    .len() as i64;

    let stop = |reason: &str| -> Value {
        json!({
            "shouldContinue": false,
            "nextWork": [],
            "blockedKeys": updated_blocked.iter().map(key_json).collect::<Vec<_>>(),
            "unfinishedCount": unfinished,
            "stopReason": reason,
        })
    };

    let decision = if unfinished == 0 {
        stop("ALL_COMPLETED")
    } else {
        let next_work = build_runnable_work_values(
            &after_missions,
            &after_main,
            &after_app,
            &blocked_set,
            max_items_per_pass,
        )?;
        if next_work.is_empty() {
            stop("STALLED_OR_BLOCKED")
        } else if completed_pass >= max_passes {
            stop("MAX_PASSES_REACHED")
        } else {
            json!({
                "shouldContinue": true,
                "nextWork": next_work,
                "blockedKeys": updated_blocked.iter().map(key_json).collect::<Vec<_>>(),
                "unfinishedCount": unfinished,
                "stopReason": Value::Null,
            })
        }
    };
    serde_json::to_string(&decision).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MISSION: &str =
        r#"{"refId":"ad","name":"浏览","score":10,"limit":5,"platform":"MAIN"}"#;

    fn decision(input: Value) -> Value {
        serde_json::from_str(&decide_next_pass(&input.to_string()).unwrap()).unwrap()
    }

    fn base_input() -> Value {
        json!({
            "completedPass": 1,
            "beforeCounts": [{"platform":"MAIN","refId":"ad","count":0}],
            "afterMissions": [serde_json::from_str::<Value>(MISSION).unwrap()],
            "afterMainCounts": {"ad": 0},
            "afterAppCounts": {},
            "attemptedKeys": [{"platform":"MAIN","refId":"ad"}],
            "permanentlyFailedKeys": [],
            "existingBlockedKeys": [],
            "maxPasses": 4,
            "maxItemsPerPass": 30,
        })
    }

    #[test]
    fn all_completed_takes_priority_over_pass_limit() {
        let mut input = base_input();
        input["completedPass"] = json!(4);
        input["afterMainCounts"] = json!({"ad": 5});
        let out = decision(input);
        assert_eq!(false, out["shouldContinue"]);
        assert_eq!("ALL_COMPLETED", out["stopReason"]);
        assert_eq!(0, out["unfinishedCount"]);
        assert_eq!(0, out["nextWork"].as_array().unwrap().len());
    }

    #[test]
    fn partial_progress_schedules_only_remaining_rounds() {
        let mut input = base_input();
        input["afterMainCounts"] = json!({"ad": 2});
        let out = decision(input);
        assert_eq!(true, out["shouldContinue"]);
        assert!(out["stopReason"].is_null());
        assert_eq!(3, out["unfinishedCount"]);
        assert_eq!(3, out["nextWork"].as_array().unwrap().len());
        assert_eq!(0, out["blockedKeys"].as_array().unwrap().len());
    }

    #[test]
    fn pass_size_does_not_truncate_unfinished_count() {
        let mut input = base_input();
        input["afterMissions"][0]["limit"] = json!(65);
        input["afterMainCounts"] = json!({"ad": 30});
        let out = decision(input);
        assert_eq!(true, out["shouldContinue"]);
        assert_eq!(35, out["unfinishedCount"]);
        assert_eq!(30, out["nextWork"].as_array().unwrap().len());
    }

    #[test]
    fn no_credit_stops_resubmission_and_blocks_key() {
        let out = decision(base_input());
        assert_eq!(false, out["shouldContinue"]);
        assert_eq!("STALLED_OR_BLOCKED", out["stopReason"]);
        assert_eq!(1, out["blockedKeys"].as_array().unwrap().len());
        assert_eq!("ad", out["blockedKeys"][0]["refId"]);
        assert_eq!(5, out["unfinishedCount"]);
        assert_eq!(0, out["nextWork"].as_array().unwrap().len());
    }

    #[test]
    fn permanent_failure_overrides_progress_and_preserves_earlier_blocks() {
        let mut input = base_input();
        input["completedPass"] = json!(2);
        input["afterMissions"] = json!([
            serde_json::from_str::<Value>(MISSION).unwrap(),
            {"refId":"old","name":"浏览","score":10,"limit":5,"platform":"APP"},
            {"refId":"next","name":"浏览","score":10,"limit":1,"platform":"MAIN"}
        ]);
        input["afterMainCounts"] = json!({"ad": 1});
        input["permanentlyFailedKeys"] = json!([{"platform":"MAIN","refId":"ad"}]);
        input["existingBlockedKeys"] = json!([{"platform":"APP","refId":"old"}]);
        let out = decision(input);
        assert_eq!(true, out["shouldContinue"]);
        let blocked = out["blockedKeys"].as_array().unwrap();
        assert_eq!(2, blocked.len());
        assert_eq!(10, out["unfinishedCount"]);
        let next = out["nextWork"].as_array().unwrap();
        assert_eq!(1, next.len());
        assert_eq!("next", next[0]["refId"]);
    }

    #[test]
    fn fourth_pass_stops_despite_progress() {
        let mut input = base_input();
        input["completedPass"] = json!(4);
        input["afterMainCounts"] = json!({"ad": 2});
        let out = decision(input);
        assert_eq!(false, out["shouldContinue"]);
        assert_eq!("MAX_PASSES_REACHED", out["stopReason"]);
        assert_eq!(3, out["unfinishedCount"]);
        assert_eq!(0, out["nextWork"].as_array().unwrap().len());
    }

    #[test]
    fn platform_counts_and_blocks_are_independent_for_same_ref_id() {
        let missions = r#"[
            {"refId":"ad","name":"浏览","score":10,"limit":5,"platform":"MAIN"},
            {"refId":"ad","name":"浏览","score":10,"limit":5,"platform":"APP"}
        ]"#;
        let counts: Value = serde_json::from_str(
            &count_by_key(missions, r#"{"ad":4}"#, r#"{"ad":2}"#).unwrap(),
        )
        .unwrap();
        assert_eq!(2, counts.as_array().unwrap().len());
        assert_eq!(4, counts[0]["count"]);
        assert_eq!(2, counts[1]["count"]);
        let work: Value = serde_json::from_str(
            &build_runnable_work(missions, r#"{"ad":4}"#, r#"{"ad":2}"#, "[]", 30).unwrap(),
        )
        .unwrap();
        let arr = work.as_array().unwrap();
        assert_eq!(4, arr.len());
        assert_eq!("MAIN", arr[0]["platform"]);
        assert!(arr[1..].iter().all(|v| v["platform"] == "APP"));
        let blocked_work: Value = serde_json::from_str(
            &build_runnable_work(
                missions,
                r#"{"ad":4}"#,
                r#"{"ad":2}"#,
                r#"[{"platform":"MAIN","refId":"ad"}]"#,
                30,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(&arr[1..], blocked_work.as_array().unwrap().as_slice());
    }
}
