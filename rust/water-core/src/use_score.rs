//! Server "use score" preference evaluation and reconciliation.
//!
//! Migrated from `UseScoreSync` and `UseScorePreference.reconcile` in
//! `UseScorePreference.kt`.

use serde_json::{json, Map, Value};

fn parse_object(json_text: &str) -> Option<Map<String, Value>> {
    if json_text.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(obj)) => Some(obj),
        _ => None,
    }
}

fn opt_int(obj: &Map<String, Value>, key: &str, default: i64) -> i64 {
    match obj.get(key) {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(default),
        Some(Value::String(s)) => s
            .parse::<i64>()
            .ok()
            .or_else(|| s.parse::<f64>().ok().map(|f| f as i64))
            .unwrap_or(default),
        _ => default,
    }
}

/// Mirrors `UseScoreSync.evaluateWrite`.
pub fn evaluate_write(json_text: &str) -> bool {
    parse_object(json_text)
        .map(|root| opt_int(&root, "code", -999) == 0)
        .unwrap_or(false)
}

/// Mirrors `UseScoreSync.evaluateRead`: returns `Some(0|1)` or `None` for unknown.
pub fn evaluate_read(json_text: &str) -> Option<i64> {
    let root = parse_object(json_text)?;
    if opt_int(&root, "code", -999) != 0 {
        return None;
    }
    let account = root
        .get("data")
        .and_then(Value::as_object)?
        .get("account")
        .and_then(Value::as_object)?;
    if !account.contains_key("useScore") || account.get("useScore").map(Value::is_null).unwrap_or(false) {
        return Some(0);
    }
    let value = match account.get("useScore") {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))?,
        Some(Value::String(s)) => s.parse::<i64>().ok()?,
        _ => return None,
    };
    match value {
        1 => Some(1),
        0 => Some(0),
        _ => None,
    }
}

/// Mirrors `UseScoreSync.decide`.
pub fn decide(server_before: Option<i64>, desired: bool) -> bool {
    let target = if desired { 1 } else { 0 };
    server_before == Some(target)
}

/// Mirrors `UseScoreSync.outcome`.
pub fn outcome(write_ok: bool, server_after: Option<i64>, desired: bool) -> &'static str {
    let target = if desired { 1 } else { 0 };
    if write_ok && server_after == Some(target) {
        "ENABLED"
    } else {
        "FAILED"
    }
}

/// Mirrors `UseScorePreference.reconcile` decision part. Returns
/// `{enabled, confirmed, changed}`.
pub fn reconcile_json(
    current_enabled: bool,
    current_confirmed: bool,
    account_key_blank: bool,
    server_value: Option<i64>,
) -> String {
    if account_key_blank || !matches!(server_value, Some(0) | Some(1)) {
        return json!({
            "enabled": current_enabled,
            "confirmed": current_confirmed,
            "changed": false,
        })
        .to_string();
    }
    let enabled = server_value == Some(1);
    let confirmed = true;
    let changed = enabled != current_enabled || !current_confirmed;
    json!({ "enabled": enabled, "confirmed": confirmed, "changed": changed }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn master(use_score: Option<Value>) -> String {
        let mut account = Map::new();
        if let Some(value) = use_score {
            account.insert("useScore".to_string(), value);
        }
        json!({"code": 0, "data": {"account": Value::Object(account)}}).to_string()
    }

    #[test]
    fn write_success_requires_code_zero() {
        assert!(evaluate_write(r#"{"code":0}"#));
        assert!(!evaluate_write(r#"{"code":-1,"msg":"验签失败"}"#));
        assert!(!evaluate_write(""));
    }

    #[test]
    fn read_extracts_only_valid_preference_bit() {
        assert_eq!(Some(1), evaluate_read(&master(Some(json!(1)))));
        assert_eq!(Some(0), evaluate_read(&master(Some(json!(0)))));
        assert_eq!(Some(0), evaluate_read(&master(None)));
        assert_eq!(Some(0), evaluate_read(&master(Some(Value::Null))));
        assert_eq!(None, evaluate_read(&master(Some(json!("yes")))));
        assert_eq!(None, evaluate_read(&master(Some(json!(2)))));
        assert_eq!(None, evaluate_read(&master(Some(json!(true)))));
        assert_eq!(None, evaluate_read(r#"{"code":-99}"#));
        assert_eq!(None, evaluate_read(""));
        assert_eq!(Some(1), evaluate_read(&master(Some(json!("1")))));
    }

    #[test]
    fn decide_skips_redundant_write() {
        assert!(decide(Some(1), true));
        assert!(!decide(Some(0), true));
        assert!(!decide(None, true));
        assert!(decide(Some(0), false));
        assert!(!decide(Some(1), false));
    }

    #[test]
    fn outcome_requires_write_and_read_back_agreement() {
        assert_eq!("ENABLED", outcome(true, Some(1), true));
        assert_eq!("FAILED", outcome(true, Some(0), true));
        assert_eq!("FAILED", outcome(true, None, true));
        assert_eq!("FAILED", outcome(false, Some(1), true));
        assert_eq!("ENABLED", outcome(true, Some(0), false));
        assert_eq!("FAILED", outcome(false, Some(0), false));
    }

    #[test]
    fn reconcile_keeps_state_on_blank_key_or_unknown_value() {
        let out: Value = serde_json::from_str(&reconcile_json(true, false, true, Some(0))).unwrap();
        assert_eq!(json!({"enabled": true, "confirmed": false, "changed": false}), out);
        let out: Value = serde_json::from_str(&reconcile_json(true, true, false, Some(2))).unwrap();
        assert_eq!(json!({"enabled": true, "confirmed": true, "changed": false}), out);
        let out: Value = serde_json::from_str(&reconcile_json(true, false, false, Some(0))).unwrap();
        assert_eq!(json!({"enabled": false, "confirmed": true, "changed": true}), out);
        let out: Value = serde_json::from_str(&reconcile_json(false, true, false, Some(0))).unwrap();
        assert_eq!(json!({"enabled": false, "confirmed": true, "changed": false}), out);
    }
}

