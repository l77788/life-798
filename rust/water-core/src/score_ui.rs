//! Score dashboard UI state derivation from mission/score responses.
//!
//! Migrated from `ScoreUiStateFactory` in `ui/ScoreUiState.kt`. The
//! `SimpleDateFormat("MM-dd HH:mm", Locale.CHINA)` time text is preformatted
//! by Kotlin and passed in as `timeTexts` so the device timezone/format stays
//! identical.

use crate::device_id::url_decode;
use crate::water_estimate::format_half_up;
use serde_json::{json, Map, Value};

const MIN_I32: i64 = i32::MIN as i64;
const SCORE_KEYS: [&str; 8] = [
    "score", "spend", "changeScore", "change_score", "amount", "value", "num", "points",
];
const DIRECTION_KEYS: [&str; 10] = [
    "msg", "direction", "typeName", "scene", "bizType", "name", "title", "desc", "remark", "memo",
];
const TITLE_KEYS: [&str; 7] = ["msg", "name", "title", "desc", "remark", "memo", "typeName"];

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

fn clean_text(raw: &str) -> String {
    let replaced = raw.replace("&amp;", "&").replace("amp;", "");
    let decoded = url_decode(&replaced).unwrap_or_else(|| replaced.clone());
    decoded.trim().to_string()
}

fn display_name(name: &str, phone: &str) -> String {
    if !name.trim().is_empty() {
        clean_text(name)
    } else if !phone.trim().is_empty() {
        clean_text(phone)
    } else {
        "未命名账号".to_string()
    }
}

fn money_text(score: i64) -> String {
    format!("≈{}元", format_half_up(score as f64 / 1000.0, 2))
}

fn read_score(item: &Map<String, Value>, data: Option<&Map<String, Value>>) -> i64 {
    for key in SCORE_KEYS {
        if item.contains_key(key) {
            return opt_int(item, key, 0);
        }
    }
    if let Some(data) = data {
        for key in SCORE_KEYS {
            if data.contains_key(key) {
                return opt_int(data, key, 0);
            }
        }
    }
    0
}

fn first_nonblank_text(obj: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        let value = opt_string(obj, key, "");
        if !value.trim().is_empty() {
            return Some(value);
        }
    }
    None
}

fn read_direction_text(item: &Map<String, Value>, data: Option<&Map<String, Value>>) -> Option<String> {
    if let Some(value) = first_nonblank_text(item, &DIRECTION_KEYS) {
        return Some(value);
    }
    if let Some(data) = data {
        let mut keys: Vec<&str> = DIRECTION_KEYS.to_vec();
        keys.push("adId");
        if let Some(value) = first_nonblank_text(data, &keys) {
            return Some(value);
        }
    }
    None
}

fn read_income(item: &Map<String, Value>, data: Option<&Map<String, Value>>, score: i64) -> bool {
    let default_type = data.map(|d| opt_int(d, "type", MIN_I32)).unwrap_or(MIN_I32);
    let record_type = opt_int(item, "type", default_type);
    let src = opt_int(item, "src", MIN_I32);
    if record_type == 107 || data.map(|d| d.contains_key("spend")).unwrap_or(false) {
        return false;
    }
    if record_type == 101 || src == 101 {
        return true;
    }
    if let Some(explicit) = read_direction_text(item, data) {
        let text = explicit.to_lowercase();
        for keyword in [
            "消费", "使用", "扣", "支出", "兑换", "water", "pay", "cost", "consume", "decrease",
        ] {
            if text.contains(keyword) {
                return false;
            }
        }
        for keyword in [
            "获得", "收入", "增加", "签到", "任务", "广告", "gain", "income", "increase", "add",
        ] {
            if text.contains(keyword) {
                return true;
            }
        }
    }
    score >= 0
}

fn read_title(item: &Map<String, Value>, data: Option<&Map<String, Value>>, score: i64) -> String {
    if let Some(value) = first_nonblank_text(item, &TITLE_KEYS) {
        return clean_text(&value);
    }
    if let Some(data) = data {
        let mut keys: Vec<&str> = TITLE_KEYS.to_vec();
        keys.push("adName");
        keys.push("adId");
        if let Some(value) = first_nonblank_text(data, &keys) {
            return clean_text(&value);
        }
    }
    if score >= 0 {
        "积分获得".to_string()
    } else {
        "积分使用".to_string()
    }
}

