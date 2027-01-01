//! Today's completed-task counting for `TaskForegroundService`.
//!
//! Migrated from `TaskForegroundService.parseTodayDoneCount`. The local
//! midnight boundary is still computed by Kotlin's `Calendar` and passed in;
//! this module only filters and aggregates the score response.

use serde_json::{Map, Value};

fn value_to_i64(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => {
            let trimmed = s.trim();
            trimmed
                .parse::<i64>()
                .ok()
                .or_else(|| trimmed.parse::<f64>().ok().map(|f| f as i64))
        }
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

/// Mirrors `parseTodayDoneCount(scoreJson)`:
/// - non-zero/missing `code` or non-array `data` yields `{}`
/// - only items whose `ctime` is at or after `start_millis` count
/// - the key is `data.adId`, blank ids are ignored, counts are grouped per id
///
/// Returns a JSON object mapping `adId -> count`; insertion order follows the
/// first appearance of each id (matching Kotlin `mutableMapOf`).
pub fn today_done_counts(score_json: &str, start_millis: i64) -> String {
    let root = match serde_json::from_str::<Value>(score_json) {
        Ok(Value::Object(map)) => map,
        _ => return "{}".to_string(),
    };
    if opt_int(&root, "code", -999) != 0 {
        return "{}".to_string();
    }
    let Some(Value::Array(items)) = root.get("data") else {
        return "{}".to_string();
    };
    let mut out: Map<String, Value> = Map::new();
    for item in items {
        let Some(obj) = item.as_object() else {
            continue;
        };
        if opt_int(obj, "ctime", 0) < start_millis {
            continue;
        }
        let Some(data) = obj.get("data").and_then(Value::as_object) else {
            continue;
        };
        let ad_id = opt_string(data, "adId", "");
        if ad_id.trim().is_empty() {
            continue;
        }
        let next = out.get(&ad_id).and_then(value_to_i64).unwrap_or(0) + 1;
        out.insert(ad_id, Value::from(next));
    }
    Value::Object(out).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(json_text: &str) -> Map<String, Value> {
        match serde_json::from_str::<Value>(json_text).unwrap() {
            Value::Object(map) => map,
            _ => panic!("expected object"),
        }
    }

    #[test]
    fn filters_by_start_and_groups_by_ad_id() {
        let start: i64 = 1_700_000_000_000;
        let response = format!(
            r#"{{
                "code": 0,
                "data": [
                    {{"ctime": {start}, "data": {{"adId": "ad-1"}}}},
                    {{"ctime": {}, "data": {{"adId": "ad-1"}}}},
                    {{"ctime": {}, "data": {{"adId": "ad-1"}}}},
                    {{"ctime": 123, "data": {{"adId": "ad-2"}}}},
                    {{"ctime": {start}, "data": {{"adId": "ad-2"}}}},
                    {{"ctime": {start}, "data": {{"adId": "   "}}}},
                    {{"ctime": {start}, "data": {{"adId": ""}}}},
                    {{"ctime": {start}, "data": {{}}}},
                    {{"ctime": {start}}},
                    {{"ctime": {start}, "data": {{"adId": 42}}}},
                    "not-an-object"
                ]
            }}"#,
            start + 5,
            start - 1
        );
        let counts = parsed(&today_done_counts(&response, start));
        assert_eq!(3, counts.len());
        assert_eq!(2, counts["ad-1"]);
        assert_eq!(1, counts["ad-2"]);
        assert_eq!(1, counts["42"]);
    }

    #[test]
    fn ctime_as_numeric_string_is_honored_at_boundary() {
        let start: i64 = 1_700_000_000_000;
        let response = format!(
            r#"{{
                "code": "0",
                "data": [
                    {{"ctime": "{start}", "data": {{"adId": "at-boundary"}}}},
                    {{"ctime": "{}", "data": {{"adId": "too-early"}}}},
                    {{"ctime": "not-a-number", "data": {{"adId": "missing-default-zero"}}}}
                ]
            }}"#,
            start - 1_000
        );
        let counts = parsed(&today_done_counts(&response, start));
        assert_eq!(1, counts.len());
        assert_eq!(1, counts["at-boundary"]);
        assert!(!counts.contains_key("too-early"));
        assert!(!counts.contains_key("missing-default-zero"));
    }

    #[test]
    fn non_success_or_malformed_payloads_yield_empty_map() {
        let start: i64 = 1_000;
        assert!(parsed(&today_done_counts(
            r#"{"code": -99, "data": [{"ctime": 2000, "data": {"adId": "a"}}]}"#,
            start
        ))
        .is_empty());
        assert!(parsed(&today_done_counts(
            r#"{"data": [{"ctime": 2000, "data": {"adId": "a"}}]}"#,
            start
        ))
        .is_empty());
        assert!(parsed(&today_done_counts(
            r#"{"code": 0, "data": {"adId": "a"}}"#,
            start
        ))
        .is_empty());
        assert!(parsed(&today_done_counts("", start)).is_empty());
        assert!(parsed(&today_done_counts("not-json", start)).is_empty());
    }
}
