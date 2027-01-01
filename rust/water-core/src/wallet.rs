//! Wallet, recharge product, Alipay result and score exchange parsing.
//!
//! Migrated from `WalletModels.kt`.

use serde_json::{json, Map, Value};
use std::collections::HashSet;
use crate::water_estimate::format_half_up;

#[derive(Clone, Debug)]
struct ParsedWallet {
    endpoint_id: String,
    name: String,
    owner_id: String,
    balance: f64,
}

impl ParsedWallet {
    fn to_json(&self) -> Value {
        json!({
            "endpointId": self.endpoint_id,
            "name": self.name,
            "ownerId": self.owner_id,
            "balance": self.balance,
        })
    }
}

fn parse_root(json_text: &str) -> Result<Map<String, Value>, String> {
    match serde_json::from_str::<Value>(json_text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err("接口响应缺少 code".to_string()),
        Err(error) => Err(error.to_string()),
    }
}

fn number_to_i64(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64)),
        _ => None,
    }
}

fn opt_int(obj: &Map<String, Value>, key: &str, default: i64) -> i64 {
    match obj.get(key) {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(default),
        Some(Value::String(s)) => s
            .trim()
            .parse::<i64>()
            .ok()
            .or_else(|| s.trim().parse::<f64>().ok().map(|f| f as i64))
            .unwrap_or(default),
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

fn optional_number(obj: &Map<String, Value>, key: &str) -> Result<Option<f64>, String> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => Ok(n.as_f64()),
        _ => Err(format!("{key} 不是数值")),
    }
}

fn required_string(obj: &Map<String, Value>, key: &str, message: &str) -> Result<String, String> {
    let value = match obj.get(key) {
        None => String::new(),
        Some(Value::Null) => "null".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    };
    if value.trim().is_empty() {
        Err(message.to_string())
    } else {
        Ok(value)
    }
}

fn success_data(response: &Map<String, Value>) -> Result<Option<Value>, String> {
    let Some(code_value) = response.get("code") else {
        return Err("接口响应缺少 code".to_string());
    };
    let Some(code) = number_to_i64(code_value) else {
        return Err("接口响应缺少 code".to_string());
    };
    if code != 0 {
        let default_message = format!("请求失败（code={code}）");
        return Err(opt_string(response, "msg", &default_message));
    }
    Ok(response.get("data").cloned())
}

fn parse_wallets_vec(response_json: &str) -> Result<Vec<ParsedWallet>, String> {
    let response = parse_root(response_json)?;
    let data = match success_data(&response)? {
        Some(Value::Object(map)) => map,
        _ => return Err("钱包响应缺少 data".to_string()),
    };
    let mut entries: Vec<Map<String, Value>> = Vec::new();
    if let Some(Value::Object(aw)) = data.get("aw") {
        entries.push(aw.clone());
    }
    if let Some(Value::Array(eps)) = data.get("eps") {
        for item in eps {
            match item {
                Value::Object(map) => entries.push(map.clone()),
                _ => return Err("钱包列表格式错误".to_string()),
            }
        }
    }
    let mut wallets: Vec<ParsedWallet> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for entry in entries {
        let wallet = parse_wallet(&entry)?;
        if seen.insert((wallet.endpoint_id.clone(), wallet.owner_id.clone())) {
            wallets.push(wallet);
        }
    }
    Ok(wallets)
}

fn parse_wallet(wallet: &Map<String, Value>) -> Result<ParsedWallet, String> {
    let endpoint = wallet
        .get("ep")
        .and_then(Value::as_object)
        .ok_or_else(|| "钱包缺少端点信息".to_string())?;
    let owner = wallet
        .get("owner")
        .and_then(Value::as_object)
        .ok_or_else(|| "钱包缺少用户信息".to_string())?;
    let balance = match optional_number(wallet, "total")? {
        Some(value) => value,
        None => match optional_number(wallet, "olCash")? {
            Some(value) => value,
            None => optional_number(wallet, "balance")?.unwrap_or(0.0),
        },
    };
    Ok(ParsedWallet {
        endpoint_id: required_string(endpoint, "id", "钱包缺少端点 ID")?,
        name: required_string(endpoint, "name", "钱包缺少名称")?,
        owner_id: required_string(owner, "id", "钱包缺少用户 ID")?,
        balance,
    })
}

