//! Token validity classification from server response codes.

use serde_json::Value;

fn response_code(json_text: &str) -> i64 {
    if json_text.trim().is_empty() {
        return -999;
    }
    let Ok(value) = serde_json::from_str::<Value>(json_text) else {
        return -999;
    };
    let Some(code) = value.get("code") else {
        return -999;
    };
    match code {
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|f| f as i64))
            .unwrap_or(-999),
        Value::String(text) => text.trim().parse::<i64>().unwrap_or(-999),
        _ => -999,
    }
}

pub fn from_json(json_text: &str) -> &'static str {
    match response_code(json_text) {
        0 => "VALID",
        -99 => "EXPIRED",
        -98 => "LIMITED",
        _ => "FAILED",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_valid_expired_limited_and_failed() {
        assert_eq!("VALID", from_json(r#"{"code":0}"#));
        assert_eq!("EXPIRED", from_json(r#"{"code":-99}"#));
        assert_eq!("LIMITED", from_json(r#"{"code":-98}"#));
        assert_eq!("FAILED", from_json(r#"{"code":-1}"#));
        assert_eq!("FAILED", from_json(""));
        assert_eq!("FAILED", from_json("{}"));
    }
}

