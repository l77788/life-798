//! Dashboard summary and account-list UI state derivation.
//!
//! Migrated from `DashboardUiStateFactory` in `ui/DashboardUiState.kt`.
//! Local month/year classification uses the Kotlin `UsageHistoryStore.dayKeyFor`
//! JNI callback so dates follow the Android device calendar exactly; the local
//! midnight boundary is precomputed by Kotlin and passed in.

use crate::account;
use crate::water_estimate::{format_half_up, water_text};
use serde_json::{json, Map, Value};

const USAGE_SYNC_NOTE: &str = "仅统计已获取的记录";
const SPENT_KEYS: [&str; 8] = [
    "spend",
    "score",
    "changeScore",
    "change_score",
    "amount",
    "value",
    "num",
    "points",
];

fn value_to_i64(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64)),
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

fn value_to_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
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

fn opt_bool(obj: &Map<String, Value>, key: &str, default: bool) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        _ => default,
    }
}

fn token_label(status: &str) -> String {
    match status {
        "UNCHECKED" => "未检测",
        "CHECKING" => "检测中…",
        "VALID" => "有效",
        "EXPIRED" => "需重新验证",
        "LIMITED" => "请求过于频繁，请稍后再试",
        "FAILED" => "检测失败，请重试",
        other => other,
    }
    .to_string()
}

fn is_checked_status(status: &str) -> bool {
    status != "UNCHECKED" && status != "CHECKING"
}

fn login_summary(has_app_token: bool, app_status: &str) -> String {
    if !has_app_token {
        "未登录".to_string()
    } else if !is_checked_status(app_status) {
        "已登录".to_string()
    } else {
        format!("登录{}", token_label(app_status))
    }
}

fn login_state(has_token: bool, app_status: &str) -> String {
    if !has_token {
        "未完成".to_string()
    } else if !is_checked_status(app_status) {
        "已完成".to_string()
    } else {
        token_label(app_status)
    }
}

fn money_text(score: i64) -> String {
    format!("¥{}", format_half_up(score as f64 / 1000.0, 2))
}

fn default_usage(visible: bool) -> Value {
    json!({
        "todayCostText": "--",
        "monthCostText": "--",
        "yearCostText": "--",
        "todayWaterText": "--",
        "monthWaterText": "--",
        "yearWaterText": "--",
        "showWaterEstimate": visible,
        "syncNote": USAGE_SYNC_NOTE,
    })
}

fn usage_from_override(value: &Value) -> Value {
    let empty = Map::new();
    let obj = value.as_object().unwrap_or(&empty);
    json!({
        "todayCostText": opt_string(obj, "todayCostText", "--"),
        "monthCostText": opt_string(obj, "monthCostText", "--"),
        "yearCostText": opt_string(obj, "yearCostText", "--"),
        "todayWaterText": opt_string(obj, "todayWaterText", "--"),
        "monthWaterText": opt_string(obj, "monthWaterText", "--"),
        "yearWaterText": opt_string(obj, "yearWaterText", "--"),
        "showWaterEstimate": opt_bool(obj, "showWaterEstimate", true),
        "syncNote": opt_string(obj, "syncNote", USAGE_SYNC_NOTE),
    })
}

fn kotlin_abs(value: i64) -> i64 {
    // kotlin.math.abs(Int.MIN_VALUE) stays negative; such amounts are skipped
    // by the `<= 0` check, matching the original Kotlin behavior.
    if value == i64::from(i32::MIN) {
        value
    } else {
        value.abs()
    }
}

fn read_spent_score(record: &Map<String, Value>, data: Option<&Map<String, Value>>) -> i64 {
    for key in SPENT_KEYS {
        if record.contains_key(key) {
            return kotlin_abs(opt_int(record, key, 0));
        }
    }
    if let Some(data) = data {
        for key in SPENT_KEYS {
            if data.contains_key(key) {
                return kotlin_abs(opt_int(data, key, 0));
            }
        }
    }
    0
}

