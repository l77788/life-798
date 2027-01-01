//! Manual token import inspection and resolution.
//!
//! Migrated from `TokenImportResolver.kt`.

use serde_json::{json, Map, Value};
use std::collections::HashSet;

const PHONE_KEYS: [&str; 5] = ["phone", "phoneNumber", "mobile", "un", "pn"];

#[derive(Clone, Debug)]
struct InspectedToken {
    token: String,
    valid: bool,
    platform: String,
    uid: String,
    eid: String,
    phone: String,
    name: String,
    error: String,
}

#[derive(Clone, Debug)]
struct Candidate {
    inspection: InspectedToken,
    requested_platforms: Vec<String>,
}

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

fn parse_object(json_text: &str) -> Option<Map<String, Value>> {
    if json_text.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(obj)) => Some(obj),
        _ => None,
    }
}

fn is_success(obj: Option<&Map<String, Value>>) -> bool {
    obj.map(|o| opt_int(o, "code", -999) == 0).unwrap_or(false)
}

fn first_string(data: &Map<String, Value>, keys: &[&str]) -> String {
    for key in keys {
        let value = opt_string(data, key, "");
        let trimmed = value.trim();
        if !trimmed.is_empty() && trimmed != "null" {
            return trimmed.to_string();
        }
    }
    String::new()
}

fn mission_platform(mission_main: Option<&Map<String, Value>>) -> &'static str {
    let Some(json) = mission_main else {
        return "UNKNOWN";
    };
    if !is_success(Some(json)) {
        return "UNKNOWN";
    }
    let Some(missions) = json
        .get("data")
        .and_then(Value::as_object)
        .and_then(|data| data.get("missions"))
        .and_then(Value::as_array)
    else {
        return "UNKNOWN";
    };
    let mut platforms: HashSet<i32> = [1, 5].into_iter().collect();
    for mission in missions {
        let Some(mission_obj) = mission.as_object() else {
            return "UNKNOWN";
        };
        let Some(types) = mission_obj.get("stype").and_then(Value::as_array) else {
            return "UNKNOWN";
        };
        let mut applicable: HashSet<i32> = HashSet::new();
        for value in types {
            let Some(number) = value.as_i64() else {
                return "UNKNOWN";
            };
            if number < i64::from(i32::MIN) || number > i64::from(i32::MAX) {
                return "UNKNOWN";
            }
            applicable.insert(number as i32);
        }
        if applicable.is_empty() || applicable.iter().any(|value| *value != 1 && *value != 5) {
            return "UNKNOWN";
        }
        platforms = platforms.intersection(&applicable).copied().collect();
    }
    if platforms.len() != 1 {
        return "UNKNOWN";
    }
    match platforms.into_iter().next() {
        Some(1) => "APP",
        Some(5) => "MAIN",
        _ => "UNKNOWN",
    }
}

/// Mirrors `TokenImportResolver.inspect`.
pub fn inspect(token: &str, probe_json: &str, request_error: &str) -> Result<String, String> {
    let Some(probe) = parse_object(probe_json) else {
        let inspected = InspectedToken {
            token: token.to_string(),
            valid: false,
            platform: "UNKNOWN".to_string(),
            uid: String::new(),
            eid: String::new(),
            phone: String::new(),
            name: String::new(),
            error: request_error.to_string(),
        };
        return Ok(inspected_to_json(&inspected));
    };
    let view_main = probe.get("viewMain").and_then(Value::as_object);
    let view_app = probe.get("viewApp").and_then(Value::as_object);
    let mission_main = probe.get("missionMain").and_then(Value::as_object);
    let master_app = probe.get("masterApp").and_then(Value::as_object);
    let main_valid = is_success(view_main);
    let app_valid = is_success(view_app);
    let valid = main_valid || app_valid || is_success(mission_main) || is_success(master_app);
    if !valid {
        let mut message = String::new();
        for response in [view_main, view_app, mission_main, master_app].into_iter().flatten() {
            let msg = opt_string(response, "msg", "");
            if !msg.trim().is_empty() {
                message = msg;
                break;
            }
        }
        if message.is_empty() {
            message = request_error.to_string();
        }
        let inspected = InspectedToken {
            token: token.to_string(),
            valid: false,
            platform: "UNKNOWN".to_string(),
            uid: String::new(),
            eid: String::new(),
            phone: String::new(),
            name: String::new(),
            error: message,
        };
        return Ok(inspected_to_json(&inspected));
    }
    let platform = mission_platform(mission_main);
    let mut data: Option<&Map<String, Value>> = None;
    for response in [view_main, view_app] {
        if let Some(response) = response {
            if is_success(Some(response)) {
                if let Some(candidate_data) = response.get("data").and_then(Value::as_object) {
                    data = Some(candidate_data);
                    break;
                }
            }
        }
    }
    let empty = Map::new();
    let data = data.unwrap_or(&empty);
    let uid = first_string(data, &["id", "uid"]);
    let eid = first_string(data, &["eid"]);
    let phone_raw = first_string(data, &PHONE_KEYS);
    let phone: String = phone_raw.chars().filter(|c| c.is_ascii_digit()).collect();
    let name = first_string(data, &["name", "nickName", "nickname"]);
    let inspected = InspectedToken {
        token: token.to_string(),
        valid: true,
        platform: platform.to_string(),
        uid,
        eid,
        phone,
        name,
        error: request_error.to_string(),
    };
    Ok(inspected_to_json(&inspected))
}

