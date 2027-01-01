//! Local water-usage ledger: dedup, revocation of old miscounts, bill delta
//! accounting and day/month/year UI aggregation.
//!
//! Migrated from `UsageHistoryLedger` in `ui/UsageHistoryStore.kt`. The local
//! timezone day key is supplied by Kotlin through a JNI callback so dates
//! match the Android device calendar exactly.

use crate::water_consumption::{is_consumption, normalize_epoch_millis, read_spent_score};
use crate::water_estimate::{format_half_up, water_text};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

const BILL_PREFIX: &str = "bill:id:";

#[derive(Clone, Debug)]
struct BillEntry {
    day: String,
    amount: i64,
    is_total: bool,
}

#[derive(Clone, Debug, Default)]
struct Ledger {
    seen: Vec<String>,
    days: Vec<(String, i64)>,
    local_through: i64,
    bills: Vec<(String, BillEntry)>,
}

fn value_to_i64(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        Value::Bool(b) => Some(i64::from(*b)),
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

fn opt_bool(obj: &Map<String, Value>, key: &str) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// Lower-case hex SHA-256, matching Kotlin `fingerprint`.
pub fn fingerprint(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

impl Ledger {
    fn from_json(json_text: &str) -> Result<Self, String> {
        if json_text.trim().is_empty() {
            return Ok(Self::default());
        }
        let value: Value = serde_json::from_str(json_text).map_err(|e| e.to_string())?;
        let Some(root) = value.as_object() else {
            return Ok(Self::default());
        };
        let mut ledger = Self::default();
        if let Some(Value::Array(items)) = root.get("seen") {
            for item in items {
                let text = match item {
                    Value::String(s) => s.clone(),
                    Value::Null => continue,
                    other => other.to_string(),
                };
                if !text.trim().is_empty() && !ledger.seen.contains(&text) {
                    ledger.seen.push(text);
                }
            }
        }
        if let Some(Value::Object(days)) = root.get("days") {
            for (day, total) in days {
                let value = total.as_i64().unwrap_or(0);
                if value >= 0 {
                    ledger.days.push((day.clone(), value));
                }
            }
        }
        ledger.local_through = root.get("localThrough").and_then(value_to_i64).unwrap_or(0);
        if let Some(Value::Object(bills)) = root.get("bills") {
            for (key, entry) in bills {
                let Some(entry) = entry.as_object() else { continue };
                ledger.bills.push((
                    key.clone(),
                    BillEntry {
                        day: opt_string(entry, "day", ""),
                        amount: opt_int(entry, "amount", 0),
                        is_total: opt_bool(entry, "total"),
                    },
                ));
            }
        }
        Ok(ledger)
    }

    fn to_value(&self) -> Value {
        let mut days = Map::new();
        for (day, total) in &self.days {
            days.insert(day.clone(), json!(total));
        }
        let mut bills = Map::new();
        for (key, entry) in &self.bills {
            bills.insert(
                key.clone(),
                json!({ "day": entry.day, "amount": entry.amount, "total": entry.is_total }),
            );
        }
        json!({
            "seen": self.seen,
            "days": days,
            "localThrough": self.local_through,
            "bills": bills,
        })
    }

    #[cfg(test)]
    fn to_json(&self) -> String {
        self.to_value().to_string()
    }

    fn day_get(&self, day: &str) -> i64 {
        self.days
            .iter()
            .find(|(existing, _)| existing == day)
            .map(|(_, total)| *total)
            .unwrap_or(0)
    }

    fn day_add(&mut self, day: &str, delta: i64) {
        if let Some(entry) = self.days.iter_mut().find(|(existing, _)| existing == day) {
            entry.1 += delta;
        } else {
            self.days.push((day.to_string(), delta));
        }
    }

    fn seen_remove(&mut self, key: &str) -> bool {
        if let Some(index) = self.seen.iter().position(|existing| existing == key) {
            self.seen.remove(index);
            true
        } else {
            false
        }
    }

    fn record(
        &mut self,
        history_key: &str,
        occurred_at: i64,
        amount: i64,
        day_key: &mut dyn FnMut(i64) -> String,
    ) -> bool {
        let key = fingerprint(history_key);
        if self.seen.contains(&key) {
            return false;
        }
        self.seen.push(key);
        let day = day_key(occurred_at);
        self.day_add(&day, amount);
        true
    }

    fn record_bill(
        &mut self,
        bill_key: &str,
        occurred_at: i64,
        amount: i64,
        is_total: bool,
        day_key: &mut dyn FnMut(i64) -> String,
    ) -> bool {
        let key = fingerprint(bill_key);
        if let Some(index) = self.bills.iter().position(|(existing, _)| *existing == key) {
            let existing = self.bills[index].1.clone();
            if amount <= existing.amount && (existing.is_total || !is_total) {
                return false;
            }
            let grow = (amount - existing.amount).max(0);
            self.day_add(&existing.day, grow);
            self.bills[index].1 = BillEntry {
                day: existing.day,
                amount: existing.amount + grow,
                is_total: existing.is_total || is_total,
            };
            return true;
        }
        let day = day_key(occurred_at);
        if !self.seen_remove(&key) {
            self.day_add(&day, amount);
        }
        self.bills.push((key, BillEntry { day, amount, is_total }));
        true
    }
}

fn record_identity(record: &Map<String, Value>) -> String {
    for key in ["id", "sid", "serialNo", "orderId", "bizId"] {
        let text = match record.get(key) {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
        };
        if !text.trim().is_empty() {
            return text;
        }
    }
    serde_json::to_string(record).unwrap_or_default()
}

fn result_json(ledger: &Ledger, changed: bool) -> String {
    json!({ "changed": changed, "state": ledger.to_value() }).to_string()
}

fn merge_into(
    ledger: &mut Ledger,
    score_json: &str,
    day_key: &mut dyn FnMut(i64) -> String,
) -> bool {
    if score_json.trim().is_empty() {
        return false;
    }
    let Ok(root) = serde_json::from_str::<Value>(score_json) else {
        return false;
    };
    let Some(root) = root.as_object() else {
        return false;
    };
    if opt_int(root, "code", -999) != 0 {
        return false;
    }
    let Some(records) = root.get("data").and_then(Value::as_array) else {
        return false;
    };
    let mut changed = false;
    for item in records {
        let Some(record) = item.as_object() else { continue };
        let data = record.get("data").and_then(Value::as_object);
        let amount = read_spent_score(record, data);
        if amount <= 0 {
            continue;
        }
        let time = normalize_epoch_millis(opt_int(record, "ctime", 0));
        if !is_consumption(record, data) {
            // 只撤销旧版本确实累计过的同一条流水，不清空窗口外的历史。
            let identity = record_identity(record);
            if ledger.seen_remove(&fingerprint(&identity)) {
                let day = day_key(time);
                ledger.day_add(&day, -amount);
                changed = true;
            }
            continue;
        }
        let bill_id = data
            .map(|d| opt_string(d, "sn", ""))
            .unwrap_or_default()
            .trim()
            .to_string();
        if !bill_id.is_empty() {
            // 旧版本按流水自身 id 累计过的，撤掉后改挂到账单名下，才能和账单来源去重。
            let identity = record_identity(record);
            if ledger.seen_remove(&fingerprint(&identity)) {
                let day = day_key(time);
                ledger.day_add(&day, -amount);
                changed = true;
            }
            if ledger.record_bill(
                &format!("{BILL_PREFIX}{bill_id}"),
                time,
                amount,
                false,
                day_key,
            ) {
                changed = true;
            }
            continue;
        }
        if time <= ledger.local_through {
            continue;
        }
        let identity = record_identity(record);
        if ledger.record(&identity, time, amount, day_key) {
            changed = true;
        }
    }
    changed
}

/// Mirrors `UsageHistoryLedger.merge`; returns `{changed, state}`.
pub fn merge(
    state_json: &str,
    score_json: &str,
    day_key: &mut dyn FnMut(i64) -> String,
) -> Result<String, String> {
    let mut ledger = Ledger::from_json(state_json)?;
    let changed = merge_into(&mut ledger, score_json, day_key);
    Ok(result_json(&ledger, changed))
}

/// Mirrors `UsageHistoryLedger.recordLocal`; returns `{changed, state}`.
pub fn record_local(
    state_json: &str,
    history_key: &str,
    time: i64,
    amount: i64,
    day_key: &mut dyn FnMut(i64) -> String,
) -> Result<String, String> {
    let mut ledger = Ledger::from_json(state_json)?;
    let occurred_at = normalize_epoch_millis(time);
    let changed = if history_key.trim().is_empty() || occurred_at <= 0 || amount <= 0 {
        false
    } else {
        let boundary_changed = occurred_at > ledger.local_through;
        if boundary_changed {
            ledger.local_through = occurred_at;
        }
        let recorded = if history_key.starts_with(BILL_PREFIX) {
            ledger.record_bill(history_key, occurred_at, amount, true, day_key)
        } else {
            ledger.record(history_key, occurred_at, amount, day_key)
        };
        recorded || boundary_changed
    };
    Ok(result_json(&ledger, changed))
}

/// Mirrors `UsageHistoryLedger.hasBillTotal`.
pub fn has_bill_total(state_json: &str, bill_key: &str) -> Result<bool, String> {
    let ledger = Ledger::from_json(state_json)?;
    let key = fingerprint(bill_key);
    Ok(ledger
        .bills
        .iter()
        .find(|(existing, _)| *existing == key)
        .map(|(_, entry)| entry.is_total)
        .unwrap_or(false))
}

/// Mirrors `UsageHistoryLedger.markBillWithoutCharge`; returns `{changed, state}`.
pub fn mark_bill_without_charge(state_json: &str, bill_key: &str) -> Result<String, String> {
    let mut ledger = Ledger::from_json(state_json)?;
    let key = fingerprint(bill_key);
    let changed = if let Some(index) = ledger.bills.iter().position(|(existing, _)| *existing == key)
    {
        if ledger.bills[index].1.is_total {
            false
        } else {
            ledger.bills[index].1.is_total = true;
            true
        }
    } else {
        ledger.bills.push((
            key,
            BillEntry {
                day: String::new(),
                amount: 0,
                is_total: true,
            },
        ));
        true
    };
    Ok(result_json(&ledger, changed))
}

fn money_text(score: i64) -> String {
    format!("¥{}", format_half_up(score as f64 / 1000.0, 2))
}

/// Mirrors `UsageHistoryLedger.toUiState`: returns `{hasData, showWaterEstimate, ...texts}`.
pub fn to_ui_state(
    state_json: &str,
    today_key: &str,
    month_prefix: &str,
    year_prefix: &str,
    visible: bool,
    volume_ml: f64,
    amount_yuan: f64,
) -> Result<String, String> {
    let ledger = Ledger::from_json(state_json)?;
    if ledger.days.is_empty() {
        return Ok(json!({ "hasData": false, "showWaterEstimate": visible }).to_string());
    }
    let today = ledger.day_get(today_key);
    let month: i64 = ledger
        .days
        .iter()
        .filter(|(day, _)| day.starts_with(month_prefix))
        .map(|(_, total)| *total)
        .sum();
    let year: i64 = ledger
        .days
        .iter()
        .filter(|(day, _)| day.starts_with(year_prefix))
        .map(|(_, total)| *total)
        .sum();
    let result = json!({
        "hasData": true,
        "todayCostText": money_text(today),
        "monthCostText": money_text(month),
        "yearCostText": money_text(year),
        "todayWaterText": water_text(today as i32, volume_ml, amount_yuan),
        "monthWaterText": water_text(month as i32, volume_ml, amount_yuan),
        "yearWaterText": water_text(year as i32, volume_ml, amount_yuan),
        "showWaterEstimate": visible,
    });
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn civil_from_days(z: i64) -> (i64, i64, i64) {
        let z = z + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = (z - era * 146097) as i64;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (if m <= 2 { y + 1 } else { y }, m, d)
    }

    fn utc_day_key(ms: i64) -> String {
        let days = ms.div_euclid(86_400_000);
        let (y, m, d) = civil_from_days(days);
        format!("{y:04}-{m:02}-{d:02}")
    }

    fn response(time: i64, spend: i64, id: &str) -> String {
        json!({
            "code": 0,
            "data": [{
                "id": id,
                "ctime": time,
                "type": 107,
                "data": {"spend": spend}
            }]
        })
        .to_string()
    }

    const NOW: i64 = 1_784_116_800_000; // 2026-07-15T12:00:00Z
    const LAST_MONTH: i64 = 1_781_524_800_000; // 2026-06-15T12:00:00Z

    fn merge(state: &str, score_json: &str) -> (String, bool) {
        let out: Value =
            serde_json::from_str(&super::merge(state, score_json, &mut utc_day_key).unwrap())
                .unwrap();
        (out["state"].to_string(), out["changed"].as_bool().unwrap())
    }

    fn record_local(state: &str, key: &str, time: i64, amount: i64) -> (String, bool) {
        let out: Value = serde_json::from_str(
            &super::record_local(state, key, time, amount, &mut utc_day_key).unwrap(),
        )
        .unwrap();
        (out["state"].to_string(), out["changed"].as_bool().unwrap())
    }

    fn ui_state(state: &str, now: i64) -> Value {
        let today_key = utc_day_key(now);
        let month_prefix: String = today_key[..7].to_string();
        let year_prefix: String = today_key[..4].to_string();
        serde_json::from_str(
            &to_ui_state(state, &today_key, &month_prefix, &year_prefix, true, 500.0, 0.16).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn repeated_sync_does_not_double_count() {
        let json = response(NOW, 160, "order-1");
        let state = "{}".to_string();
        let (state, changed) = merge(&state, &json);
        assert!(changed);
        let (state, changed) = merge(&state, &json);
        assert!(!changed);
        assert_eq!("¥0.16", ui_state(&state, NOW)["todayCostText"]);
    }

    #[test]
    fn history_is_retained_when_server_window_shrinks() {
        let mut state = "{}".to_string();
        state = merge(&state, &response(LAST_MONTH, 320, "old-order")).0;
        state = merge(&state, &response(NOW, 160, "new-order")).0;
        let restored = Ledger::from_json(&state).unwrap().to_json();
        let ui = ui_state(&restored, NOW);
        assert_eq!("¥0.16", ui["monthCostText"]);
        assert_eq!("¥0.48", ui["yearCostText"]);
    }

    #[test]
    fn nested_spend_is_not_hidden_by_top_level_zero_score() {
        let json = json!({
            "code": 0,
            "data": [{
                "id": "nested-spend", "type": 107, "ctime": NOW, "score": 0,
                "data": {"spend": 160}
            }]
        })
        .to_string();
        let (state, changed) = merge("{}", &json);
        assert!(changed);
        let ui = ui_state(&state, NOW);
        assert_eq!("¥0.16", ui["todayCostText"]);
        assert_eq!("500 ml", ui["todayWaterText"]);
    }

    #[test]
    fn seconds_timestamp_counts_for_today() {
        let (state, changed) = merge("{}", &response(NOW / 1000, 160, "seconds-order"));
        assert!(changed);
        assert_eq!("¥0.16", ui_state(&state, NOW)["todayCostText"]);
    }

    #[test]
    fn local_bill_blocks_old_score_record_from_double_counting() {
        let (state, changed) = record_local("{}", "bill:id:shared-order", NOW, 160);
        assert!(changed);
        let restored = Ledger::from_json(&state).unwrap().to_json();
        let (restored, changed) = merge(&restored, &response(NOW, 160, "different-score-record"));
        assert!(!changed);
        let (restored, changed) = merge(&restored, &response(NOW + 1000, 160, "future-score-record"));
        assert!(changed);
        assert_eq!("¥0.32", ui_state(&restored, NOW)["todayCostText"]);
    }

    #[test]
    fn exchange_and_lottery_are_revoked_once_and_not_counted() {
        let json = json!({
            "code": 0,
            "data": [
                {"id": "water", "type": 107, "ctime": NOW, "data": {"spend": 180}},
                {"id": "exchange", "type": 105, "ctime": NOW, "data": {"spend": 100}},
                {"id": "lottery", "type": 106, "ctime": NOW, "data": {"spend": 50}}
            ]
        })
        .to_string();
        let (fresh, _) = merge("{}", &json);
        assert_eq!("¥0.18", ui_state(&fresh, NOW)["todayCostText"]);
        let mut old = "{}".to_string();
        old = record_local(&old, "water", NOW, 180).0;
        old = record_local(&old, "exchange", NOW, 100).0;
        old = record_local(&old, "lottery", NOW, 50).0;
        let restored = Ledger::from_json(&old).unwrap().to_json();
        let (restored, changed) = merge(&restored, &json);
        assert!(changed);
        assert_eq!("¥0.18", ui_state(&restored, NOW)["todayCostText"]);
        let again = Ledger::from_json(&restored).unwrap().to_json();
        let (again, changed) = merge(&again, &json);
        assert!(!changed);
        assert_eq!("¥0.18", ui_state(&again, NOW)["todayCostText"]);
    }

    #[test]
    fn bill_total_and_score_record_only_count_once() {
        let points = json!({
            "code": 0,
            "data": [{
                "id": "score-1", "type": 107, "ctime": NOW,
                "data": {"spend": 60, "sn": "bill-1"}
            }]
        })
        .to_string();
        let mut first = "{}".to_string();
        first = merge(&first, &points).0;
        first = record_local(&first, "bill:id:bill-1", NOW, 160).0;
        let (first, changed) = merge(&first, &points);
        assert!(!changed);
        assert_eq!("¥0.16", ui_state(&first, NOW)["todayCostText"]);

        let mut second = "{}".to_string();
        second = record_local(&second, "bill:id:bill-1", NOW, 160).0;
        let (second, changed) = merge(&second, &points);
        assert!(!changed);
        let restored = Ledger::from_json(&second).unwrap().to_json();
        assert_eq!("¥0.16", ui_state(&restored, NOW)["todayCostText"]);
        assert!(has_bill_total(&restored, "bill:id:bill-1").unwrap());
    }

    #[test]
    fn legacy_score_record_moved_to_bill_name_does_not_double_count() {
        let mut old = "{}".to_string();
        old = merge(&old, &response(NOW, 60, "score-1")).0;
        let with_sn = json!({
            "code": 0,
            "data": [{
                "id": "score-1", "type": 107, "ctime": NOW,
                "data": {"spend": 60, "sn": "bill-1"}
            }]
        })
        .to_string();
        let mut upgraded = Ledger::from_json(&old).unwrap().to_json();
        upgraded = merge(&upgraded, &with_sn).0;
        upgraded = record_local(&upgraded, "bill:id:bill-1", NOW, 160).0;
        assert_eq!("¥0.16", ui_state(&upgraded, NOW)["todayCostText"]);
    }

    #[test]
    fn zero_amount_bill_is_only_registered() {
        let state = "{}".to_string();
        let out: Value = serde_json::from_str(
            &mark_bill_without_charge(&state, "bill:id:empty").unwrap(),
        )
        .unwrap();
        assert!(out["changed"].as_bool().unwrap());
        let saved = out["state"].to_string();
        let out: Value = serde_json::from_str(
            &mark_bill_without_charge(&saved, "bill:id:empty").unwrap(),
        )
        .unwrap();
        assert!(!out["changed"].as_bool().unwrap());
        let restored = Ledger::from_json(&saved).unwrap().to_json();
        assert!(has_bill_total(&restored, "bill:id:empty").unwrap());
        let ui = ui_state(&saved, NOW);
        assert_eq!(false, ui["hasData"].as_bool().unwrap());
        assert!(ui.get("todayCostText").is_none());
    }
}