#[allow(clippy::too_many_arguments)]
fn usage_from(
    score_json: Option<&str>,
    visible: bool,
    volume_ml: f64,
    amount_yuan: f64,
    today_start_millis: i64,
    today_month_prefix: &str,
    today_year_prefix: &str,
    day_key: &mut dyn FnMut(i64) -> String,
) -> Value {
    let Some(score_text) = score_json else {
        return default_usage(visible);
    };
    let root = match serde_json::from_str::<Value>(score_text) {
        Ok(Value::Object(map)) => map,
        _ => return default_usage(visible),
    };
    if opt_int(&root, "code", -999) != 0 {
        return default_usage(visible);
    }
    let Some(Value::Array(records)) = root.get("data") else {
        return default_usage(visible);
    };
    let mut today_spend: i64 = 0;
    let mut month_spend: i64 = 0;
    let mut year_spend: i64 = 0;
    for item in records {
        let Some(record) = item.as_object() else {
            continue;
        };
        let time = opt_int(record, "ctime", 0);
        if time <= 0 {
            continue;
        }
        let data = record.get("data").and_then(Value::as_object);
        let amount = read_spent_score(record, data);
        let fallback_type = data
            .map(|d| opt_int(d, "type", i64::from(i32::MIN)))
            .unwrap_or(i64::from(i32::MIN));
        let type_value = opt_int(record, "type", fallback_type);
        if amount <= 0 || type_value != 107 {
            continue;
        }
        if time >= today_start_millis {
            today_spend += amount;
        }
        let day = day_key(time);
        if !today_year_prefix.is_empty() && day.starts_with(today_year_prefix) {
            year_spend += amount;
            if !today_month_prefix.is_empty() && day.starts_with(today_month_prefix) {
                month_spend += amount;
            }
        }
    }
    json!({
        "todayCostText": money_text(today_spend),
        "monthCostText": money_text(month_spend),
        "yearCostText": money_text(year_spend),
        "todayWaterText": water_text(today_spend as i32, volume_ml, amount_yuan),
        "monthWaterText": water_text(month_spend as i32, volume_ml, amount_yuan),
        "yearWaterText": water_text(year_spend as i32, volume_ml, amount_yuan),
        "showWaterEstimate": visible,
        "syncNote": USAGE_SYNC_NOTE,
    })
}

