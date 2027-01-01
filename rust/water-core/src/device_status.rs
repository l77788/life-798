//! Device business status classification and partial status response parsing.
//!
//! Migrated from `DeviceStatus.kt`.

use serde_json::{json, Map, Value};

pub const OFF: i64 = 0;
pub const ON: i64 = 1;
pub const ERROR: i64 = 2;
pub const WORK: i64 = 10;
pub const FLUSH: i64 = 20;
pub const PREPARE: i64 = 30;
pub const LOCKED: i64 = 99;
pub const FORCE_LOCKED: i64 = 98;

const MIN_I32: i64 = i32::MIN as i64;

pub fn is_in_use(status: Option<i64>) -> bool {
    matches!(status, Some(ON) | Some(PREPARE) | Some(WORK) | Some(FLUSH))
}

pub fn is_standby(status: Option<i64>) -> bool {
    status == Some(LOCKED)
}

pub fn is_abnormal(status: Option<i64>) -> bool {
    matches!(status, Some(ERROR) | Some(FORCE_LOCKED))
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

fn normalize_status(value: Option<i64>) -> Option<i64> {
    match value {
        None | Some(MIN_I32) => None,
        Some(other) => Some(other),
    }
}

/// Mirrors `DeviceStatusParser.parse`: returns a JSON snapshot
/// `{id,status,networkStatus}` or `None` when the envelope must be ignored.
pub fn parse(json_text: &str, expected_did: &str) -> Option<String> {
    if json_text.trim().is_empty() {
        return None;
    }
    let root: Value = serde_json::from_str(json_text).ok()?;
    let root = root.as_object()?;
    if opt_int(root, "code", -999) != 0 {
        return None;
    }
    let data = root.get("data")?.as_object()?;
    let device = data.get("device")?.as_object()?;
    let id = opt_string(device, "id", "");
    if id.is_empty() || id != expected_did {
        return None;
    }
    let status = if device.contains_key("gene") {
        let from_gene = device
            .get("gene")
            .and_then(Value::as_object)
            .map(|gene| opt_int(gene, "status", MIN_I32));
        normalize_status(from_gene)
    } else {
        None
    };
    let network_status = if device.contains_key("status") {
        normalize_status(Some(opt_int(device, "status", MIN_I32)))
    } else {
        None
    };
    Some(
        json!({
            "id": id,
            "status": status,
            "networkStatus": network_status,
        })
        .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn envelope(did: &str, status: Option<i64>, network: Option<i64>) -> String {
        let mut device = Map::new();
        device.insert("id".to_string(), json!(did));
        if let Some(status) = status {
            device.insert("gene".to_string(), json!({"status": status}));
        }
        if let Some(network) = network {
            device.insert("status".to_string(), json!(network));
        }
        json!({ "code": 0, "data": { "device": Value::Object(device) } }).to_string()
    }

    fn parsed(json_text: &str, expected_did: &str) -> Option<Value> {
        parse(json_text, expected_did).map(|raw| serde_json::from_str(&raw).unwrap())
    }

    #[test]
    fn status_classification_matches_official_device_status() {
        assert!(is_in_use(Some(ON)));
        assert!(is_in_use(Some(PREPARE)));
        assert!(is_in_use(Some(WORK)));
        assert!(is_in_use(Some(FLUSH)));
        assert!(!is_in_use(Some(LOCKED)));
        assert!(!is_in_use(Some(OFF)));
        assert!(!is_in_use(None));
        assert!(is_standby(Some(LOCKED)));
        assert!(!is_standby(Some(WORK)));
        assert!(!is_standby(None));
        assert!(is_abnormal(Some(ERROR)));
        assert!(is_abnormal(Some(FORCE_LOCKED)));
        assert!(!is_abnormal(Some(LOCKED)));
    }

    #[test]
    fn parse_reads_business_status_from_gene() {
        let snapshot = parsed(&envelope("dev-a", Some(WORK), Some(1)), "dev-a").unwrap();
        assert_eq!("dev-a", snapshot["id"]);
        assert_eq!(WORK, snapshot["status"]);
        assert_eq!(1, snapshot["networkStatus"]);
    }

    #[test]
    fn parse_treats_locked_as_standby_and_keeps_missing_status_null() {
        let snapshot = parsed(&envelope("dev-a", Some(LOCKED), Some(1)), "dev-a").unwrap();
        assert_eq!(LOCKED, snapshot["status"]);
        let no_gene = parsed(&envelope("dev-a", None, Some(1)), "dev-a").unwrap();
        assert!(no_gene["status"].is_null());
    }

    #[test]
    fn parse_rejects_wrong_device_and_error_envelope() {
        assert_eq!(None, parsed(&envelope("dev-b", Some(WORK), Some(1)), "dev-a"));
        assert_eq!(
            None,
            parsed(r#"{"code":-99,"msg":"expired"}"#, "dev-a")
        );
        assert_eq!(None, parsed("", "dev-a"));
        assert_eq!(None, parsed(r#"{"code":0}"#, "dev-a"));
    }

    #[test]
    fn parse_ignores_network_only_status_to_avoid_false_idle() {
        let snapshot = parsed(&envelope("dev-a", None, Some(1)), "dev-a").unwrap();
        assert!(snapshot["status"].is_null());
    }
}

