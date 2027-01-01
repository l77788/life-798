//! Pure request helpers for `IlifeApi`.
//!
//! Covers request body construction, retry eligibility and clock-offset
//! plausibility; HTTP I/O and thread orchestration stay in Java.

use crate::task_protocol;
use serde_json::{json, Map, Value};

const DEVICE_LOGIN_REJECTED_MESSAGE: &str =
    "设备登录信息未被接受，请检查是否填反或重新完成设备登录";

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
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(default),
        _ => default,
    }
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// Mirrors `deliverDevStartResult`. Returns `{text, error}` where exactly one
/// is non-null.
pub fn device_start_result(json_text: &str) -> String {
    let root = parse_object(json_text).unwrap_or_default();
    let code = opt_int(&root, "code", -999);
    let msg = opt_string(&root, "msg", "");
    let (text, error): (Option<String>, Option<String>) = match code {
        0 => (Some("成功 ✓".to_string()), None),
        -99 => (None, Some("TOKEN_EXPIRED".to_string())),
        -21 => (None, Some(DEVICE_LOGIN_REJECTED_MESSAGE.to_string())),
        -88 => (None, Some("未签约代扣协议，请在服务端完成签约后再使用".to_string())),
        -87 => (None, Some("签约已过期，请重新签约".to_string())),
        -52 => (None, Some("账户欠费，请充值后使用".to_string())),
        -20 => (None, Some("未绑定一卡通账号，请先完成账户绑定".to_string())),
        -19 => (None, Some("设备准备中，请稍后".to_string())),
        -82 => (None, Some("需要支付".to_string())),
        other => (
            None,
            Some(if msg.is_empty() {
                format!("code={other}")
            } else {
                msg
            }),
        ),
    };
    json!({ "text": text, "error": error }).to_string()
}

/// Mirrors the result branch of `devEndWithToken`: code 0 reports
/// "设备已停止", otherwise the standard task failure message with token redaction.
pub fn device_stop_result(json_text: &str, token: &str) -> String {
    let code = parse_object(json_text)
        .map(|root| opt_int(&root, "code", -999))
        .unwrap_or(-999);
    if code == 0 {
        json!({ "text": "设备已停止", "error": Value::Null }).to_string()
    } else {
        let error = task_protocol::failure(json_text, "", false, token);
        json!({ "text": Value::Null, "error": error }).to_string()
    }
}

/// Mirrors the result branch of `IlifeApi.setFavoriteDevice`: code 0 reports
/// "已同步收藏" or "已移除", -99 reports `TOKEN_EXPIRED`, otherwise the
/// server `msg` with a `code=<code>` fallback.
pub fn favorite_result(json_text: &str, remove: bool) -> String {
    let root = parse_object(json_text).unwrap_or_default();
    let code = opt_int(&root, "code", -999);
    let msg = opt_string(&root, "msg", "");
    let (text, error): (Option<String>, Option<String>) = if code == 0 {
        (
            Some(if remove { "已移除" } else { "已同步收藏" }.to_string()),
            None,
        )
    } else if code == -99 {
        (None, Some("TOKEN_EXPIRED".to_string()))
    } else {
        (
            None,
            Some(if msg.is_empty() {
                format!("code={code}")
            } else {
                msg
            }),
        )
    };
    json!({ "text": text, "error": error }).to_string()
}

/// Mirrors `IlifeApi.rechargeOrderBody`.
pub fn recharge_order_body(endpoint_id: &str, owner_id: &str, product_id: &str) -> String {
    json!({
        "cata": 1,
        "contact": { "id": owner_id },
        "ep": { "id": endpoint_id },
        "note": "钱包充值",
        "owner": { "id": owner_id },
        "prds": [ { "id": product_id, "count": 1 } ],
    })
    .to_string()
}

/// Body for `POST /acc/upt` (`useScore` 0/1).
pub fn set_use_score_body(enabled: bool) -> String {
    json!({ "useScore": if enabled { 1 } else { 0 } }).to_string()
}

/// Mirrors `IlifeApi.isRetryable`: only idempotent GET requests are retried,
/// and `/dev/` endpoints never are (GET with device-control side effects).
pub fn is_retryable(method: &str, url: Option<&str>) -> bool {
    if !method.eq_ignore_ascii_case("GET") {
        return false;
    }
    match url {
        None => true,
        Some(url) => !url.contains("/dev/"),
    }
}

