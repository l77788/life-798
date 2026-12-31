//! Water bill / score-ledger consumption parsing.
//!
//! Migrated from `WaterConsumptionParser.kt` (`WaterBillParser`,
//! `WaterConsumptionParser` and `WaterRecordFields`).

use serde_json::{json, Map, Value};
use std::collections::HashSet;

const MIN_I32: i64 = i32::MIN as i64;
const DEVICE_KEYS: [&str; 3] = ["did", "deviceId", "device_id"];
const RECORD_ID_KEYS: [&str; 6] = ["id", "billId", "bill_id", "orderId", "order_id", "serialNo"];
const AMOUNT_KEYS: [&str; 8] = [
    "spend",
    "score",
    "changeScore",
    "change_score",
    "amount",
    "value",
    "num",
    "points",
];

#[derive(Clone, Debug)]
struct WaterConsumption {
    spent_score: i64,
    occurred_at: i64,
    payment_yuan: Option<f64>,
    history_key: String,
}

impl WaterConsumption {
    fn to_json(&self) -> String {
        json!({
            "spentScore": self.spent_score,
            "occurredAt": self.occurred_at,
            "paymentYuan": self.payment_yuan,
            "historyKey": self.history_key,
        })
        .to_string()
    }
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

fn opt_long(obj: &Map<String, Value>, key: &str, default: i64) -> i64 {
    obj.get(key).and_then(value_to_i64).unwrap_or(default)
}

fn opt_double(obj: &Map<String, Value>, key: &str, default: f64) -> f64 {
    obj.get(key)
        .and_then(|value| match value {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        })
        .unwrap_or(default)
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn parse_root(json_text: &str) -> Option<Map<String, Value>> {
    if json_text.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(obj)) => Some(obj),
        _ => None,
    }
}

fn read_records(root: &Map<String, Value>) -> Option<Vec<Value>> {
    if let Some(Value::Array(items)) = root.get("data") {
        return Some(items.clone());
    }
    let data = root.get("data")?.as_object()?;
    for key in ["records", "items", "list", "content"] {
        if let Some(Value::Array(items)) = data.get(key) {
            return Some(items.clone());
        }
    }
    None
}

fn record_key(prefix: &str, record: &Map<String, Value>, data: Option<&Map<String, Value>>) -> String {
    for key in RECORD_ID_KEYS {
        let value = opt_string(record, key, "");
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return format!("{prefix}:id:{trimmed}");
        }
    }
    if let Some(data) = data {
        for key in RECORD_ID_KEYS {
            let value = opt_string(data, key, "");
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return format!("{prefix}:id:{trimmed}");
            }
        }
    }
    let ad_id = data.map(|d| opt_string(d, "adId", "")).unwrap_or_default();
    let did = data.map(|d| opt_string(d, "did", "")).unwrap_or_default();
    [
        prefix.to_string(),
        opt_long(record, "ctime", 0).to_string(),
        opt_int(record, "type", MIN_I32).to_string(),
        opt_string(record, "owner", ""),
        opt_string(record, "msg", ""),
        ad_id,
        did,
    ]
    .join("|")
}

