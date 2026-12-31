//! Water-bill history list and payment breakdown parsing.
//!
//! Migrated from `WaterBillLogParser` in `ui/WaterBillLogs.kt`. The
//! `MM-dd HH:mm` time text is preformatted by Kotlin so the device timezone
//! and format stay identical.

use crate::water_consumption::is_supported_payment_type;
use crate::water_estimate::format_half_up;
use serde_json::{json, Map, Value};

const MIN_I32: i64 = i32::MIN as i64;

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

fn parse_object(json_text: &str) -> Option<Map<String, Value>> {
    if json_text.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(obj)) => Some(obj),
        _ => None,
    }
}

fn normalize_millis(value: i64) -> i64 {
    if (1..10_000_000_000).contains(&value) {
        value * 1000
    } else {
        value
    }
}

fn occurred_at(bill: &Map<String, Value>) -> i64 {
    let updated = normalize_millis(opt_long(bill, "utime", 0));
    if updated > 0 {
        updated
    } else {
        normalize_millis(opt_long(bill, "ctime", 0))
    }
}

fn is_settled_water_bill(bill: &Map<String, Value>) -> bool {
    is_supported_payment_type(opt_int(bill, "type", MIN_I32))
        && opt_int(bill, "cata", 0) == 6
        && opt_int(bill, "status", 0) == 3
}

fn mills(yuan: f64) -> i64 {
    if yuan.is_finite() {
        (yuan * 1000.0 + 0.5).floor() as i64
    } else {
        -1
    }
}

fn money(mills_value: i64) -> String {
    format!("¥{}", format_half_up(mills_value as f64 / 1000.0, 2))
}

fn cash_payment_label(bill_type: i64, has_gift: bool) -> &'static str {
    match bill_type {
        11 | 12 | 13 => "微信支付",
        21 | 22 | 23 | 24 => "支付宝支付",
        31 => "翼支付",
        41 | 43 => "云闪付支付",
        51 => "招商银行支付",
        52 => "农行支付",
        92 => "余额支付",
        93 => "一卡通支付",
        _ => {
            if has_gift {
                "其他金额支付"
            } else {
                "金额支付（渠道未标明）"
            }
        }
    }
}