fn parse_logs(score_json: Option<&str>, time_texts: &[String]) -> Vec<Value> {
    let Some(score_json) = score_json else {
        return Vec::new();
    };
    if score_json.trim().is_empty() {
        return Vec::new();
    }
    let Ok(root) = serde_json::from_str::<Value>(score_json) else {
        return Vec::new();
    };
    let Some(root) = root.as_object() else {
        return Vec::new();
    };
    if opt_int(root, "code", -999) != 0 {
        return Vec::new();
    }
    let Some(records) = root.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (index, item) in records.iter().take(20).enumerate() {
        let Some(item) = item.as_object() else { continue };
        let data = item.get("data").and_then(Value::as_object);
        let score = read_score(item, data);
        let is_income = read_income(item, data, score);
        let signed_score = if score == 0 {
            0
        } else if is_income {
            score.abs()
        } else {
            -score.abs()
        };
        let title = read_title(item, data, signed_score);
        let time_text = time_texts.get(index).cloned().unwrap_or_default();
        let score_text = if signed_score > 0 {
            format!("+{signed_score}")
        } else {
            signed_score.to_string()
        };
        out.push(json!({
            "timeText": time_text,
            "scoreText": score_text,
            "title": title,
            "isIncome": is_income,
        }));
    }
    out
}

fn empty_state(account_name: &str, message: &str) -> Value {
    json!({
        "accountName": account_name,
        "validScore": 0,
        "totalScore": 0,
        "validMoneyText": "≈0.00元",
        "totalMoneyText": "≈0.00元",
        "logs": [],
        "isReady": false,
        "message": message,
    })
}

