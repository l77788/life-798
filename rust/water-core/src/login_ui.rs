//! Login screen UI state derivation.
//!
//! Migrated from `LoginUiStateFactory` in `ui/LoginUiState.kt`.

use serde_json::{json, Map, Value};

fn opt_bool(obj: &Map<String, Value>, key: &str) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        _ => false,
    }
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

pub fn build_state(input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let input = value
        .as_object()
        .ok_or_else(|| "login ui input must be an object".to_string())?;
    let captcha_loaded = opt_bool(input, "captchaLoaded");
    let sms_sent = opt_bool(input, "smsSent");
    let phone = opt_string(input, "phone", "");
    let graph_code = opt_string(input, "graphCode", "");
    let sms_code = opt_string(input, "smsCode", "");

    let next_hint = if !captcha_loaded {
        "输入手机号并刷新图形验证码"
    } else if !sms_sent {
        "填写图形验证码并获取短信"
    } else {
        "填写短信验证码"
    };
    let phone_valid = phone.len() == 11
        && phone.starts_with('1')
        && phone.chars().skip(1).all(|c| c.is_ascii_digit());
    let can_load_captcha = phone_valid;
    let can_send_sms = captcha_loaded && !graph_code.trim().is_empty();
    let can_login = sms_sent && !sms_code.trim().is_empty();
    let state = json!({
        "platformTitle": "App 账号登录",
        "platformDescription": "接水、钱包和积分任务共用这项登录",
        "actionLabel": "完成登录",
        "nextHint": next_hint,
        "canLoadCaptcha": can_load_captcha,
        "canSendSms": can_send_sms,
        "canLogin": can_login,
    });
    Ok(state.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn state(captcha: bool, sms: bool, phone: &str, graph: &str, code: &str) -> Value {
        let input = json!({
            "platform": "APP",
            "captchaLoaded": captcha,
            "smsSent": sms,
            "phone": phone,
            "graphCode": graph,
            "smsCode": code,
        });
        serde_json::from_str(&build_state(&input.to_string()).unwrap()).unwrap()
    }

    #[test]
    fn both_platforms_point_to_app_account_login() {
        let out = state(false, false, "13800000000", "", "");
        assert_eq!("App 账号登录", out["platformTitle"]);
        assert_eq!("接水、钱包和积分任务共用这项登录", out["platformDescription"]);
        assert_eq!("完成登录", out["actionLabel"]);
        assert_eq!(true, out["canLoadCaptcha"]);
        assert_eq!(false, out["canSendSms"]);
        assert_eq!(false, out["canLogin"]);
    }

    #[test]
    fn hints_follow_the_verification_steps() {
        assert_eq!(
            "输入手机号并刷新图形验证码",
            state(false, false, "13800000000", "", "")["nextHint"]
        );
        assert_eq!(
            "填写图形验证码并获取短信",
            state(true, false, "13800000000", "1234", "")["nextHint"]
        );
        assert_eq!(
            "填写短信验证码",
            state(true, true, "13800000000", "1234", "1234")["nextHint"]
        );
    }

    #[test]
    fn invalid_phone_cannot_load_captcha() {
        let out = state(false, false, "123", "", "");
        assert_eq!(false, out["canLoadCaptcha"]);
        assert_eq!(false, out["canSendSms"]);
        assert_eq!(false, out["canLogin"]);
    }

    #[test]
    fn blank_codes_block_sms_and_login() {
        let no_graph = state(true, false, "13800000000", "", "");
        let no_sms = state(true, true, "13800000000", "1234", "");
        let ready = state(true, true, "13800000000", "1234", "5678");
        assert_eq!(false, no_graph["canSendSms"]);
        assert_eq!(false, no_sms["canLogin"]);
        assert_eq!(true, ready["canLogin"]);
        assert_eq!(true, ready["canSendSms"]);
    }
}

