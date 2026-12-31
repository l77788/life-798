//! Pure request helpers for `IlifeApi`.
//!
//! Covers request body construction, retry eligibility and clock-offset
//! plausibility; HTTP I/O and thread orchestration stay in Java.

use serde_json::json;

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
}

