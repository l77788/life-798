//! Official App-channel request signatures (login / device start-stop / score).

use crate::crypto::take_last_chars;
use crate::oct::oct_sign;

pub const LOGIN: &str = "/api/v1/acc/login";
pub const START: &str = "/api/v1/dev/start";
pub const END: &str = "/api/v1/dev/end";
pub const SCORE: &str = "/api/v1/acc/score/score-send";

fn bucket_seconds(time_ms: i64) -> i64 {
    (time_ms / 30_000) * 30
}

/// Java `URLEncoder.encode(value, "UTF-8")` compatible encoder.
pub fn java_url_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'*' | b'_' => {
                out.push(*byte as char)
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// SMS login signature: `authCode={code}&un={phone}`.
pub fn login(phone: &str, sms_code: &str, time_ms: i64) -> String {
    let bucket = bucket_seconds(time_ms);
    let payload = format!("authCode={sms_code}&un={phone}");
    oct_sign(&payload, phone, LOGIN, bucket)
}

/// Device start/stop signature. Returns `None` when identity or server time is
/// incomplete, mirroring `ProtocolSign.device`.
pub fn device(
    query_json: &str,
    token: &str,
    uid: &str,
    endpoint: &str,
    server_time_ms: i64,
) -> Option<String> {
    let token_ok = token.chars().count() >= 8 && token.bytes().all(|b| (0x21..=0x7e).contains(&b));
    if server_time_ms <= 0 || !token_ok || uid.chars().count() < 8 || uid.trim().is_empty() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(query_json).ok()?;
    let object = value.as_object()?;
    let mut entries: Vec<(&String, &serde_json::Value)> = object.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));

    let mut parts: Vec<String> = Vec::with_capacity(entries.len());
    for (key, raw) in entries {
        let text = match raw {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Null => String::new(),
            other => other.to_string(),
        };
        if key == "args" {
            if !text.trim().is_empty() {
                parts.push(format!("args={}", java_url_encode(&text)));
            }
        } else {
            parts.push(format!("{key}={text}"));
        }
    }
    let normalized = parts.join("&");
    let bucket = bucket_seconds(server_time_ms);
    let payload = format!(
        "{normalized}{bucket}{}{}",
        take_last_chars(token, 8),
        take_last_chars(uid, 8)
    );
    Some(oct_sign(&payload, token, endpoint, bucket))
}

/// App-channel score-send signature. Validation mirrors Kotlin `require`.
pub fn score(ad_id: &str, token: &str, uid: &str, server_time_ms: i64) -> Result<String, &'static str> {
    if ad_id.trim().is_empty() || ad_id.chars().any(|c| c.is_control()) {
        return Err("缺少任务标识");
    }
    if token.chars().count() < 8 || uid.chars().count() < 8 {
        return Err("缺少账号标识");
    }
    if server_time_ms <= 0 {
        return Err("缺少服务端时间");
    }
    let mut fields: Vec<&str> = ad_id.split('&').collect();
    fields.sort_by(|a, b| a.split('=').next().unwrap_or("").cmp(b.split('=').next().unwrap_or("")));
    let normalized = fields.join("&");
    let bucket = bucket_seconds(server_time_ms);
    let payload = format!(
        "{normalized}{bucket}{}{}",
        take_last_chars(token, 8),
        take_last_chars(uid, 8)
    );
    Ok(oct_sign(&payload, token, SCORE, bucket))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_matches_verified_vectors_across_bucket_boundary() {
        assert_eq!(
            "ffd2ec0bdb0b09d19c65989bf9ab6608",
            login("10000000000", "123456", 1_794_395_790_000)
        );
        assert_eq!(
            "a9a58907570ff8101e74c9ba38a511f1",
            login("10012345678", "001234", 1_794_395_819_999)
        );
        assert_eq!(
            "daa007d403aee4542961d9c93b03be3a",
            login("10012345678", "001234", 1_794_395_820_000)
        );
    }

    #[test]
    fn device_start_sorts_keys_and_skips_blank_args() {
        let query = r#"{"did":"fixture-1","upgrade":"true","ptype":"91","args":"模式 A+B & = >","rcp":"false","cnt":"1"}"#;
        assert_eq!(
            Some("07f5cc946073de9db69f558388cd93a6".to_string()),
            device(query, "abcdefghijklmnop", "owner-0123456789", START, 1_792_944_010_000)
        );
    }

    #[test]
    fn device_end_changes_at_next_window() {
        let query = r#"{"did":"fixture-1","rcp":"false"}"#;
        assert_eq!(
            Some("5652e6e06130bded2b187ea47f16bae7".to_string()),
            device(query, "abcdefghijklmnop", "owner-0123456789", END, 1_792_944_029_999)
        );
        assert_eq!(
            Some("8a75b673e4b108b12390d71256cf911a".to_string()),
            device(query, "abcdefghijklmnop", "owner-0123456789", END, 1_792_944_030_000)
        );
    }

    #[test]
    fn device_refuses_missing_identity_or_server_time() {
        let query = r#"{"did":"fixture-1","rcp":"false"}"#;
        assert_eq!(None, device(query, "abcdefghijklmnop", "owner-0123456789", END, 0));
        assert_eq!(None, device(query, "short", "owner-0123456789", END, 1_792_944_010_000));
        assert_eq!(None, device(query, "abcdefghijklmnop", "short", END, 1_792_944_010_000));
    }

    #[test]
    fn app_score_changes_when_server_window_changes() {
        let earlier = score("DAILY_CHECK_IN", "prefix-tokenEND", "prefix-user-END", 629_999).unwrap();
        let later = score("DAILY_CHECK_IN", "prefix-tokenEND", "prefix-user-END", 630_000).unwrap();
        assert_eq!(32, earlier.len());
        assert_ne!(earlier, later);
    }

    #[test]
    fn score_validation_matches_kotlin_require_messages() {
        assert_eq!(Err("缺少任务标识"), score(" ", "12345678", "12345678", 1));
        assert_eq!(Err("缺少账号标识"), score("x", "short", "12345678", 1));
        assert_eq!(Err("缺少服务端时间"), score("x", "12345678", "12345678", 0));
    }

    #[test]
    fn url_encoder_matches_java_url_encoder() {
        assert_eq!("A%2BB%26%3D+%3E", java_url_encode("A+B&= >"));
        assert_eq!("+%E6%A8%A1%E5%BC%8F", java_url_encode(" 模式"));
    }
}
