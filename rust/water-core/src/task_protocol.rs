//! Task request bodies and server failure classification.
//!
//! Migrated from `TaskProtocol.kt`.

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

fn parse_object(json_text: &str) -> Option<Map<String, Value>> {
    if json_text.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(obj)) => Some(obj),
        _ => None,
    }
}

fn is_app(platform: &str) -> bool {
    platform == "APP"
}

/// Mirrors `TaskProtocol.missionBody`.
pub fn mission_body(ad_id: &str, score: i32, platform: &str) -> Result<String, String> {
    if is_app(platform) {
        if score <= 0 {
            return Err("任务积分配置无效".to_string());
        }
        let body = json!({
            "adId": ad_id,
            "type": 101,
            "addScore": score,
            "addScoreType": 4,
        });
        serde_json::to_string(&body).map_err(|e| e.to_string())
    } else {
        let body = json!({ "adId": ad_id, "type": 101 });
        serde_json::to_string(&body).map_err(|e| e.to_string())
    }
}

/// Mirrors `TaskProtocol.signInBody`.
pub fn sign_in_body(
    ad_id: &str,
    week_day: i32,
    base_score: i32,
    platform: &str,
) -> Result<String, String> {
    if !(1..=7).contains(&week_day) || base_score < 0 {
        return Err("weekDay 或 baseScore 无效".to_string());
    }
    let body = if is_app(platform) {
        json!({
            "adId": ad_id,
            "weekday": week_day,
            "addScore": base_score,
            "addScoreType": 1,
        })
    } else {
        json!({
            "adId": ad_id,
            "weekDay": week_day,
        })
    };
    serde_json::to_string(&body).map_err(|e| e.to_string())
}

/// Mirrors `TaskProtocol.isVersionBlockedFailure`.
pub fn is_version_blocked_failure(json_text: &str) -> bool {
    let Some(obj) = parse_object(json_text) else {
        return false;
    };
    if opt_int(&obj, "code", -999) == 0 {
        return false;
    }
    let msg = opt_string(&obj, "msg", "");
    msg.contains("版本过低") || msg.contains("更新APP") || msg.contains("升级最新版")
}

/// Mirrors `TaskProtocol.shouldSkipRemainingRounds`.
pub fn should_skip_remaining_rounds(json_text: &str) -> bool {
    if is_version_blocked_failure(json_text) {
        return true;
    }
    let Some(obj) = parse_object(json_text) else {
        return false;
    };
    if opt_int(&obj, "code", -999) == 0 {
        return false;
    }
    let msg = opt_string(&obj, "msg", "");
    msg.contains("上限") || msg.contains("已完成")
}

/// Mirrors `TaskProtocol.failure`. `has_error` distinguishes a Java `null`
/// error from an explicit empty string.
pub fn failure(json_text: &str, error_text: &str, has_error: bool, token: &str) -> String {
    let obj = parse_object(json_text);
    let code = obj.as_ref().map(|o| opt_int(o, "code", -999));
    let message = if code == Some(-99) {
        "登录已过期，请重新完成该平台登录（code=-99）".to_string()
    } else if let Some(obj) = obj.as_ref() {
        format!(
            "code={} {}",
            code.unwrap_or(-999),
            opt_string(obj, "msg", "服务端未说明原因")
        )
    } else if has_error {
        error_text.to_string()
    } else {
        "网络响应为空".to_string()
    };
    if token.trim().is_empty() {
        message
    } else {
        message.replace(token, "[Token]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn body(text: String) -> Value {
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn mission_bodies_follow_platform() {
        let app = body(mission_body("mission", 7, "APP").unwrap());
        assert_eq!(101, app["type"]);
        assert_eq!(7, app["addScore"]);
        assert_eq!(4, app["addScoreType"]);
        assert_eq!("mission", app["adId"]);
        let main = body(mission_body("mission", 7, "MAIN").unwrap());
        assert_eq!(2, main.as_object().unwrap().len());
        assert!(mission_body("mission", 0, "APP").is_err());
    }

    #[test]
    fn sign_in_bodies_follow_platform() {
        let app = body(sign_in_body("daily", 3, 5, "APP").unwrap());
        assert_eq!(3, app["weekday"]);
        assert!(app.get("weekDay").is_none());
        assert_eq!(5, app["addScore"]);
        assert_eq!(1, app["addScoreType"]);
        let mini = body(sign_in_body("daily", 3, 5, "MAIN").unwrap());
        assert_eq!(3, mini["weekDay"]);
        assert!(mini.get("addScore").is_none());
        assert!(sign_in_body("daily", 0, 5, "APP").is_err());
        assert!(sign_in_body("daily", 3, -1, "APP").is_err());
    }

    #[test]
    fn version_blocked_and_limit_errors_skip_remaining_rounds() {
        let low_version = r#"{"code":-1,"msg":"版本过低，请更新APP版本"}"#;
        assert!(is_version_blocked_failure(low_version));
        assert!(should_skip_remaining_rounds(low_version));
        let reached_limit = r#"{"code":-1,"msg":"今日已达上限"}"#;
        assert!(!is_version_blocked_failure(reached_limit));
        assert!(should_skip_remaining_rounds(reached_limit));
        let transient_sign = r#"{"code":-1,"msg":"验签失败"}"#;
        assert!(!is_version_blocked_failure(transient_sign));
        assert!(!should_skip_remaining_rounds(transient_sign));
        let ok = r#"{"code":0,"msg":"版本过低"}"#;
        assert!(!is_version_blocked_failure(ok));
        assert!(!should_skip_remaining_rounds(ok));
        assert!(!should_skip_remaining_rounds(""));
    }

    #[test]
    fn failure_messages_distinguish_expiry_and_redact_tokens() {
        assert!(failure(r#"{"code":-99}"#, "", false, "token").contains("重新"));
        let message = failure(
            r#"{"code":-1,"msg":"reject sensitive-token"}"#,
            "",
            false,
            "sensitive-token",
        );
        assert!(message.contains("code=-1"));
        assert!(!message.contains("sensitive-token"));
        assert_eq!("HTTP 503", failure("", "HTTP 503", true, "token"));
        assert_eq!("网络响应为空", failure("", "", false, "token"));
        assert_eq!("", failure("", "", true, "token"));
        assert_eq!("code=-1 服务端未说明原因", failure(r#"{"code":-1}"#, "", false, ""));
    }
}