/// Mirrors `DashboardUiStateFactory.from`.
pub fn summary_from(
    input_json: &str,
    day_key: &mut dyn FnMut(i64) -> String,
) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let input = value
        .as_object()
        .ok_or_else(|| "dashboard input must be an object".to_string())?;
    let account_count = opt_int(input, "accountCount", 0);
    let estimate = input.get("waterEstimate").and_then(Value::as_object);
    let visible = estimate.map(|o| opt_bool(o, "visible", true)).unwrap_or(true);
    let volume_ml = estimate
        .and_then(|o| o.get("volumeMl"))
        .and_then(value_to_f64)
        .unwrap_or(500.0);
    let amount_yuan = estimate
        .and_then(|o| o.get("amountYuan"))
        .and_then(value_to_f64)
        .unwrap_or(0.16);
    let app_status = opt_string(input, "appStatus", "UNCHECKED");

    let Some(account_value) = input.get("account").filter(|v| !v.is_null()) else {
        return Ok(json!({
            "accountTitle": "未登录",
            "accountSubtitle": "登录账号后即可使用设备与积分",
            "scoreTitle": "--",
            "scoreSubtitle": "登录后查看积分与钱包",
            "hasAccount": false,
            "hasAppToken": false,
            "hasDevices": false,
            "accountCount": account_count,
            "devices": [],
            "usage": default_usage(visible),
            "appLoginStatusText": "未完成",
        })
        .to_string());
    };
    let account_obj = account_value
        .as_object()
        .ok_or_else(|| "account snapshot must be an object".to_string())?;
    let name = opt_string(account_obj, "name", "");
    let phone = opt_string(account_obj, "phone", "");
    let app_token = opt_string(account_obj, "appToken", "");
    let has_app_token = !app_token.is_empty();
    let account_json = account_value.to_string();
    let has_devices = account::has_devices(&account_json).unwrap_or(false);
    let title = if !name.trim().is_empty() {
        name
    } else if !phone.trim().is_empty() {
        phone
    } else {
        "已登录账户".to_string()
    };
    let account_subtitle = login_summary(has_app_token, &app_status);

    let valid_score = input
        .get("validScore")
        .filter(|v| !v.is_null())
        .and_then(value_to_i64);
    let wallet_balance = input
        .get("walletBalance")
        .filter(|v| !v.is_null())
        .and_then(value_to_f64);
    let wallet_message = input
        .get("walletMessage")
        .filter(|v| !v.is_null())
        .and_then(Value::as_str);
    let score_title = match (valid_score, wallet_balance) {
        (Some(score), Some(balance)) => format!(
            "≈¥{}",
            format_half_up(score as f64 / 1000.0 + balance, 2)
        ),
        _ => "--".to_string(),
    };
    let wallet_part = match wallet_balance {
        Some(balance) => format!("钱包 ¥{}", format_half_up(balance, 2)),
        None => "钱包未获取".to_string(),
    };
    let score_part = match valid_score {
        Some(score) => format!("积分 {score}（≈{}）", money_text(score)),
        None => "积分未获取".to_string(),
    };
    let mut score_subtitle = format!("{wallet_part}  +  {score_part}");
    if let Some(message) = wallet_message {
        score_subtitle.push('\n');
        score_subtitle.push_str(message);
    }

    let remembered: Vec<String> = account::remembered_devices(&account_json)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let selected = account::selected_device_id(&account_json).unwrap_or_default();
    let devices: Vec<Value> = remembered
        .into_iter()
        .map(|id| {
            let name = account::device_display_name(&account_json, &id).unwrap_or_default();
            let is_control_center = id == selected;
            json!({
                "id": id,
                "name": name,
                "isControlCenterDevice": is_control_center,
            })
        })
        .collect();

    let usage = if let Some(override_value) = input.get("usageOverride").filter(|v| !v.is_null()) {
        usage_from_override(override_value)
    } else {
        let score_json = input
            .get("scoreJson")
            .filter(|v| !v.is_null())
            .and_then(Value::as_str);
        let today_start = opt_int(input, "todayStartMillis", 0);
        let month_prefix = opt_string(input, "todayMonthPrefix", "");
        let year_prefix = opt_string(input, "todayYearPrefix", "");
        usage_from(
            score_json,
            visible,
            volume_ml,
            amount_yuan,
            today_start,
            &month_prefix,
            &year_prefix,
            day_key,
        )
    };
    let app_login_status_text = login_state(has_app_token, &app_status);
    Ok(json!({
        "accountTitle": title,
        "accountSubtitle": account_subtitle,
        "scoreTitle": score_title,
        "scoreSubtitle": score_subtitle,
        "hasAccount": true,
        "hasAppToken": has_app_token,
        "hasDevices": has_devices,
        "accountCount": account_count,
        "devices": devices,
        "usage": usage,
        "appLoginStatusText": app_login_status_text,
    })
    .to_string())
}