fn read_device_id(record: &Map<String, Value>, data: Option<&Map<String, Value>>) -> Option<String> {
    for key in DEVICE_KEYS {
        let value = opt_string(record, key, "");
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(data) = data {
        for key in DEVICE_KEYS {
            let value = opt_string(data, key, "");
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub(crate) fn normalize_epoch_millis(value: i64) -> i64 {
    if value <= 0 {
        0
    } else if value < 10_000_000_000 {
        value * 1000
    } else {
        value
    }
}

pub fn is_supported_payment_type(payment_type: i64) -> bool {
    matches!(
        payment_type,
        11 | 12 | 13 | 21 | 22 | 23 | 24 | 31 | 41 | 43 | 51 | 52 | 91 | 92 | 93
    )
}

fn is_water_bill_record(record: &Map<String, Value>) -> bool {
    let record_type = opt_int(record, "type", MIN_I32);
    if !is_supported_payment_type(record_type) {
        return false;
    }
    if record.contains_key("cata") {
        opt_int(record, "cata", 0) == 6
    } else {
        record_type == 91
    }
}

pub fn is_water_bill_record_json(record_json: &str) -> bool {
    parse_root(record_json)
        .map(|record| is_water_bill_record(&record))
        .unwrap_or(false)
}

fn parse_excluded(excluded_json: &str) -> HashSet<String> {
    if excluded_json.trim().is_empty() {
        return HashSet::new();
    }
    serde_json::from_str::<Vec<String>>(excluded_json)
        .map(|items| items.into_iter().collect())
        .unwrap_or_default()
}

fn settled_occurred_at(
    record: &Map<String, Value>,
    since_millis: i64,
    expected_device_id: &str,
    excluded_record_keys: &HashSet<String>,
) -> Option<i64> {
    if !is_water_bill_record(record) {
        return None;
    }
    if opt_int(record, "status", MIN_I32) != 3 {
        return None;
    }
    let data = record.get("data").and_then(Value::as_object);
    if excluded_record_keys.contains(&record_key("bill", record, data)) {
        return None;
    }
    let updated_at = normalize_epoch_millis(opt_long(record, "utime", 0));
    let created_at = normalize_epoch_millis(opt_long(record, "ctime", 0));
    let occurred_at = if updated_at > 0 { updated_at } else { created_at };
    if occurred_at < since_millis {
        return None;
    }
    let explicit_device_id = read_device_id(record, data);
    if !expected_device_id.trim().is_empty() {
        if let Some(explicit) = explicit_device_id {
            if explicit != expected_device_id {
                return None;
            }
        }
    }
    Some(occurred_at)
}

pub fn bill_record_keys(json_text: &str) -> String {
    let Some(root) = parse_root(json_text) else {
        return "[]".to_string();
    };
    if opt_int(&root, "code", -999) != 0 {
        return "[]".to_string();
    }
    let Some(records) = read_records(&root) else {
        return "[]".to_string();
    };
    let mut keys: Vec<String> = Vec::new();
    for item in records {
        let Some(record) = item.as_object() else { continue };
        if is_water_bill_record(record) {
            let data = record.get("data").and_then(Value::as_object);
            let key = record_key("bill", record, data);
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }
    serde_json::to_string(&keys).unwrap_or_else(|_| "[]".to_string())
}

fn latest_since_bill_values(
    json_text: &str,
    since_millis: i64,
    expected_device_id: &str,
    excluded_record_keys: &HashSet<String>,
    include_zero: bool,
) -> Option<WaterConsumption> {
    let root = parse_root(json_text)?;
    if opt_int(&root, "code", -999) != 0 {
        return None;
    }
    let records = read_records(&root)?;
    let mut latest: Option<WaterConsumption> = None;
    for item in records {
        let Some(record) = item.as_object() else { continue };
        let Some(occurred_at) =
            settled_occurred_at(record, since_millis, expected_device_id, excluded_record_keys)
        else {
            continue;
        };
        let data = record.get("data").and_then(Value::as_object);
        let promo_is_points = record
            .get("promo")
            .and_then(Value::as_object)
            .map(|promo| opt_int(promo, "type", 0) == 4)
            .unwrap_or(false);
        let discount = if promo_is_points {
            opt_double(record, "discount", f64::NAN)
        } else {
            0.0
        };
        let payment = opt_double(record, "payment", f64::NAN);
        let total = payment + discount;
        if !total.is_finite()
            || payment < 0.0
            || discount < 0.0
            || total < 0.0
            || (!include_zero && total == 0.0)
        {
            continue;
        }
        if latest
            .as_ref()
            .map(|current| occurred_at > current.occurred_at)
            .unwrap_or(true)
        {
            latest = Some(WaterConsumption {
                spent_score: 0,
                occurred_at,
                payment_yuan: Some(total),
                history_key: record_key("bill", record, data),
            });
        }
    }
    latest
}

pub fn bill_latest_since(
    json_text: &str,
    since_millis: i64,
    expected_device_id: &str,
    excluded_keys_json: &str,
    include_zero: bool,
) -> Option<String> {
    let excluded = parse_excluded(excluded_keys_json);
    latest_since_bill_values(json_text, since_millis, expected_device_id, &excluded, include_zero)
        .map(|value| value.to_json())
}

pub fn bill_from_view_full(
    json_text: &str,
    bill_id: &str,
    since_millis: i64,
    expected_device_id: &str,
    include_zero: bool,
) -> Option<String> {
    let root = parse_root(json_text)?;
    if opt_int(&root, "code", -999) != 0 {
        return None;
    }
    let bill = root
        .get("data")?
        .as_object()?
        .get("bill")?
        .as_object()?;
    if opt_string(bill, "id", "") != bill_id {
        return None;
    }
    let wrapped = json!({ "code": 0, "data": [Value::Object(bill.clone())] });
    latest_since_bill_values(
        &wrapped.to_string(),
        since_millis,
        expected_device_id,
        &HashSet::new(),
        include_zero,
    )
    .map(|value| value.to_json())
}

pub fn bill_settled_id_since(
    json_text: &str,
    since_millis: i64,
    expected_device_id: &str,
    excluded_keys_json: &str,
) -> Option<String> {
    let root = parse_root(json_text)?;
    if opt_int(&root, "code", -999) != 0 {
        return None;
    }
    let records = read_records(&root)?;
    let excluded = parse_excluded(excluded_keys_json);
    for item in records {
        let Some(record) = item.as_object() else { continue };
        if settled_occurred_at(record, since_millis, expected_device_id, &excluded).is_some() {
            return Some(opt_string(record, "id", "").trim().to_string());
        }
    }
    None
}

pub(crate) fn is_consumption(record: &Map<String, Value>, data: Option<&Map<String, Value>>) -> bool {
    let default_type = data.map(|d| opt_int(d, "type", MIN_I32)).unwrap_or(MIN_I32);
    opt_int(record, "type", default_type) == 107
}

fn read_non_zero(obj: Option<&Map<String, Value>>, key: &str) -> Option<i64> {
    let obj = obj?;
    let value = obj.get(key)?;
    if value.is_null() {
        return None;
    }
    let parsed = value_to_i64(value).unwrap_or(0);
    if parsed != 0 {
        Some(parsed)
    } else {
        None
    }
}

pub(crate) fn read_spent_score(record: &Map<String, Value>, data: Option<&Map<String, Value>>) -> i64 {
    if let Some(value) = read_non_zero(data, "spend") {
        return value.abs();
    }
    if let Some(value) = read_non_zero(Some(record), "spend") {
        return value.abs();
    }
    if !is_consumption(record, data) {
        return 0;
    }
    for key in AMOUNT_KEYS {
        if key == "spend" {
            continue;
        }
        if let Some(value) = read_non_zero(Some(record), key) {
            return value.abs();
        }
    }
    if let Some(data) = data {
        for key in AMOUNT_KEYS {
            if key == "spend" {
                continue;
            }
            if let Some(value) = read_non_zero(Some(data), key) {
                return value.abs();
            }
        }
    }
    0
}

pub fn score_record_keys(json_text: &str) -> String {
    let Some(root) = parse_root(json_text) else {
        return "[]".to_string();
    };
    if opt_int(&root, "code", -999) != 0 {
        return "[]".to_string();
    }
    let Some(records) = read_records(&root) else {
        return "[]".to_string();
    };
    let mut keys: Vec<String> = Vec::new();
    for item in records {
        let Some(record) = item.as_object() else { continue };
        let data = record.get("data").and_then(Value::as_object);
        if is_consumption(record, data) {
            let key = record_key("score", record, data);
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }
    serde_json::to_string(&keys).unwrap_or_else(|_| "[]".to_string())
}

pub fn score_latest_since(
    json_text: &str,
    since_millis: i64,
    expected_device_id: &str,
    excluded_keys_json: &str,
) -> Option<String> {
    let root = parse_root(json_text)?;
    if opt_int(&root, "code", -999) != 0 {
        return None;
    }
    let records = read_records(&root)?;
    let excluded = parse_excluded(excluded_keys_json);
    let mut latest: Option<WaterConsumption> = None;
    for item in records {
        let Some(record) = item.as_object() else { continue };
        let data = record.get("data").and_then(Value::as_object);
        let occurred_at = normalize_epoch_millis(opt_long(record, "ctime", 0));
        if occurred_at < since_millis {
            continue;
        }
        let history_key = record_key("score", record, data);
        if excluded.contains(&history_key) {
            continue;
        }
        let explicit_device_id = read_device_id(record, data);
        if !expected_device_id.trim().is_empty() {
            if let Some(explicit) = explicit_device_id {
                if explicit != expected_device_id {
                    continue;
                }
            }
        }
        let amount = read_spent_score(record, data);
        if amount <= 0 || !is_consumption(record, data) {
            continue;
        }
        if latest
            .as_ref()
            .map(|current| occurred_at > current.occurred_at)
            .unwrap_or(true)
        {
            latest = Some(WaterConsumption {
                spent_score: amount,
                occurred_at,
                payment_yuan: None,
                history_key,
            });
        }
    }
    latest.map(|value| value.to_json())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn bill_json(since: i64, payment: f64) -> String {
        json!({
            "code": 0,
            "data": [{
                "id": "bill-1", "type": 91, "status": 3,
                "ctime": since, "utime": since + 13_000, "payment": payment,
            }]
        })
        .to_string()
    }

    #[test]
    fn zero_payment_bill_is_settlement_but_not_consumption() {
        let since = 1_788_327_983_000i64;
        let json = bill_json(since, 0.0);
        assert_eq!(None, bill_latest_since(&json, since, "", "[]", false));
        assert_eq!(
            Some("bill-1".to_string()),
            bill_settled_id_since(&json, since, "", "[]")
        );
        let parsed: Value =
            serde_json::from_str(&bill_latest_since(&json, since, "", "[]", true).unwrap()).unwrap();
        assert_eq!(0.0, parsed["paymentYuan"].as_f64().unwrap());
    }

    #[test]
    fn point_discount_counts_toward_total_only_for_promo_type_four() {
        let since = 1_788_327_983_000i64;
        let mut root: Value = serde_json::from_str(&bill_json(since, 0.0)).unwrap();
        root["data"][0]["promo"] = json!({"type": 4});
        root["data"][0]["discount"] = json!(0.16);
        let parsed: Value =
            serde_json::from_str(&bill_latest_since(&root.to_string(), since, "", "[]", false).unwrap())
                .unwrap();
        assert!((parsed["paymentYuan"].as_f64().unwrap() - 0.16).abs() < 1e-9);
        root["data"][0]["promo"] = json!({"type": 1});
        assert_eq!(None, bill_latest_since(&root.to_string(), since, "", "[]", false));
    }

    #[test]
    fn third_party_requires_cata_six_and_wallet_tolerates_missing_cata() {
        let since = 1_788_327_983_000i64;
        let mut root: Value = serde_json::from_str(&bill_json(since, 0.13)).unwrap();
        root["data"][0]["type"] = json!(21);
        assert!(!is_water_bill_record_json(&root["data"][0].to_string()));
        root["data"][0]["cata"] = json!(6);
        assert!(is_water_bill_record_json(&root["data"][0].to_string()));
        let parsed: Value =
            serde_json::from_str(&bill_latest_since(&root.to_string(), since, "", "[]", false).unwrap())
                .unwrap();
        assert!((parsed["paymentYuan"].as_f64().unwrap() - 0.13).abs() < 1e-9);
        assert!(bill_record_keys(&root.to_string()).contains("bill:id:bill-1"));
    }

    #[test]
    fn score_parser_matches_device_and_prefers_nested_spend() {
        let json = json!({
            "code": 0,
            "data": [
                {"ctime": 1_800_000_001_000i64, "type": 107, "spend": 80,
                 "data": {"did": "other-device"}},
                {"ctime": 1_800_000_002_000i64, "type": 107, "spend": 160,
                 "data": {"did": "selected-device"}}
            ]
        })
        .to_string();
        let parsed: Value = serde_json::from_str(
            &score_latest_since(&json, 1_800_000_000_000, "selected-device", "[]").unwrap(),
        )
        .unwrap();
        assert_eq!(160, parsed["spentScore"]);
        let nested = json!({
            "code": 0,
            "data": [{"id": "score-water", "type": 107, "ctime": 1_800_000_001_000i64,
                      "score": 0, "data": {"spend": 160}}]
        })
        .to_string();
        let parsed: Value = serde_json::from_str(
            &score_latest_since(&nested, 1_800_000_000_000, "", "[]").unwrap(),
        )
        .unwrap();
        assert_eq!(160, parsed["spentScore"]);
    }

    #[test]
    fn baseline_key_keeps_old_pending_bill_excluded_after_completion() {
        let mut pending = json!({
            "id": "same-order", "type": 91, "ctime": 1_800_000_001_000i64,
            "status": 2, "payment": 0.16
        });
        let before = json!({"code": 0, "data": [pending.clone()]}).to_string();
        let baseline = bill_record_keys(&before);
        assert!(baseline.contains("bill:id:same-order"));
        pending["status"] = json!(3);
        pending["utime"] = json!(1_800_000_010_000i64);
        let after = json!({"code": 0, "data": [pending]}).to_string();
        assert_eq!(
            None,
            bill_latest_since(&after, 1_800_000_000_000, "", &baseline, false)
        );
    }

    #[test]
    fn view_full_matches_id_and_requires_explicit_zero() {
        let since = 1_788_327_983_000i64;
        let bill = json!({
            "id": "bill-1", "type": 91, "status": 3,
            "ctime": since, "utime": since + 1_000, "payment": 0.0
        });
        let view = json!({"code": 0, "data": {"bill": bill}}).to_string();
        assert_eq!(None, bill_from_view_full(&view, "bill-1", since, "", false));
        assert!(bill_from_view_full(&view, "bill-1", since, "", true).is_some());
        assert_eq!(None, bill_from_view_full(&view, "other", since, "", true));
    }
}