pub fn build_state(input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let input = value
        .as_object()
        .ok_or_else(|| "score ui input must be an object".to_string())?;
    let mode = opt_string(input, "mode", "from");
    let account_name = display_name(
        &opt_string(input, "accountName", ""),
        &opt_string(input, "accountPhone", ""),
    );
    if mode == "loading" {
        return Ok(empty_state(&account_name, "正在刷新积分...").to_string());
    }
    if let Some(Value::String(error)) = input.get("error") {
        return Ok(empty_state(&account_name, error).to_string());
    }
    let mission_json = match input.get("missionJson") {
        Some(Value::String(text)) => Some(text.as_str()),
        _ => None,
    };
    let mission_root = mission_json
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .and_then(|value| value.as_object().cloned());
    let Some(mission) = mission_root.as_ref() else {
        return Ok(empty_state(&account_name, "积分信息获取失败").to_string());
    };
    if opt_int(mission, "code", -999) != 0 {
        let message = opt_string(mission, "msg", "");
        let message = if message.trim().is_empty() {
            "积分信息获取失败".to_string()
        } else {
            message
        };
        return Ok(empty_state(&account_name, &message).to_string());
    }
    let acc_score = mission
        .get("data")
        .and_then(Value::as_object)
        .and_then(|data| data.get("accScoreRsp"))
        .and_then(Value::as_object);
    let valid_score = acc_score.map(|o| opt_int(o, "validScore", 0)).unwrap_or(0);
    let total_score = acc_score
        .map(|o| opt_int(o, "totalScore", valid_score))
        .unwrap_or(valid_score);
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
    let score_json = match input.get("scoreJson") {
        Some(Value::String(text)) => Some(text.as_str()),
        _ => None,
    };
    let logs = parse_logs(score_json, &time_texts);
    let message = if logs.is_empty() {
        "暂无积分使用日志".to_string()
    } else {
        format!("最近 {} 条积分记录", logs.len())
    };
    let state = json!({
        "accountName": account_name,
        "validScore": valid_score,
        "totalScore": total_score,
        "validMoneyText": money_text(valid_score),
        "totalMoneyText": money_text(total_score),
        "logs": logs,
        "isReady": true,
        "message": message,
    });
    Ok(state.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn build(input: Value) -> Value {
        serde_json::from_str(&build_state(&input.to_string()).unwrap()).unwrap()
    }

    fn from_input(mission: &str, scores: &str, times: &[&str]) -> Value {
        build(json!({
            "mode": "from",
            "accountName": "饮水账号",
            "accountPhone": "13800000000",
            "error": null,
            "missionJson": mission,
            "scoreJson": scores,
            "timeTexts": times,
        }))
    }

    #[test]
    fn builds_score_summary_from_responses() {
        let mission = json!({"code": 0, "data": {"accScoreRsp": {"validScore": 2380, "totalScore": 4200}}}).to_string();
        let scores = json!({"code": 0, "data": [
            {"ctime": 1783333000000i64, "score": 30, "data": {"adId": "video"}},
            {"ctime": 1783332000000i64, "score": -100, "data": {"adId": "water"}}
        ]}).to_string();
        let out = from_input(&mission, &scores, &["07-09 10:00", "07-09 09:00"]);
        assert_eq!(true, out["isReady"]);
        assert_eq!("饮水账号", out["accountName"]);
        assert_eq!(2380, out["validScore"]);
        assert_eq!(4200, out["totalScore"]);
        assert_eq!("≈2.38元", out["validMoneyText"]);
        let logs = out["logs"].as_array().unwrap();
        assert_eq!(2, logs.len());
        assert_eq!("+30", logs[0]["scoreText"]);
        assert_eq!("-100", logs[1]["scoreText"]);
        assert_eq!("07-09 10:00", logs[0]["timeText"]);
        assert_eq!("最近 2 条积分记录", out["message"]);
    }

    #[test]
    fn error_and_missing_mission_produce_not_ready_state() {
        let out = build(json!({
            "mode": "from", "accountName": "示例账户", "accountPhone": "13800000000",
            "error": "Token 已过期", "missionJson": null, "scoreJson": null, "timeTexts": []
        }));
        assert_eq!(false, out["isReady"]);
        assert_eq!("示例账户", out["accountName"]);
        assert_eq!("Token 已过期", out["message"]);
        let out = build(json!({
            "mode": "from", "accountName": "", "accountPhone": "13800000000",
            "error": null, "missionJson": "{\"code\":-1,\"msg\":\"\"}", "scoreJson": null, "timeTexts": []
        }));
        assert_eq!("积分信息获取失败", out["message"]);
        assert_eq!("13800000000", out["accountName"]);
        let loading = build(json!({"mode": "loading", "accountName": "示例账户", "accountPhone": ""}));
        assert_eq!("正在刷新积分...", loading["message"]);
        assert_eq!(false, loading["isReady"]);
    }

    #[test]
    fn nested_score_and_html_entity_account_name_are_supported() {
        let mission = json!({"code": 0, "data": {"accScoreRsp": {"validScore": 1000}}}).to_string();
        let scores = json!({"code": 0, "data": [
            {"ctime": 1783333000000i64, "data": {"score": 15, "title": "每日签到"}}
        ]}).to_string();
        let out = build(json!({
            "mode": "from", "accountName": "amp;示例账户", "accountPhone": "",
            "error": null, "missionJson": mission, "scoreJson": scores, "timeTexts": ["07-09 10:00"]
        }));
        assert_eq!("示例账户", out["accountName"]);
        assert_eq!("+15", out["logs"][0]["scoreText"]);
        assert_eq!("每日签到", out["logs"][0]["title"]);
        assert_eq!(1000, out["totalScore"]);
    }

    #[test]
    fn consumption_semantics_classify_expense() {
        let mission = json!({"code": 0, "data": {"accScoreRsp": {"validScore": 1000}}}).to_string();
        let scores = json!({"code": 0, "data": [
            {"ctime": 1783333000000i64, "score": 50, "title": "每日签到"},
            {"ctime": 1783333000000i64, "score": 200, "title": "水费消费"}
        ]}).to_string();
        let out = from_input(&mission, &scores, &["07-09 10:00", "07-09 10:00"]);
        assert_eq!(true, out["logs"][0]["isIncome"]);
        assert_eq!("+50", out["logs"][0]["scoreText"]);
        assert_eq!(false, out["logs"][1]["isIncome"]);
        assert_eq!("-200", out["logs"][1]["scoreText"]);
    }

    #[test]
    fn type_107_and_spend_are_consumption() {
        let mission = json!({"code": 0, "data": {"accScoreRsp": {"validScore": 1000}}}).to_string();
        let scores = json!({"code": 0, "data": [
            {"ctime": 1783349380753i64, "msg": "用户消费积分", "src": 105, "type": 107,
             "data": {"score": "200", "spend": "200", "type": 107}},
            {"ctime": 1783268961199i64, "msg": "慧积分发放", "src": 101, "type": 101,
             "data": {"score": "10", "adName": "观看广告，获取积分", "type": 101}}
        ]}).to_string();
        let out = from_input(&mission, &scores, &["07-09 22:49", "07-08 00:29"]);
        assert_eq!(false, out["logs"][0]["isIncome"]);
        assert_eq!("-200", out["logs"][0]["scoreText"]);
        assert_eq!("用户消费积分", out["logs"][0]["title"]);
        assert_eq!(true, out["logs"][1]["isIncome"]);
        assert_eq!("+10", out["logs"][1]["scoreText"]);
        assert_eq!("慧积分发放", out["logs"][1]["title"]);
    }

    #[test]
    fn default_title_and_blank_log_message() {
        let mission = json!({"code": 0, "data": {"accScoreRsp": {"validScore": 1000}}}).to_string();
        let scores = json!({"code": 0, "data": [
            {"ctime": 1783333000000i64, "score": 40},
            {"ctime": 1783333000000i64, "score": -20}
        ]}).to_string();
        let out = from_input(&mission, &scores, &["a", "b"]);
        assert_eq!("积分获得", out["logs"][0]["title"]);
        assert_eq!("积分使用", out["logs"][1]["title"]);
        let out = from_input(&mission, "{\"code\":0,\"data\":[]}", &[]);
        assert_eq!("暂无积分使用日志", out["message"]);
        assert_eq!("≈1.00元", out["validMoneyText"]);
        assert_eq!("≈1.00元", out["totalMoneyText"]);
    }
}