fn inspected_to_json(inspected: &InspectedToken) -> String {
    json!({
        "token": inspected.token,
        "valid": inspected.valid,
        "platform": inspected.platform,
        "uid": inspected.uid,
        "eid": inspected.eid,
        "phone": inspected.phone,
        "name": inspected.name,
        "error": inspected.error,
    })
    .to_string()
}

fn parse_candidates(candidates_json: &str) -> Result<Vec<Candidate>, String> {
    let values: Vec<Value> = serde_json::from_str(candidates_json).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        let obj = value
            .as_object()
            .ok_or_else(|| "candidate must be an object".to_string())?;
        let requested: Vec<String> = obj
            .get("requestedPlatforms")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let inspection = InspectedToken {
            token: opt_string(obj, "token", ""),
            valid: obj.get("valid").and_then(Value::as_bool).unwrap_or(false),
            platform: opt_string(obj, "platform", "UNKNOWN"),
            uid: opt_string(obj, "uid", ""),
            eid: opt_string(obj, "eid", ""),
            phone: opt_string(obj, "phone", ""),
            name: opt_string(obj, "name", ""),
            error: opt_string(obj, "error", ""),
        };
        out.push(Candidate {
            inspection,
            requested_platforms: requested,
        });
    }
    Ok(out)
}

fn failure(error: &str) -> String {
    json!({
        "success": false,
        "mainToken": "",
        "appToken": "",
        "uid": "",
        "eid": "",
        "phone": "",
        "name": "",
        "notices": [],
        "error": error,
    })
    .to_string()
}

fn distinct_notices(notices: Vec<String>) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for notice in notices {
        if seen.insert(notice.clone()) {
            out.push(notice);
        }
    }
    out
}