/// Mirrors the plausibility check in `IlifeApi.updateAppClockOffset`:
/// server dates within 24 hours of the local clock produce an offset.
pub fn clock_offset(server_date_millis: i64, now_millis: i64) -> Option<i64> {
    if server_date_millis <= 0 {
        return None;
    }
    let offset = server_date_millis - now_millis;
    if offset.abs() <= 24 * 60 * 60_000 {
        Some(offset)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn recharge_order_body_uses_wallet_endpoint_and_owner() {
        let body: Value = serde_json::from_str(&recharge_order_body(
            "endpoint-1",
            "owner-1",
            "product-1",
        ))
        .unwrap();
        assert_eq!(1, body["cata"]);
        assert_eq!("owner-1", body["contact"]["id"]);
        assert_eq!("endpoint-1", body["ep"]["id"]);
        assert_eq!("owner-1", body["owner"]["id"]);
        assert_eq!("钱包充值", body["note"]);
        assert_eq!("product-1", body["prds"][0]["id"]);
        assert_eq!(1, body["prds"][0]["count"]);
    }

    #[test]
    fn use_score_body_is_zero_or_one() {
        let on: Value = serde_json::from_str(&set_use_score_body(true)).unwrap();
        assert_eq!(1, on["useScore"]);
        let off: Value = serde_json::from_str(&set_use_score_body(false)).unwrap();
        assert_eq!(0, off["useScore"]);
        assert_eq!(1, off.as_object().unwrap().len());
    }

    #[test]
    fn retryable_only_for_idempotent_gets() {
        assert!(is_retryable("GET", Some("https://x/api/v1/bill/lst-owner")));
        assert!(is_retryable("get", Some("https://x/api/v1/bill/lst-owner")));
        assert!(is_retryable("GET", None));
        assert!(!is_retryable("GET", Some("https://x/api/v1/dev/start?did=1")));
        assert!(!is_retryable("POST", Some("https://x/api/v1/bill/save")));
        assert!(!is_retryable("POST", None));
    }

    #[test]
    fn clock_offset_rejects_invalid_or_implausible_dates() {
        let now = 1_800_000_000_000i64;
        assert_eq!(None, clock_offset(0, now));
        assert_eq!(None, clock_offset(-5, now));
        assert_eq!(Some(500), clock_offset(now + 500, now));
        assert_eq!(Some(-500), clock_offset(now - 500, now));
        assert_eq!(Some(86_400_000), clock_offset(now + 86_400_000, now));
        assert_eq!(None, clock_offset(now + 86_400_001, now));
        assert_eq!(None, clock_offset(now + 86_500_000, now));
    }

    #[test]
    fn device_start_result_maps_known_codes_and_fallback_message() {
        let parse = |json: Value| -> Value {
            serde_json::from_str(&device_start_result(&json.to_string())).unwrap()
        };
        let ok = parse(json!({"code": 0}));
        assert_eq!("成功 ✓", ok["text"]);
        assert!(ok["error"].is_null());
        let expired = parse(json!({"code": -99}));
        assert!(expired["text"].is_null());
        assert_eq!("TOKEN_EXPIRED", expired["error"]);
        let rejected = parse(json!({"code": -21}));
        assert!(rejected["error"].as_str().unwrap().contains("重新完成设备登录"));
        assert_eq!(
            "未签约代扣协议，请在服务端完成签约后再使用",
            parse(json!({"code": -88}))["error"]
        );
        assert_eq!("签约已过期，请重新签约", parse(json!({"code": -87}))["error"]);
        assert_eq!("账户欠费，请充值后使用", parse(json!({"code": -52}))["error"]);
        assert_eq!(
            "未绑定一卡通账号，请先完成账户绑定",
            parse(json!({"code": -20}))["error"]
        );
        assert_eq!("设备准备中，请稍后", parse(json!({"code": -19}))["error"]);
        assert_eq!("需要支付", parse(json!({"code": -82}))["error"]);
        assert_eq!("服务端说明", parse(json!({"code": -1, "msg": "服务端说明"}))["error"]);
        assert_eq!("code=-1", parse(json!({"code": -1, "msg": ""}))["error"]);
        assert_eq!("code=-999", parse(json!({}))["error"]);
    }

    #[test]
    fn device_stop_result_reports_success_or_redacted_failure() {
        let ok: Value = serde_json::from_str(&device_stop_result(r#"{"code":0}"#, "token")).unwrap();
        assert_eq!("设备已停止", ok["text"]);
        assert!(ok["error"].is_null());
        let expired: Value =
            serde_json::from_str(&device_stop_result(r#"{"code":-99}"#, "token")).unwrap();
        assert!(expired["text"].is_null());
        assert!(expired["error"].as_str().unwrap().contains("重新"));
        let failed: Value = serde_json::from_str(&device_stop_result(
            r#"{"code":-1,"msg":"reject secret-token"}"#,
            "secret-token",
        ))
        .unwrap();
        assert!(!failed["error"].as_str().unwrap().contains("secret-token"));
        assert!(failed["error"].as_str().unwrap().contains("code=-1"));
    }

    #[test]
    fn favorite_result_maps_success_expired_and_failure_codes() {
        let parse = |text: String| -> Value { serde_json::from_str(&text).unwrap() };
        let added = parse(favorite_result(r#"{"code":0,"msg":"ok"}"#, false));
        assert_eq!("已同步收藏", added["text"]);
        assert!(added["error"].is_null());
        let removed = parse(favorite_result(r#"{"code":0}"#, true));
        assert_eq!("已移除", removed["text"]);
        assert!(removed["error"].is_null());
        let expired = parse(favorite_result(r#"{"code":-99}"#, false));
        assert!(expired["text"].is_null());
        assert_eq!("TOKEN_EXPIRED", expired["error"]);
        let server = parse(favorite_result(r#"{"code":-1,"msg":"设备不存在"}"#, true));
        assert!(server["text"].is_null());
        assert_eq!("设备不存在", server["error"]);
        let fallback = parse(favorite_result(r#"{"code":-1,"msg":""}"#, false));
        assert_eq!("code=-1", fallback["error"]);
        let malformed = parse(favorite_result("not-json", false));
        assert_eq!("code=-999", malformed["error"]);
    }
}