/// Input JSON: `{"json": <bill list response string or null>, "timeTexts": [..]}`
pub fn list(input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let input = value.as_object().ok_or_else(|| "input must be an object".to_string())?;
    let bill_json = match input.get("json") {
        Some(Value::String(text)) => Some(text.as_str()),
        _ => None,
    };
    let Some(root) = bill_json.and_then(parse_object) else {
        return Err("接水记录获取失败，请下拉重试".to_string());
    };
    if opt_int(&root, "code", -1) != 0 {
        return Err("接水记录获取失败，请下拉重试".to_string());
    }
    let Some(records) = root.get("data").and_then(Value::as_array) else {
        return Err("接水记录格式异常，请稍后重试".to_string());
    };
    let time_texts: Vec<String> = input
        .get("timeTexts")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    struct Row {
        id: String,
        time_text: String,
        title: String,
        occurred: i64,
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut seen_ids: Vec<String> = Vec::new();
    for (index, item) in records.iter().enumerate() {
        let Some(bill) = item.as_object() else { continue };
        if !is_settled_water_bill(bill) {
            continue;
        }
        let id = opt_string(bill, "id", "");
        if id.trim().is_empty() || seen_ids.contains(&id) {
            continue;
        }
        seen_ids.push(id.clone());
        let title = bill
            .get("dev")
            .and_then(Value::as_object)
            .map(|dev| opt_string(dev, "name", ""))
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| "接水消费".to_string());
        rows.push(Row {
            id,
            time_text: time_texts.get(index).cloned().unwrap_or_default(),
            title,
            occurred: occurred_at(bill),
        });
    }
    rows.sort_by(|left, right| right.occurred.cmp(&left.occurred));
    let out: Vec<Value> = rows
        .into_iter()
        .map(|row| json!({ "id": row.id, "timeText": row.time_text, "title": row.title }))
        .collect();
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

/// Mirrors `WaterBillLogParser.payment`.
pub fn payment(json_text: &str, bill_id: &str) -> Result<String, String> {
    let root = parse_object(json_text).ok_or_else(|| "支付明细获取失败，请重试".to_string())?;
    if opt_int(&root, "code", -1) != 0 {
        return Err("支付明细获取失败，请重试".to_string());
    }
    let bill = root
        .get("data")
        .and_then(Value::as_object)
        .and_then(|data| data.get("bill"))
        .and_then(Value::as_object)
        .ok_or_else(|| "支付明细暂不可用，请重试".to_string())?;
    if opt_string(bill, "id", "") != bill_id || !is_settled_water_bill(bill) {
        return Err("支付明细暂不可用，请重试".to_string());
    }
    let payment = mills(opt_double(bill, "payment", 0.0));
    let gift = mills(
        bill.get("mk")
            .and_then(Value::as_object)
            .map(|mk| opt_double(mk, "olGift", 0.0))
            .unwrap_or(0.0),
    );
    let points = if bill
        .get("promo")
        .and_then(Value::as_object)
        .map(|promo| opt_int(promo, "type", 0) == 4)
        .unwrap_or(false)
    {
        mills(opt_double(bill, "discount", 0.0))
    } else {
        0
    };
    if payment < 0 || gift < 0 || points < 0 || gift > payment {
        return Err("支付明细金额异常，请稍后重试".to_string());
    }
    let mut parts: Vec<Value> = Vec::new();
    if gift > 0 {
        parts.push(json!({ "label": "钱包礼品金", "value": money(gift) }));
    }
    let cash = payment - gift;
    if cash > 0 {
        let label = cash_payment_label(opt_int(bill, "type", MIN_I32), gift > 0);
        parts.push(json!({ "label": label, "value": money(cash) }));
    }
    if points > 0 {
        parts.push(json!({
            "label": "积分抵扣",
            "value": format!("{points} 积分 · {}", money(points)),
        }));
    }
    let total_text = money(payment + points);
    Ok(json!({ "totalText": total_text, "parts": parts }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn bill(id: &str, utime: i64) -> Value {
        json!({"id": id, "type": 91, "cata": 6, "status": 3, "utime": utime})
    }

    fn view(bill: Value) -> Value {
        json!({"code": 0, "data": {"bill": bill}})
    }

    #[test]
    fn list_keeps_settled_water_bills_newest_first_without_duplicates() {
        let mut old = bill("old", 1_800_000_000_000);
        old["dev"] = json!({"name": "3 楼饮水机"});
        let records = json!([
            old,
            bill("new", 1_800_000_100_000),
            bill("new", 1_800_000_100_000),
            {"id": "recharge", "type": 91, "cata": 1, "status": 3, "utime": 1_800_000_200_000i64},
            {"id": "pending", "type": 91, "cata": 6, "status": 1, "utime": 1_800_000_300_000i64}
        ]);
        let input = json!({"json": json!({"code": 0, "data": records}).to_string(),
            "timeTexts": ["a", "b", "c", "d", "e"]});
        let out: Value = serde_json::from_str(&list(&input.to_string()).unwrap()).unwrap();
        let arr = out.as_array().unwrap();
        assert_eq!(2, arr.len());
        assert_eq!("new", arr[0]["id"]);
        assert_eq!("b", arr[0]["timeText"]);
        assert_eq!("接水消费", arr[0]["title"]);
        assert_eq!("old", arr[1]["id"]);
        assert_eq!("3 楼饮水机", arr[1]["title"]);
    }

    #[test]
    fn list_failure_carries_ui_message() {
        let failed = json!({"code": -1}).to_string();
        let input = json!({"json": failed, "timeTexts": []}).to_string();
        assert_eq!(Err("接水记录获取失败，请下拉重试".to_string()), list(&input));
        let empty = json!({"code": 0}).to_string();
        let input = json!({"json": empty, "timeTexts": []}).to_string();
        assert_eq!(Err("接水记录格式异常，请稍后重试".to_string()), list(&input));
        let input = json!({"json": null, "timeTexts": []}).to_string();
        assert_eq!(Err("接水记录获取失败，请下拉重试".to_string()), list(&input));
    }

    #[test]
    fn mixed_payment_splits_gift_cash_and_points() {
        let full = json!({
            "id": "b1", "type": 91, "cata": 6, "status": 3, "utime": 1,
            "payment": 0.30, "mk": {"olGift": 0.10}, "promo": {"type": 4}, "discount": 0.123
        });
        let out: Value = serde_json::from_str(&payment(&view(full).to_string(), "b1").unwrap()).unwrap();
        assert_eq!("¥0.42", out["totalText"]);
        let parts = out["parts"].as_array().unwrap();
        assert_eq!(3, parts.len());
        assert_eq!("钱包礼品金", parts[0]["label"]);
        assert_eq!("¥0.10", parts[0]["value"]);
        assert_eq!("其他金额支付", parts[1]["label"]);
        assert_eq!("¥0.20", parts[1]["value"]);
        assert_eq!("积分抵扣", parts[2]["label"]);
        assert_eq!("123 积分 · ¥0.12", parts[2]["value"]);
    }

    #[test]
    fn cash_only_and_zero_bills() {
        let mut cash_bill = bill("b1", 1);
        cash_bill["payment"] = json!(0.16);
        let out: Value = serde_json::from_str(&payment(&view(cash_bill).to_string(), "b1").unwrap()).unwrap();
        assert_eq!("金额支付（渠道未标明）", out["parts"][0]["label"]);
        assert_eq!("¥0.16", out["parts"][0]["value"]);
        let mut zero = bill("b2", 1);
        zero["payment"] = json!(0.0);
        let out: Value = serde_json::from_str(&payment(&view(zero).to_string(), "b2").unwrap()).unwrap();
        assert_eq!("¥0.00", out["totalText"]);
        assert_eq!(0, out["parts"].as_array().unwrap().len());
    }

    #[test]
    fn rejects_mismatched_id_and_inconsistent_amounts() {
        let mut base = bill("b1", 1);
        base["payment"] = json!(0.1);
        assert_eq!(
            Err("支付明细暂不可用，请重试".to_string()),
            payment(&view(base.clone()).to_string(), "other")
        );
        let mut over_gift = base;
        over_gift["mk"] = json!({"olGift": 0.2});
        assert_eq!(
            Err("支付明细金额异常，请稍后重试".to_string()),
            payment(&view(over_gift).to_string(), "b1")
        );
    }

    #[test]
    fn supports_alipay_auto_debit_and_other_payment_channels() {
        let list_json = json!({"code": 0, "data": [
            {"id": "ali-water", "utime": 1_800_000_200_000i64, "cata": 6, "status": 3, "type": 21},
            {"id": "ali-recharge", "utime": 1_800_000_300_000i64, "cata": 1, "status": 3, "type": 21},
            {"id": "union-water", "utime": 1_800_000_150_000i64, "cata": 6, "status": 3, "type": 41},
            {"id": "card-water", "utime": 1_800_000_100_000i64, "cata": 6, "status": 3, "type": 93},
            {"id": "unknown-type", "utime": 1_800_000_050_000i64, "cata": 6, "status": 3, "type": 999}
        ]});
        let list_text = list_json.to_string();
        let input = json!({"json": list_text,
            "timeTexts": ["a", "b", "c", "d", "e"]});
        let out: Value = serde_json::from_str(&list(&input.to_string()).unwrap()).unwrap();
        let ids: Vec<&str> = out.as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
        assert_eq!(vec!["ali-water", "union-water", "card-water"], ids);

        let mut alipay = bill("ali-water", 1);
        alipay["type"] = json!(21);
        alipay["payment"] = json!(0.13);
        let out: Value = serde_json::from_str(&payment(&view(alipay).to_string(), "ali-water").unwrap()).unwrap();
        assert_eq!("¥0.13", out["totalText"]);
        assert_eq!("支付宝支付", out["parts"][0]["label"]);

        let mut wechat = bill("wx-water", 1);
        wechat["type"] = json!(11);
        wechat["payment"] = json!(0.10);
        wechat["promo"] = json!({"type": 4});
        wechat["discount"] = json!(0.05);
        let out: Value = serde_json::from_str(&payment(&view(wechat).to_string(), "wx-water").unwrap()).unwrap();
        assert_eq!("¥0.15", out["totalText"]);
        let parts = out["parts"].as_array().unwrap();
        assert_eq!("微信支付", parts[0]["label"]);
        assert_eq!("¥0.10", parts[0]["value"]);
        assert_eq!("积分抵扣", parts[1]["label"]);
        assert_eq!("50 积分 · ¥0.05", parts[1]["value"]);
    }
}