/// Mirrors `TokenImportResolver.resolve`.
pub fn resolve(
    candidates_json: &str,
    expected_phone: &str,
    existing_main_token: &str,
    existing_app_token: &str,
) -> Result<String, String> {
    let candidates = parse_candidates(candidates_json)?;
    if candidates.is_empty() {
        return Ok(failure("请至少填写一条登录信息"));
    }
    if let Some(invalid) = candidates.iter().find(|candidate| !candidate.inspection.valid) {
        let error = if invalid.inspection.error.trim().is_empty() {
            "有登录信息已失效或无法验证".to_string()
        } else {
            invalid.inspection.error.clone()
        };
        return Ok(failure(&error));
    }
    let inspections: Vec<&InspectedToken> =
        candidates.iter().map(|candidate| &candidate.inspection).collect();
    let uids: HashSet<&str> = inspections
        .iter()
        .map(|inspection| inspection.uid.as_str())
        .filter(|uid| !uid.trim().is_empty())
        .collect();
    let eids: HashSet<&str> = inspections
        .iter()
        .map(|inspection| inspection.eid.as_str())
        .filter(|eid| !eid.trim().is_empty())
        .collect();
    if uids.len() > 1 || eids.len() > 1 {
        return Ok(failure("两条登录信息属于不同账户，未保存"));
    }
    let mut returned_phones: Vec<String> = Vec::new();
    for inspection in &inspections {
        if inspection.phone.chars().count() == 11
            && !returned_phones.contains(&inspection.phone)
        {
            returned_phones.push(inspection.phone.clone());
        }
    }
    if returned_phones.len() > 1
        || (expected_phone.chars().count() == 11
            && returned_phones.iter().any(|phone| phone != expected_phone))
    {
        return Ok(failure("登录信息与填写的手机号不一致，未保存"));
    }

    let mut notices: Vec<String> = Vec::new();
    for candidate in &candidates {
        if candidate.requested_platforms.len() > 1 {
            notices.push("重复登录信息已合并".to_string());
        }
    }
    for candidate in &candidates {
        let detected = candidate.inspection.platform.as_str();
        if detected != "UNKNOWN" && !candidate.requested_platforms.iter().any(|p| p == detected) {
            notices.push("设备与积分登录信息的位置已自动调整".to_string());
        }
    }

    let choose = |platform: &str, notices: &mut Vec<String>| -> String {
        let matches: Vec<&Candidate> = candidates
            .iter()
            .filter(|candidate| candidate.inspection.platform == platform)
            .collect();
        if matches.len() > 1 {
            notices.push(if platform == "APP" {
                "检测到多条设备控制登录，已合并".to_string()
            } else {
                "检测到多条积分服务登录，已合并".to_string()
            });
        }
        matches
            .iter()
            .rev()
            .find(|candidate| {
                candidate
                    .requested_platforms
                    .iter()
                    .any(|requested| requested == platform)
            })
            .or_else(|| matches.last())
            .map(|candidate| candidate.inspection.token.clone())
            .unwrap_or_default()
    };

    let mut main_token = choose("MAIN", &mut notices);
    let mut app_token = choose("APP", &mut notices);
    for candidate in &candidates {
        if candidate.inspection.platform != "UNKNOWN" {
            continue;
        }
        notices.push("部分登录信息的用途暂时无法确认，请核对填写位置".to_string());
        let requests_main = candidate
            .requested_platforms
            .iter()
            .any(|platform| platform == "MAIN");
        let requests_app = candidate
            .requested_platforms
            .iter()
            .any(|platform| platform == "APP");
        if requests_main && main_token.trim().is_empty() {
            main_token = candidate.inspection.token.clone();
        } else if requests_app && app_token.trim().is_empty() {
            app_token = candidate.inspection.token.clone();
        } else {
            return Ok(failure(
                "部分登录信息的用途无法确认，不能自动调整，请核对填写位置后重试",
            ));
        }
    }
    if main_token.trim().is_empty() {
        main_token = existing_main_token.to_string();
    }
    if app_token.trim().is_empty() {
        app_token = existing_app_token.to_string();
    }
    if !main_token.trim().is_empty() && main_token == app_token {
        let detected = candidates
            .iter()
            .find(|candidate| candidate.inspection.token == main_token)
            .map(|candidate| candidate.inspection.platform.as_str());
        if detected == Some("APP") {
            main_token.clear();
        } else {
            app_token.clear();
        }
        notices.push("相同登录信息已去重".to_string());
    }
    let identity = inspections.iter().find(|inspection| {
        !inspection.uid.trim().is_empty()
            || !inspection.eid.trim().is_empty()
            || !inspection.name.trim().is_empty()
    });
    let result = json!({
        "success": true,
        "mainToken": main_token,
        "appToken": app_token,
        "uid": identity.map(|i| i.uid.clone()).unwrap_or_default(),
        "eid": identity.map(|i| i.eid.clone()).unwrap_or_default(),
        "phone": returned_phones.first().cloned().unwrap_or_default(),
        "name": identity.map(|i| i.name.clone()).unwrap_or_default(),
        "notices": distinct_notices(notices),
        "error": "",
    });
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn probe(types: &str) -> String {
        let sets: Vec<Vec<i64>> = serde_json::from_str(types).unwrap();
        let missions: Vec<Value> = sets
            .into_iter()
            .map(|set| json!({"stype": set}))
            .collect();
        json!({
            "viewMain": {"code": 0, "data": {"id": "u1"}},
            "viewApp": {"code": 0, "data": {"id": "u1"}},
            "missionMain": {"code": 0, "data": {"missions": missions}},
        })
        .to_string()
    }

    fn inspected(types: &str) -> Value {
        serde_json::from_str(&inspect("token", &probe(types), "").unwrap()).unwrap()
    }

    #[test]
    fn inspect_uses_observed_mission_platform_sets() {
        let device = inspected("[[1,5],[1],[1],[1],[1]]");
        let score = inspected("[[1,5],[5],[5],[5]]");
        assert_eq!(true, device["valid"]);
        assert_eq!(true, score["valid"]);
        assert_eq!("APP", device["platform"]);
        assert_eq!("MAIN", score["platform"]);
        assert_eq!("u1", device["uid"]);
    }

    #[test]
    fn inspect_does_not_guess_from_empty_shared_or_conflicting_platforms() {
        for types in ["[]", "[[1,5]]", "[[1],[5]]"] {
            let result = inspected(types);
            assert_eq!(true, result["valid"]);
            assert_eq!("UNKNOWN", result["platform"], "types={types}");
        }
    }

    #[test]
    fn inspect_requires_successful_well_formed_mission_evidence() {
        let mut probe1: Value = serde_json::from_str(&probe("[[1]]")).unwrap();
        probe1["missionMain"]["code"] = json!(-99);
        let mut probe2: Value = serde_json::from_str(&probe("[[1]]")).unwrap();
        probe2["missionMain"]["data"]["missions"][0]
            .as_object_mut()
            .unwrap()
            .remove("stype");
        let probe3 = probe("[[1,9]]");
        for probe_json in [probe1.to_string(), probe2.to_string(), probe3] {
            let result: Value = serde_json::from_str(&inspect("token", &probe_json, "").unwrap()).unwrap();
            assert_eq!("UNKNOWN", result["platform"]);
        }
    }

    fn candidate(token: &str, detected: &str, requested: &[&str], uid: &str) -> String {
        json!({
            "token": token, "valid": true, "platform": detected, "uid": uid,
            "eid": "", "phone": "", "name": "", "error": "",
            "requestedPlatforms": requested,
        })
        .to_string()
    }

    fn resolve_json(candidates: &[String], expected_phone: &str) -> Value {
        let arr = format!("[{}]", candidates.join(","));
        serde_json::from_str(&resolve(&arr, expected_phone, "", "").unwrap()).unwrap()
    }

    #[test]
    fn resolve_corrects_reversed_tokens() {
        let out = resolve_json(
            &[
                candidate("app-token", "APP", &["MAIN"], "u1"),
                candidate("main-token", "MAIN", &["APP"], "u1"),
            ],
            "13800000000",
        );
        assert_eq!(true, out["success"]);
        assert_eq!("main-token", out["mainToken"]);
        assert_eq!("app-token", out["appToken"]);
        assert!(out["notices"].as_array().unwrap().iter().any(|n| n == "设备与积分登录信息的位置已自动调整"));
    }

    #[test]
    fn resolve_merges_two_app_tokens_and_prefers_app_field() {
        let out = resolve_json(
            &[
                candidate("older-app-token", "APP", &["MAIN"], "u1"),
                candidate("newer-app-token", "APP", &["APP"], "u1"),
            ],
            "13800000000",
        );
        assert_eq!(true, out["success"]);
        assert_eq!("", out["mainToken"]);
        assert_eq!("newer-app-token", out["appToken"]);
        assert!(out["notices"].as_array().unwrap().iter().any(|n| n == "检测到多条设备控制登录，已合并"));
    }

    #[test]
    fn resolve_deduplicates_same_token_and_rejects_different_accounts() {
        let out = resolve_json(
            &[candidate("same-token", "APP", &["MAIN", "APP"], "u1")],
            "13800000000",
        );
        assert_eq!("", out["mainToken"]);
        assert_eq!("same-token", out["appToken"]);
        let diff = resolve_json(
            &[
                candidate("main-token", "MAIN", &["MAIN"], "u1"),
                candidate("app-token", "APP", &["APP"], "u2"),
            ],
            "13800000000",
        );
        assert_eq!(false, diff["success"]);
        assert!(diff["error"].as_str().unwrap().contains("不同账户"));
    }

    #[test]
    fn resolve_keeps_unknown_inputs_in_place_and_warns() {
        let out = resolve_json(
            &[
                candidate("first", "UNKNOWN", &["MAIN"], "u1"),
                candidate("second", "UNKNOWN", &["APP"], "u1"),
            ],
            "13800000000",
        );
        assert_eq!(true, out["success"]);
        assert_eq!("first", out["mainToken"]);
        assert_eq!("second", out["appToken"]);
        assert_eq!(json!(["部分登录信息的用途暂时无法确认，请核对填写位置"]), out["notices"]);
    }

    #[test]
    fn resolve_rejects_unknown_token_when_slot_is_occupied() {
        let out = resolve_json(
            &[
                candidate("device", "APP", &["MAIN"], "u1"),
                candidate("unknown", "UNKNOWN", &["APP"], "u1"),
            ],
            "13800000000",
        );
        assert_eq!(false, out["success"]);
        assert!(out["error"].as_str().unwrap().contains("不能自动调整"));
    }
}