/// Mirrors `WalletResponseParser.parseWallets`.
pub fn parse_wallets(response_json: &str) -> Result<String, String> {
    let wallets = parse_wallets_vec(response_json)?;
    let values: Vec<Value> = wallets.iter().map(ParsedWallet::to_json).collect();
    serde_json::to_string(&values).map_err(|e| e.to_string())
}

/// Mirrors `WalletResponseParser.dashboardBalance`; `"null"` means `null`.
pub fn dashboard_balance(response_json: &str, endpoint_id: &str) -> Result<String, String> {
    let wallets = parse_wallets_vec(response_json)?;
    if wallets.is_empty() {
        return Ok("0.0".to_string());
    }
    let matching: Vec<&ParsedWallet> = wallets
        .iter()
        .filter(|wallet| wallet.endpoint_id == endpoint_id)
        .collect();
    let selected: Option<&ParsedWallet> = if matching.len() == 1 {
        Some(matching[0])
    } else if wallets.len() == 1 {
        Some(&wallets[0])
    } else {
        None
    };
    match selected {
        Some(wallet) => serde_json::to_string(&wallet.balance).map_err(|e| e.to_string()),
        None => Ok("null".to_string()),
    }
}

/// Mirrors `String.normalizedRechargeText()` in `WalletModels.kt`:
/// trim, drop whitespace, then collapse whole-number decimals like `20.0`
/// (only when not followed by another digit).
pub fn normalize_recharge_text(text: &str) -> String {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = compact.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_digit() {
            let digit_start = i;
            let mut j = i;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'.' {
                let mut k = j + 1;
                while k < bytes.len() && bytes[k] == b'0' {
                    k += 1;
                }
                let at_least_one_zero = k > j + 1;
                let next_is_non_digit = k == bytes.len() || !bytes[k].is_ascii_digit();
                if at_least_one_zero && next_is_non_digit {
                    out.extend_from_slice(&bytes[digit_start..j]);
                    i = k;
                    continue;
                }
            }
            out.extend_from_slice(&bytes[digit_start..j]);
            i = j;
        } else {
            out.push(b);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or(compact)
}

fn recharge_meaning_key(text: &str) -> String {
    let normalized = normalize_recharge_text(text);
    let without_prefix = normalized
        .strip_prefix("充值")
        .unwrap_or(&normalized)
        .to_string();
    let without_suffix = without_prefix
        .strip_suffix("充值卡")
        .unwrap_or(&without_prefix)
        .to_string();
    without_suffix
        .strip_suffix("元")
        .unwrap_or(&without_suffix)
        .to_string()
}

/// Mirrors `RechargeProduct.displayName`.
pub fn display_name(name: &str) -> String {
    normalize_recharge_text(name)
}

/// Mirrors `RechargeProduct.displayDescription`.
pub fn display_description(name: &str, description: &str) -> Option<String> {
    if description.trim().is_empty() {
        return None;
    }
    if recharge_meaning_key(description) != recharge_meaning_key(name) {
        Some(description.to_string())
    } else {
        None
    }
}

/// Mirrors `RechargeProduct.hasDiscount`.
pub fn has_discount(price: f64, original_price: Option<f64>) -> bool {
    original_price.map(|original| original > price).unwrap_or(false)
}

/// Mirrors `WalletResponseParser.parseProducts`.
pub fn parse_products(response_json: &str) -> Result<String, String> {
    let response = parse_root(response_json)?;
    let data = match success_data(&response)? {
        None | Some(Value::Null) => return Ok("[]".to_string()),
        Some(other) => other,
    };
    let products = data
        .as_array()
        .ok_or_else(|| "充值产品响应格式错误".to_string())?;
    let mut out: Vec<Value> = Vec::new();
    let mut seen: HashSet<(String, u64, Option<u64>, Option<String>)> = HashSet::new();
    for item in products {
        let product = item
            .as_object()
            .ok_or_else(|| "充值产品格式错误".to_string())?;
        let id = required_string(product, "id", "充值产品缺少 id")?;
        let name = required_string(product, "name", "充值产品缺少名称")?;
        let price = optional_number(product, "curPrice")?
            .ok_or_else(|| "充值产品缺少价格".to_string())?;
        let original_price = optional_number(product, "ogiPrice")?;
        let description = opt_string(product, "desc", "");
        let display_desc = display_description(&name, &description);
        let key = (
            normalize_recharge_text(&name),
            price.to_bits(),
            original_price.map(f64::to_bits),
            display_desc.as_deref().map(normalize_recharge_text),
        );
        if !seen.insert(key) {
            continue;
        }
        out.push(json!({
            "id": id,
            "name": name,
            "price": price,
            "originalPrice": original_price,
            "description": description,
        }));
    }
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

fn success_data_string(response_json: &str, missing_message: &str) -> Result<String, String> {
    let response = parse_root(response_json)?;
    match success_data(&response)? {
        Some(Value::String(data)) if !data.trim().is_empty() => Ok(data),
        _ => Err(missing_message.to_string()),
    }
}

/// Mirrors `WalletResponseParser.parseOrderId`.
pub fn parse_order_id(response_json: &str) -> Result<String, String> {
    success_data_string(response_json, "创建订单响应缺少订单号")
}

/// Mirrors `WalletResponseParser.parsePaymentString`.
pub fn parse_payment_string(response_json: &str) -> Result<String, String> {
    success_data_string(response_json, "支付响应缺少支付参数")
}

/// Mirrors `WalletResponseParser.rechargeStatus`.
pub fn recharge_status(response_json: &str, order_id: &str) -> Result<i64, String> {
    let response = parse_root(response_json)?;
    let data = match success_data(&response)? {
        Some(Value::Object(map)) => map,
        _ => return Err("充值订单暂不可用，请稍后查询".to_string()),
    };
    let Some(bill) = data.get("bill").and_then(Value::as_object) else {
        return Err("充值订单暂不可用，请稍后查询".to_string());
    };
    if opt_string(bill, "id", "") != order_id {
        return Err("充值订单不匹配，请重新查询".to_string());
    }
    let status = opt_int(bill, "status", -1);
    if ![1, 2, 3, 4, 5, 9].contains(&status) {
        return Err("充值订单状态暂不可用，请稍后查询".to_string());
    }
    Ok(status)
}

/// Mirrors `AlipayResultParser.parse`; input is a JSON object of string
/// key/value pairs. Output is `{kind, message}`.
pub fn parse_alipay_result(result_json: &str) -> Result<String, String> {
    let root = parse_root(result_json)?;
    let status = opt_string(&root, "resultStatus", "");
    let memo = opt_string(&root, "memo", "");
    let (kind, message) = match status.as_str() {
        "9000" => ("SUCCESS", "充值成功".to_string()),
        "8000" | "6004" => ("PROCESSING", "支付结果确认中，请稍后刷新余额".to_string()),
        "6001" => ("CANCELLED", "已取消支付".to_string()),
        _ => (
            "FAILED",
            if memo.trim().is_empty() {
                "支付失败".to_string()
            } else {
                format!("支付失败：{memo}")
            },
        ),
    };
    Ok(json!({ "kind": kind, "message": message }).to_string())
}

/// Mirrors `ScoreExchangeParser.requestBody`.
pub fn score_request_body(endpoint_id: &str, score: i64) -> Result<String, String> {
    if endpoint_id.trim().is_empty() {
        return Err("Failed requirement.".to_string());
    }
    if score <= 0 || score % 100 != 0 {
        return Err("Failed requirement.".to_string());
    }
    Ok(json!({
        "ep": { "id": endpoint_id },
        "score": score,
        "type": 1,
    })
    .to_string())
}

/// Mirrors `ScoreExchangeParser.totalScore`.
pub fn score_total(unit_score: i64, quantity: i64, available: i64) -> Option<i64> {
    if unit_score != 100 && unit_score != 1000 {
        return None;
    }
    if quantity <= 0 {
        return None;
    }
    if quantity > available / unit_score {
        return None;
    }
    unit_score.checked_mul(quantity)
}

fn score_data(response_json: &str) -> Result<Map<String, Value>, String> {
    let response = parse_root(response_json)?;
    if opt_int(&response, "code", -1) != 0 {
        return Err("接口未返回成功结果".to_string());
    }
    match response.get("data").and_then(Value::as_object) {
        Some(map) => Ok(map.clone()),
        None => Err("接口响应缺少 data".to_string()),
    }
}

/// Mirrors `ScoreExchangeParser.availableScore`.
pub fn score_available(response_json: &str) -> Result<i64, String> {
    let data = score_data(response_json)?;
    let value = match data.get("score") {
        None | Some(Value::Null) => None,
        Some(Value::Number(n)) => n.as_i64(),
        Some(Value::String(s)) => s.parse::<i64>().ok(),
        Some(_) => None,
    };
    match value {
        Some(number) if number >= 0 => Ok(number),
        _ => Err("可用积分格式错误".to_string()),
    }
}

/// Mirrors `ScoreExchangeParser.billId`.
pub fn score_bill_id(response_json: &str) -> Result<String, String> {
    let data = score_data(response_json)?;
    let sn = opt_string(&data, "sn", "");
    if sn.trim().is_empty() || sn == "null" {
        Err("兑换响应缺少账单号".to_string())
    } else {
        Ok(sn)
    }
}

/// Mirrors `ScoreExchangeParser.isCompleted`.
pub fn score_is_completed(response_json: &str, expected_bill_id: &str) -> Result<bool, String> {
    let data = score_data(response_json)?;
    let Some(bill) = data.get("bill").and_then(Value::as_object) else {
        return Err("兑换账单缺失".to_string());
    };
    if opt_string(bill, "id", "") != expected_bill_id {
        return Err("兑换账单不匹配".to_string());
    }
    Ok(opt_int(bill, "status", -1) == 3)
}

/// Mirrors `WalletActivity.walletAccountKey`: phone, NUL, lower-case hex
/// SHA-256 of the app token. Used to detect whether the loaded account changed.
pub fn account_key(phone: &str, app_token: &str) -> String {
    format!(
        "{}\u{0000}{}",
        phone,
        crate::usage_ledger::fingerprint(app_token)
    )
}

/// Mirrors `WalletActivity`'s private `Account.displayName()`:
/// first non-blank of name/phone (returned as-is), else "当前账户".
pub fn account_display_name(name: Option<&str>, phone: Option<&str>) -> String {
    if let Some(name) = name {
        if !name.trim().is_empty() {
            return name.to_string();
        }
    }
    if let Some(phone) = phone {
        if !phone.trim().is_empty() {
            return phone.to_string();
        }
    }
    "当前账户".to_string()
}

/// Mirrors `WalletActivity`'s `Double.money()`:
/// `String.format(Locale.CHINA, "%.2f", value)`.
pub fn money_text(value: f64) -> String {
    format_half_up(value, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wallet(endpoint_id: &str, name: &str, owner_id: &str) -> Value {
        json!({
            "ep": {"id": endpoint_id, "name": name},
            "owner": {"id": owner_id}
        })
    }

    fn success_data(data: Value) -> String {
        json!({"code": 0, "data": data}).to_string()
    }

    fn parsed_wallets(response_json: &str) -> Vec<Value> {
        serde_json::from_str(&parse_wallets(response_json).unwrap()).unwrap()
    }

    #[test]
    fn wallets_are_deduplicated_by_endpoint_and_owner_and_prefer_total() {
        let mut primary = wallet("endpoint-1", "主钱包", "owner-1");
        primary["olCash"] = json!(12.5);
        primary["total"] = json!(99);
        primary["balance"] = json!(88);
        let mut duplicate = wallet("endpoint-1", "主钱包", "owner-1");
        duplicate["olCash"] = json!(10);
        let mut second = wallet("endpoint-2", "宿舍钱包", "owner-1");
        second["total"] = json!(7.25);
        second["balance"] = json!(5);
        let mut third = wallet("endpoint-3", "公共钱包", "owner-1");
        third["total"] = json!(0);
        third["balance"] = json!(4.5);
        let response = success_data(json!({"aw": primary, "eps": [duplicate, second, third]}));
        let wallets = parsed_wallets(&response);
        assert_eq!(3, wallets.len());
        assert_eq!("endpoint-1", wallets[0]["endpointId"]);
        assert_eq!(99.0, wallets[0]["balance"].as_f64().unwrap());
        assert_eq!("endpoint-2", wallets[1]["endpointId"]);
        assert_eq!(7.25, wallets[1]["balance"].as_f64().unwrap());
        assert_eq!("endpoint-3", wallets[2]["endpointId"]);
        assert_eq!(0.0, wallets[2]["balance"].as_f64().unwrap());
    }

    #[test]
    fn dashboard_balance_picks_matching_wallet_or_single_fallback() {
        let mut first = wallet("ep-1", "钱包一", "owner");
        first["total"] = json!(5.0);
        let mut second = wallet("ep-2", "钱包二", "owner");
        second["total"] = json!(2.0);
        let single = success_data(json!({"aw": first, "eps": [first]}));
        assert_eq!("5.0", dashboard_balance(&single, "unknown").unwrap());
        let multiple = success_data(json!({"aw": first, "eps": [first, second]}));
        assert_eq!("2.0", dashboard_balance(&multiple, "ep-2").unwrap());
        assert_eq!("null", dashboard_balance(&multiple, "unknown").unwrap());
        let empty = success_data(json!({}));
        assert_eq!("0.0", dashboard_balance(&empty, "any").unwrap());
    }

    #[test]
    fn products_parse_price_and_discount() {
        let response = success_data(json!([
            {"id": "product-1", "name": "充值 20 元", "curPrice": 20, "ogiPrice": 25, "desc": "赠送 5 元"},
            {"id": "product-2", "name": "充值 50 元", "curPrice": 50}
        ]));
        let products: Vec<Value> = serde_json::from_str(&parse_products(&response).unwrap()).unwrap();
        assert_eq!(2, products.len());
        assert_eq!(20.0, products[0]["price"].as_f64().unwrap());
        assert!(has_discount(products[0]["price"].as_f64().unwrap(), products[0]["originalPrice"].as_f64()));
        assert!(!has_discount(products[1]["price"].as_f64().unwrap(), products[1]["originalPrice"].as_f64()));
    }

    #[test]
    fn duplicate_face_value_without_extra_benefit_is_kept_once() {
        let response = success_data(json!([
            {"id": "product-1", "name": "充值20元", "curPrice": 20, "desc": "充值20元"},
            {"id": "product-2", "name": "充值 20.0 元", "curPrice": 20, "desc": "充值 20.0 元"}
        ]));
        let products: Vec<Value> = serde_json::from_str(&parse_products(&response).unwrap()).unwrap();
        assert_eq!(1, products.len());
        assert_eq!("product-1", products[0]["id"]);
        let name = products[0]["name"].as_str().unwrap();
        let description = products[0]["description"].as_str().unwrap();
        assert_eq!("充值20元", display_name(name));
        assert_eq!(None, display_description(name, description));
        assert_eq!(Some("赠送 5 元".to_string()), display_description("充值 20 元", "赠送 5 元"));
        assert_eq!(None, display_description("充值 20 元", " "));
        assert_eq!("充值20元", normalize_recharge_text("充值 20.0 元"));
        assert_eq!("20.05", normalize_recharge_text("20.05"));
        assert_eq!("20", normalize_recharge_text("20.00"));
        assert_eq!("20.5", normalize_recharge_text("20.0.5"));
    }

    #[test]
    fn order_id_and_payment_string_are_read_from_data() {
        assert_eq!("order-1", parse_order_id(&success_data(json!("order-1"))).unwrap());
        assert_eq!("signed-payment", parse_payment_string(&success_data(json!("signed-payment"))).unwrap());
        assert!(parse_order_id(&success_data(json!(" "))).is_err());
        assert!(parse_payment_string(&success_data(json!(123))).is_err());
    }

    #[test]
    fn recharge_status_validates_bill_identity_and_status() {
        let ok = success_data(json!({"bill": {"id": "order-1", "status": 3}}));
        assert_eq!(3, recharge_status(&ok, "order-1").unwrap());
        assert_eq!(1, recharge_status(&success_data(json!({"bill": {"id": "o", "status": 1}})), "o").unwrap());
        assert!(recharge_status(&ok, "other").is_err());
        assert!(recharge_status(&success_data(json!({"bill": {"id": "o", "status": 7}})), "o").is_err());
        assert!(recharge_status(&success_data(json!({})), "o").is_err());
        assert!(recharge_status(&success_data(json!(null)), "o").is_err());
    }

    #[test]
    fn alipay_results_distinguish_success_processing_cancel_and_failure() {
        let parse = |value: Value| -> (String, String) {
            let out: Value = serde_json::from_str(&parse_alipay_result(&value.to_string()).unwrap()).unwrap();
            (out["kind"].as_str().unwrap().to_string(), out["message"].as_str().unwrap().to_string())
        };
        assert_eq!(("SUCCESS".into(), "充值成功".into()), parse(json!({"resultStatus": "9000"})));
        assert_eq!(
            ("PROCESSING".into(), "支付结果确认中，请稍后刷新余额".into()),
            parse(json!({"resultStatus": "8000"}))
        );
        assert_eq!(("PROCESSING".into(), "支付结果确认中，请稍后刷新余额".into()), parse(json!({"resultStatus": "6004"})));
        assert_eq!(("CANCELLED".into(), "已取消支付".into()), parse(json!({"resultStatus": "6001"})));
        assert_eq!(("FAILED".into(), "支付失败：订单支付失败".into()), parse(json!({"resultStatus": "4000", "memo": "订单支付失败"})));
        assert_eq!(("FAILED".into(), "支付失败".into()), parse(json!({"resultStatus": "4000"})));
    }

    #[test]
    fn wallet_total_fallbacks() {
        let mut entry = wallet("endpoint-1", "主钱包", "owner-1");
        entry["olCash"] = json!(0);
        entry["olGift"] = json!(5);
        entry["total"] = json!(5);
        let response = success_data(json!({"aw": entry}));
        assert_eq!(5.0, parsed_wallets(&response)[0]["balance"].as_f64().unwrap());
        let mut entry = wallet("endpoint-1", "主钱包", "owner-1");
        entry["olCash"] = json!(3);
        let response = success_data(json!({"aw": entry}));
        assert_eq!(3.0, parsed_wallets(&response)[0]["balance"].as_f64().unwrap());
    }

    #[test]
    fn score_exchange_request_body_and_amounts() {
        for score in [100, 1000] {
            let body: Value = serde_json::from_str(&score_request_body("selected-wallet", score).unwrap()).unwrap();
            assert_eq!("selected-wallet", body["ep"]["id"]);
            assert_eq!(score, body["score"]);
            assert_eq!(1, body["type"]);
            assert!(body.get("count").is_none());
            assert!(score_request_body(" ", score).is_err());
        }
        assert!(score_request_body("w", 150).is_err());
        assert!(score_request_body("w", 0).is_err());
        assert_eq!(Some(200), score_total(100, 2, 5000));
        assert_eq!(Some(3000), score_total(1000, 3, 5000));
        assert_eq!(None, score_total(100, 0, 500));
        assert_eq!(None, score_total(100, -1, 500));
        assert_eq!(None, score_total(100, 6, 500));
        assert_eq!(None, score_total(1000, i32::MAX as i64, i32::MAX as i64));
        assert_eq!(Some(500), score_total(100, 5, 500));
    }

    #[test]
    fn score_available_bill_id_and_completion() {
        let response = success_data(json!({"score": "13315", "totalScore": "66595"}));
        assert_eq!(13315, score_available(&response).unwrap());
        assert!(score_available(&success_data(json!({}))).is_err());
        assert!(score_available(&success_data(json!({"score": -1}))).is_err());
        assert!(score_available(&json!({"code": -99}).to_string()).is_err());
        assert_eq!("bill-1", score_bill_id(&success_data(json!({"sn": "bill-1"}))).unwrap());
        assert!(score_bill_id(&json!({"code": -99}).to_string()).is_err());
        assert!(score_bill_id(&success_data(json!({}))).is_err());
        let bill = |status: i64| success_data(json!({"bill": {"id": "bill-1", "status": status}}));
        assert!(score_is_completed(&bill(3), "bill-1").unwrap());
        assert!(!score_is_completed(&bill(1), "bill-1").unwrap());
        assert!(score_is_completed(&bill(3), "different-bill").is_err());
        assert!(score_is_completed(&success_data(json!({})), "bill-1").is_err());
    }

    #[test]
    fn wallet_account_key_combines_phone_and_sha256_of_app_token() {
        let key = account_key("13800000000", "abc");
        assert_eq!(
            "13800000000\u{0000}ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            key
        );
        assert_eq!(
            format!("13800000000\u{0000}{}", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
            account_key("13800000000", "")
        );
        assert_ne!(account_key("13800000000", "token-a"), account_key("13800000000", "token-b"));
    }

    #[test]
    fn account_display_name_prefers_nonblank_name_then_phone_then_placeholder() {
        assert_eq!("小明", account_display_name(Some("小明"), Some("13800000000")));
        assert_eq!(" 小明 ", account_display_name(Some(" 小明 "), None));
        assert_eq!("13800000000", account_display_name(Some("   "), Some("13800000000")));
        assert_eq!("13800000000", account_display_name(None, Some("13800000000")));
        assert_eq!("当前账户", account_display_name(Some(""), Some("  ")));
        assert_eq!("当前账户", account_display_name(None, None));
    }

    #[test]
    fn money_text_matches_java_half_up_two_decimals() {
        assert_eq!("12.50", money_text(12.5));
        assert_eq!("0.00", money_text(0.0));
        assert_eq!("1000.00", money_text(1000.0));
        assert_eq!("2.68", money_text(2.675));
        assert_eq!("-2.50", money_text(-2.5));
        assert_eq!("-0.00", money_text(-0.004));
    }
}