/// Mirrors `DashboardUiStateFactory.accountsFrom`.
pub fn accounts_from(input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let root = value
        .as_object()
        .ok_or_else(|| "dashboard accounts input must be an object".to_string())?;
    let current_phone = root
        .get("currentPhone")
        .filter(|v| !v.is_null())
        .and_then(Value::as_str);
    let mut out: Vec<Value> = Vec::new();
    if let Some(Value::Array(items)) = root.get("accounts") {
        for item in items {
            let Some(item_obj) = item.as_object() else {
                continue;
            };
            let Some(account_value) = item_obj.get("account") else {
                continue;
            };
            let Some(account_obj) = account_value.as_object() else {
                continue;
            };
            let account_json = account_value.to_string();
            let phone_raw = opt_string(account_obj, "phone", "");
            let phone_null = item_obj
                .get("phoneNull")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let phone_opt = if phone_null {
                None
            } else {
                Some(phone_raw.as_str())
            };
            let is_current = phone_opt == current_phone;
            let name = opt_string(account_obj, "name", "");
            let title = if !name.trim().is_empty() {
                name
            } else if !phone_raw.trim().is_empty() {
                phone_raw.clone()
            } else {
                "未命名账号".to_string()
            };
            let app_token = opt_string(account_obj, "appToken", "");
            let has_app_token = !app_token.is_empty();
            let app_status = opt_string(item_obj, "appStatus", "UNCHECKED");
            let summary = login_summary(has_app_token, &app_status);
            let has_devices = account::has_devices(&account_json).unwrap_or(false);
            let device_summary = if has_devices {
                let remembered: Vec<String> = account::remembered_devices(&account_json)
                    .ok()
                    .and_then(|text| serde_json::from_str(&text).ok())
                    .unwrap_or_default();
                format!("{} 台设备", remembered.len())
            } else {
                "暂无设备".to_string()
            };
            out.push(json!({
                "phone": phone_raw,
                "title": title,
                "subtitle": summary,
                "tokenSummary": summary,
                "deviceSummary": device_summary,
                "isCurrent": is_current,
            }));
        }
    }
    Ok(Value::Array(out).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    fn account_snapshot(phone: &str, name: &str, app_token: &str, devices: &[(&str, &str)]) -> Value {
        let mut recent = Vec::new();
        let mut names = Map::new();
        for (id, display) in devices {
            recent.push(json!(id));
            names.insert(id.to_string(), json!(display));
        }
        json!({
            "phone": phone,
            "token": "main",
            "appToken": app_token,
            "uid": "",
            "eid": "",
            "name": name,
            "deviceId": devices.first().map(|(id, _)| *id).unwrap_or(""),
            "score": 0,
            "recentDeviceIds": recent,
            "deviceNames": names,
            "deviceAliases": {},
        })
    }

    fn summary(input: Value) -> Value {
        let mut day_key = |ms: i64| -> String {
            match ms {
                2_000 => "2026-01-01",
                1_500 => "2026-01-02",
                900 => "2026-01-03",
                800 => "2026-02-01",
                700 => "2025-12-31",
                _ => "2026-01-01",
            }
            .to_string()
        };
        parsed(&summary_from(&input.to_string(), &mut day_key).unwrap())
    }

    fn base_input(account: Value, score_json: Value) -> Value {
        json!({
            "account": account,
            "accountCount": 2,
            "validScore": 2380,
            "scoreJson": score_json,
            "usageOverride": null,
            "walletBalance": 5.0,
            "waterEstimate": {"visible": true, "volumeMl": 500.0, "amountYuan": 0.16},
            "walletMessage": null,
            "appStatus": "UNCHECKED",
            "alipayStatus": "UNCHECKED",
            "todayStartMillis": 1000,
            "todayMonthPrefix": "2026-01",
            "todayYearPrefix": "2026",
        })
    }

    #[test]
    fn logged_out_state_uses_defaults_and_estimate_visibility() {
        let mut input = base_input(Value::Null, Value::Null);
        input["waterEstimate"]["visible"] = json!(false);
        let out = summary(input);
        assert_eq!("未登录", out["accountTitle"]);
        assert_eq!("登录账号后即可使用设备与积分", out["accountSubtitle"]);
        assert_eq!("--", out["scoreTitle"]);
        assert_eq!("登录后查看积分与钱包", out["scoreSubtitle"]);
        assert_eq!(false, out["hasAccount"]);
        assert_eq!(false, out["hasAppToken"]);
        assert_eq!(false, out["hasDevices"]);
        assert_eq!(2, out["accountCount"]);
        assert_eq!("未完成", out["appLoginStatusText"]);
        assert_eq!("--", out["usage"]["todayCostText"]);
        assert_eq!(false, out["usage"]["showWaterEstimate"]);
        assert_eq!("仅统计已获取的记录", out["usage"]["syncNote"]);
        assert!(out["devices"].as_array().unwrap().is_empty());
    }

    #[test]
    fn logged_in_summary_combines_wallet_score_and_devices() {
        let account = account_snapshot(
            "13800000000",
            "测试账户",
            "app-token",
            &[("device-001", "图书馆饮水机"), ("device-002", "")],
        );
        let mut input = base_input(account, Value::Null);
        input["walletMessage"] = json!("钱包刷新失败");
        input["appStatus"] = json!("VALID");
        let out = summary(input);
        assert_eq!("测试账户", out["accountTitle"]);
        assert_eq!("登录有效", out["accountSubtitle"]);
        assert_eq!("≈¥7.38", out["scoreTitle"]);
        assert_eq!("钱包 ¥5.00  +  积分 2380（≈¥2.38）\n钱包刷新失败", out["scoreSubtitle"]);
        assert_eq!(true, out["hasAppToken"]);
        assert_eq!(true, out["hasDevices"]);
        assert_eq!("有效", out["appLoginStatusText"]);
        let devices = out["devices"].as_array().unwrap();
        assert_eq!(2, devices.len());
        assert_eq!("device-001", devices[0]["id"]);
        assert_eq!("图书馆饮水机", devices[0]["name"]);
        assert_eq!(true, devices[0]["isControlCenterDevice"]);
        assert_eq!("device-002", devices[1]["id"]);
        assert_eq!("设备 ce-002", devices[1]["name"]);
        assert_eq!(false, devices[1]["isControlCenterDevice"]);
    }

    #[test]
    fn missing_wallet_or_score_uses_placeholder_parts() {
        let account = account_snapshot("", "", "", &[]);
        let mut input = base_input(account, Value::Null);
        input["validScore"] = Value::Null;
        input["walletBalance"] = Value::Null;
        input["appStatus"] = json!("EXPIRED");
        let out = summary(input);
        assert_eq!("已登录账户", out["accountTitle"]);
        // No app token: account subtitle is 未登录 even when appStatus is checked.
        assert_eq!("未登录", out["accountSubtitle"]);
        assert_eq!("--", out["scoreTitle"]);
        assert_eq!("钱包未获取  +  积分未获取", out["scoreSubtitle"]);
        assert_eq!(false, out["hasAppToken"]);
        assert_eq!(false, out["hasDevices"]);
        assert_eq!("未完成", out["appLoginStatusText"]);
        assert!(out["devices"].as_array().unwrap().is_empty());
    }

    #[test]
    fn usage_aggregates_today_current_month_and_year_via_day_key_callback() {
        let account = account_snapshot("13800000000", "", "app-token", &[]);
        let score_json = json!({
            "code": 0,
            "data": [
                {"ctime": 2000, "type": 107, "data": {"spend": 250}},
                {"ctime": 1500, "data": {"type": 107, "score": 160}},
                {"ctime": 900, "type": 107, "data": {"changeScore": 100}},
                {"ctime": 800, "type": 107, "data": {"amount": -70}},
                {"ctime": 700, "type": 107, "data": {"value": 50}},
                {"ctime": 0, "type": 107, "data": {"points": 999}},
                {"ctime": 950, "type": 108, "data": {"spend": 999}},
                {"ctime": 950, "type": 107, "data": {"spend": 0}},
                "not-an-object"
            ]
        });
        let out = summary(base_input(account, json!(score_json.to_string())));
        assert_eq!("¥0.41", out["usage"]["todayCostText"]);
        assert_eq!("¥0.51", out["usage"]["monthCostText"]);
        assert_eq!("¥0.58", out["usage"]["yearCostText"]);
        assert_eq!(
            water_text(410, 500.0, 0.16),
            out["usage"]["todayWaterText"]
        );
        assert_eq!(
            water_text(510, 500.0, 0.16),
            out["usage"]["monthWaterText"]
        );
        assert_eq!(
            water_text(580, 500.0, 0.16),
            out["usage"]["yearWaterText"]
        );
        assert_eq!(true, out["usage"]["showWaterEstimate"]);
    }

    #[test]
    fn failed_or_missing_score_payload_returns_default_usage() {
        let account = account_snapshot("13800000000", "", "app-token", &[]);
        let out = summary(base_input(
            account.clone(),
            json!(json!({"code": -99, "data": []}).to_string()),
        ));
        assert_eq!("--", out["usage"]["todayCostText"]);
        let out = summary(base_input(account.clone(), Value::Null));
        assert_eq!("--", out["usage"]["yearCostText"]);
        let out = summary(base_input(account, json!("not-json")));
        assert_eq!("--", out["usage"]["monthWaterText"]);
    }

    #[test]
    fn usage_override_is_returned_verbatim() {
        let account = account_snapshot("13800000000", "", "app-token", &[]);
        let mut input = base_input(account, json!(json!({"code": 0, "data": []}).to_string()));
        input["usageOverride"] = json!({
            "todayCostText": "¥1.23",
            "monthCostText": "¥4.56",
            "yearCostText": "¥7.89",
            "todayWaterText": "1.1 L",
            "monthWaterText": "2.2 L",
            "yearWaterText": "3.3 L",
            "showWaterEstimate": false,
            "syncNote": "仅统计今日已同步记录",
        });
        let out = summary(input);
        assert_eq!("¥1.23", out["usage"]["todayCostText"]);
        assert_eq!("¥4.56", out["usage"]["monthCostText"]);
        assert_eq!("¥7.89", out["usage"]["yearCostText"]);
        assert_eq!("1.1 L", out["usage"]["todayWaterText"]);
        assert_eq!("2.2 L", out["usage"]["monthWaterText"]);
        assert_eq!("3.3 L", out["usage"]["yearWaterText"]);
        assert_eq!(false, out["usage"]["showWaterEstimate"]);
        assert_eq!("仅统计今日已同步记录", out["usage"]["syncNote"]);
    }

    #[test]
    fn accounts_from_formats_titles_login_summary_and_device_counts() {
        let first = account_snapshot("13800000000", "账号A", "app-a", &[("device-001", "一号设备")]);
        let second = account_snapshot("13900000000", "", "", &[]);
        let input = json!({
            "accounts": [
                {"account": first, "phoneNull": false, "appStatus": "UNCHECKED", "alipayStatus": "UNCHECKED"},
                {"account": second, "phoneNull": false, "appStatus": "VALID", "alipayStatus": "VALID"}
            ],
            "currentPhone": "13800000000"
        });
        let out = parsed(&accounts_from(&input.to_string()).unwrap());
        let items = out.as_array().unwrap();
        assert_eq!(2, items.len());
        assert_eq!("13800000000", items[0]["phone"]);
        assert_eq!("账号A", items[0]["title"]);
        assert_eq!("已登录", items[0]["subtitle"]);
        assert_eq!("已登录", items[0]["tokenSummary"]);
        assert_eq!("1 台设备", items[0]["deviceSummary"]);
        assert_eq!(true, items[0]["isCurrent"]);
        assert_eq!("13900000000", items[1]["phone"]);
        assert_eq!("13900000000", items[1]["title"]);
        assert_eq!("未登录", items[1]["subtitle"]);
        assert_eq!("未登录", items[1]["tokenSummary"]);
        assert_eq!("暂无设备", items[1]["deviceSummary"]);
        assert_eq!(false, items[1]["isCurrent"]);
    }

    #[test]
    fn accounts_from_preserves_null_phone_current_semantics() {
        let account = account_snapshot("", "", "", &[]);
        let input = json!({
            "accounts": [
                {"account": account, "phoneNull": true, "appStatus": "CHECKING", "alipayStatus": "UNCHECKED"}
            ],
            "currentPhone": null
        });
        let out = parsed(&accounts_from(&input.to_string()).unwrap());
        let item = &out[0];
        assert_eq!("", item["phone"]);
        assert_eq!("未命名账号", item["title"]);
        assert_eq!(true, item["isCurrent"]);
        assert_eq!("未登录", item["subtitle"]);
    }
}
