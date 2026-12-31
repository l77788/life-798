//! Device display-name/location extraction from `/ui/app/dev/home/1`.
//!
//! Migrated from `DeviceDetailParser.kt`.

use serde_json::{json, Map, Value};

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

fn opt_int(obj: &Map<String, Value>, key: &str, default: i64) -> i64 {
    obj.get(key).map(value_to_i64).unwrap_or(default)
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn clean(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&#38;", "&")
        .replace("amp;", "")
        .trim()
        .to_string()
}

fn parse_json_object(json_text: &str) -> Option<Map<String, Value>> {
    if json_text.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(obj)) => Some(obj),
        _ => None,
    }
}

/// Mirrors `DeviceDetailParser.parse`. Returns a JSON object
/// `{id,name,location}` or `None` when the lookup did not succeed.
pub fn parse(json_text: &str, fallback_id: &str) -> Option<String> {
    let root = parse_json_object(json_text)?;
    if opt_int(&root, "code", -999) != 0 {
        return None;
    }
    let device = root
        .get("data")
        .and_then(Value::as_object)?
        .get("device")
        .and_then(Value::as_object)?;

    let raw_id = clean(&opt_string(device, "id", ""));
    let id = if raw_id.is_empty() {
        fallback_id.trim().to_string()
    } else {
        raw_id
    };
    if id.is_empty() {
        return None;
    }
    let name = clean(&opt_string(device, "name", ""));
    let ep_name = device
        .get("ep")
        .and_then(Value::as_object)
        .map(|ep| clean(&opt_string(ep, "name", "")))
        .unwrap_or_default();
    let addr_detail = device
        .get("addr")
        .and_then(Value::as_object)
        .map(|addr| clean(&opt_string(addr, "detail", "")))
        .unwrap_or_default();
    let location = if ep_name.is_empty() {
        addr_detail
    } else if addr_detail.is_empty() {
        ep_name
    } else if addr_detail.contains(&ep_name) {
        addr_detail
    } else if ep_name.contains(&addr_detail) {
        ep_name
    } else {
        format!("{ep_name} · {addr_detail}")
    };
    serde_json::to_string(&json!({ "id": id, "name": name, "location": location })).ok()
}

/// Mirrors `DeviceDetailParser.errorMessage`.
pub fn error_message(json_text: &str, err: &str) -> String {
    if let Some(root) = parse_json_object(json_text) {
        let code = opt_int(&root, "code", -999);
        if code == -99 {
            return "登录已过期，请重新登录".to_string();
        }
        if code != 0 {
            let msg = clean(&opt_string(&root, "msg", ""));
            return if msg.is_empty() {
                format!("code={code}")
            } else {
                msg
            };
        }
    }
    if !err.trim().is_empty() {
        err.to_string()
    } else {
        "未查到设备信息".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn parsed(json_text: &str, fallback: &str) -> Option<Value> {
        parse(json_text, fallback).map(|s| serde_json::from_str(&s).unwrap())
    }

    #[test]
    fn parses_official_name_and_location() {
        let json = r#"{"code":0,"data":{"device":{"id":"DEV123456789012","name":"一教 &amp; 二楼饮水机","ep":{"name":"示例大学"},"addr":{"detail":"第一教学楼二楼"}}}}"#;
        let info = parsed(json, "DEV123456789012").unwrap();
        assert_eq!("DEV123456789012", info["id"]);
        assert_eq!("一教 & 二楼饮水机", info["name"]);
        assert_eq!("示例大学 · 第一教学楼二楼", info["location"]);
    }

    #[test]
    fn deduplicates_location_and_falls_back_to_input_id() {
        let json = r#"{"code":0,"data":{"device":{"name":"宿舍楼饮水机","ep":{"name":"示例大学"},"addr":{"detail":"示例大学"}}}}"#;
        let info = parsed(json, "RAW_DID_01").unwrap();
        assert_eq!("RAW_DID_01", info["id"]);
        assert_eq!("宿舍楼饮水机", info["name"]);
        assert_eq!("示例大学", info["location"]);
    }

    #[test]
    fn returns_none_and_formats_errors_on_failure() {
        let expired = r#"{"code":-99,"msg":"登录状态已过期"}"#;
        assert_eq!(None, parsed(expired, "D1"));
        assert_eq!("登录已过期，请重新登录", error_message(expired, ""));
        let missing = r#"{"code":-1,"msg":"设备不存在"}"#;
        assert_eq!(None, parsed(missing, "D1"));
        assert_eq!("设备不存在", error_message(missing, ""));
        assert_eq!(None, parsed("", "D1"));
        assert_eq!("timeout", error_message("", "timeout"));
        assert_eq!("code=-1", error_message(r#"{"code":-1,"msg":" "}"#, ""));
        assert_eq!("未查到设备信息", error_message("", " "));
    }

    #[test]
    fn blank_id_and_fallback_returns_none() {
        let json = r#"{"code":0,"data":{"device":{"id":" ","name":"设备"}}}"#;
        assert_eq!(None, parsed(json, "  "));
        assert_eq!("", clean(" amp; "));
    }
}

