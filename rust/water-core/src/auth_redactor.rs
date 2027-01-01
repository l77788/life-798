//! Diagnostic log redaction and JSON summary rendering.
//!
//! Migrated from `AuthRedactor.kt`. The optional verbose-mode `tagger` stays
//! in Kotlin (`AuthRedactor.tagFor`) and is invoked through a callback.

use fancy_regex::Regex;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::OnceLock;

const MAX_BODY_CHARS: usize = 8192;
const MAX_RENDERED_CHARS: usize = 2000;
const MAX_OBJECT_KEYS: usize = 40;
const MAX_ARRAY_ITEMS: usize = 5;
const MAX_LEAF_CHARS: usize = 200;

/// 脱敏规则版本，与 `AuthRedactor.VERSION` 保持一致。
pub const VERSION: i32 = 2;

const SENSITIVE_KEY_LIST: [&str; 58] = [
    // 凭证
    "token", "refreshtoken", "accesstoken", "idtoken", "sessionid",
    "authcode", "opencode", "password", "passwd", "sign",
    "authorization", "cookie", "openid", "unionid",
    // 身份标识
    "uid", "eid", "un", "pn", "phone", "phonenumber", "mobile", "pkpn",
    "idcard", "realname", "name", "nickname", "img", "avatar",
    "did", "id", "oid", "deviceid", "devid", "devicecode", "cardno", "cardid", "sn",
    // 位置与企业信息
    "ip", "addr", "address", "city", "dist", "district", "detail",
    "geo", "coordinates", "lat", "lng", "latitude", "longitude",
    "abbr", "contact", "school", "org", "company", "location", "loc", "ep",
];

fn sensitive_keys() -> &'static HashSet<&'static str> {
    static KEYS: OnceLock<HashSet<&'static str>> = OnceLock::new();
    KEYS.get_or_init(|| SENSITIVE_KEY_LIST.into_iter().collect())
}

const SAFE_QUERY_KEYS: [&str; 5] = ["s", "page", "size", "hascount", "type"];

type Tagger<'a> = Option<&'a mut dyn FnMut(&str) -> Option<String>>;

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid redaction regex")
}

fn id_card() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"(?<![0-9Xx])[0-9]{17}[0-9Xx](?![0-9Xx])"))
}

fn phone() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"(?<![0-9])1[3-9][0-9]{9}(?![0-9])"))
}

fn masked_phone() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"(?<![0-9])[0-9]{3}\*{2,}[0-9]{2,4}(?![0-9])"))
}

fn ipv4() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"(?<![0-9.])(?:[0-9]{1,3}\.){3}[0-9]{1,3}(?![0-9.])"))
}

fn geo_pair() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"[0-9]{1,3}\.[0-9]{4,}\s*,\s*[0-9]{1,3}\.[0-9]{4,}"))
}

fn code_after_keyword() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"(验证码|校验码|动态码|短信码)([^0-9]{0,8})([0-9]{4,8})"))
}

fn paren() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"[（(]([^（）()]{1,80})[）)]"))
}

fn address_hint() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| regex(r"楼|栋|室|层|校|院|路|街|号|区|县|市|省|镇|村|小区|宿舍|公寓|公司|集团"))
}

pub fn is_sensitive_key(key: &str) -> bool {
    sensitive_keys().contains(key.to_lowercase().as_str())
}

pub fn is_sensitive_path(path: &str) -> bool {
    !path.is_empty() && path.split('.').any(is_sensitive_key)
}

fn take_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

pub fn redact(value: &str, tagger: &mut Tagger) -> String {
    if value.is_empty() {
        return "<empty>".to_string();
    }
    let tag = match tagger.as_mut() {
        Some(function) => function(value),
        None => None,
    };
    let length = value.chars().count();
    match tag {
        Some(tag) => format!("<redacted len={length} tag={tag}>"),
        None => format!("<redacted len={length}>"),
    }
}

fn replace_matches<F>(re: &Regex, text: &str, mut replacement: F) -> String
where
    F: FnMut(&fancy_regex::Captures) -> String,
{
    let mut out = String::new();
    let mut last = 0usize;
    for captures in re.captures_iter(text) {
        let Ok(captures) = captures else { break };
        let Some(matched) = captures.get(0) else { continue };
        if matched.start() < last {
            continue;
        }
        out.push_str(&text[last..matched.start()]);
        out.push_str(&replacement(&captures));
        last = matched.end();
    }
    out.push_str(&text[last..]);
    out
}

pub fn scrub_free_text(text: &str, tagger: &mut Tagger) -> String {
    let mut out = replace_matches(id_card(), text, |caps| {
        let value = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        redact(value, tagger)
    });
    out = replace_matches(phone(), &out, |caps| {
        let value = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        redact(value, tagger)
    });
    out = replace_matches(masked_phone(), &out, |caps| {
        let value = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        redact(value, tagger)
    });
    out = replace_matches(ipv4(), &out, |caps| {
        let value = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        redact(value, tagger)
    });
    out = replace_matches(geo_pair(), &out, |caps| {
        let value = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        redact(value, tagger)
    });
    out = replace_matches(code_after_keyword(), &out, |caps| {
        let keyword = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let separator = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let code = caps.get(3).map(|m| m.as_str()).unwrap_or("");
        format!("{keyword}{separator}{}", redact(code, tagger))
    });
    replace_matches(paren(), &out, |caps| {
        let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        if address_hint().is_match(inner).unwrap_or(false) {
            format!("({})", redact(inner, tagger))
        } else {
            caps.get(0).map(|m| m.as_str()).unwrap_or("").to_string()
        }
    })
}

pub fn mask_url(url: &str, tagger: &mut Tagger) -> String {
    let Some(q) = url.find('?') else {
        return url.to_string();
    };
    let path = &url[..q];
    let query = &url[q + 1..];
    let masked: Vec<String> = query
        .split('&')
        .map(|pair| match pair.find('=') {
            None => pair.to_string(),
            Some(eq) => {
                let name = &pair[..eq];
                let value = &pair[eq + 1..];
                if SAFE_QUERY_KEYS.contains(&name.to_lowercase().as_str()) {
                    format!("{name}={value}")
                } else {
                    format!("{name}={}", redact(value, tagger))
                }
            }
        })
        .collect();
    format!("{path}?{}", masked.join("&"))
}

fn render(value: &Value, path: &str, tagger: &mut Tagger) -> String {
    match value {
        Value::Object(map) => {
            let mut parts: Vec<String> = Vec::new();
            let mut seen = 0usize;
            for (key, child) in map {
                if seen >= MAX_OBJECT_KEYS {
                    parts.push(format!("…+{}", map.len() - seen));
                    break;
                }
                seen += 1;
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                parts.push(format!("{key}={}", render(child, &child_path, tagger)));
            }
            format!("{{{}}}", parts.join(", "))
        }
        Value::Array(items) => {
            let n = items.len();
            let mut parts: Vec<String> = Vec::new();
            for item in items.iter().take(MAX_ARRAY_ITEMS) {
                parts.push(render(item, path, tagger));
            }
            if n > MAX_ARRAY_ITEMS {
                parts.push(format!("...+{}", n - MAX_ARRAY_ITEMS));
            }
            format!("[{}]", parts.join(", "))
        }
        Value::Null => {
            // Kotlin 侧 JSONObject.NULL 走通用分支：敏感路径按 "null" 脱敏。
            if is_sensitive_path(path) {
                redact("null", tagger)
            } else {
                scratch_leaf("null", tagger)
            }
        }
        other => {
            let text = match other {
                Value::String(s) => s.clone(),
                Value::Bool(b) => b.to_string(),
                Value::Number(n) => n.to_string(),
                _ => other.to_string(),
            };
            if is_sensitive_path(path) {
                redact(&text, tagger)
            } else {
                scratch_leaf(&text, tagger)
            }
        }
    }
}

fn scratch_leaf(text: &str, tagger: &mut Tagger) -> String {
    let scrubbed = scrub_free_text(text, tagger);
    let length = scrubbed.chars().count();
    if length > MAX_LEAF_CHARS {
        format!("{}…(len={length})", take_chars(&scrubbed, MAX_LEAF_CHARS))
    } else {
        scrubbed
    }
}

/// Mirrors `AuthRedactor.summarize`.
pub fn summarize(body: &str, tagger: &mut Tagger) -> String {
    if body.trim().is_empty() {
        return "(empty)".to_string();
    }
    let parsed: Option<Value> = serde_json::from_str::<Value>(body)
        .ok()
        .filter(|value| value.is_object() || value.is_array());
    if let Some(value) = parsed {
        let rendered = render(&value, "", tagger);
        let rendered = scrub_free_text(&rendered, tagger);
        let length = rendered.chars().count();
        return if length > MAX_RENDERED_CHARS {
            format!(
                "{}…(len={length})",
                take_chars(&rendered, MAX_RENDERED_CHARS)
            )
        } else {
            rendered
        };
    }
    let text = if body.chars().count() > MAX_BODY_CHARS {
        take_chars(body, MAX_BODY_CHARS)
    } else {
        body.to_string()
    };
    let scrubbed = scrub_free_text(&text, tagger);
    let scrubbed_length = scrubbed.chars().count();
    let shown = if scrubbed_length > MAX_RENDERED_CHARS {
        format!("{}…", take_chars(&scrubbed, MAX_RENDERED_CHARS))
    } else {
        scrubbed
    };
    format!("(non-json len={}) {shown}", body.chars().count())
}

/// Mirrors `AccountsScreen.maskToken`: hide the middle of a login token for
/// on-screen display; blank values read "未登录", short tokens are fully masked.
pub fn mask_token(token: &str) -> String {
    if token.trim().is_empty() {
        return "未登录".to_string();
    }
    let chars: Vec<char> = token.chars().collect();
    if chars.len() <= 8 {
        return "••••••••".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}••••••••{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn summarize_plain(body: &str) -> String {
        let mut tagger: Tagger = None;
        summarize(body, &mut tagger)
    }

    #[test]
    fn login_response_keeps_field_names_but_hides_values() {
        let token = "eyJhbGciOiJIUzI1NiJ9.fake-token-value-for-test";
        let phone = "13800001234";
        let body = json!({
            "code": 0, "msg": "成功",
            "data": {"al": {
                "token": token, "uid": "1234567890", "eid": "abcdef1234",
                "refreshToken": "refresh-value-should-be-hidden",
                "expiresIn": 259200, "phone": phone
            }}
        })
        .to_string();
        let summary = summarize_plain(&body);
        assert!(summary.contains("refreshToken"));
        assert!(summary.contains("expiresIn"));
        assert!(summary.contains("token="));
        assert!(summary.contains("code=0"));
        assert!(summary.contains("msg=成功"));
        assert!(summary.contains("expiresIn=259200"));
        assert!(!summary.contains(token));
        assert!(!summary.contains(phone));
        assert!(!summary.contains("1234567890"));
        assert!(!summary.contains("abcdef1234"));
        assert!(!summary.contains("refresh-value-should-be-hidden"));
        assert!(summary.contains(&format!("len={}", token.chars().count())));
        assert!(!summary.contains("sha256="));
        assert!(!summary.contains("tag="));
    }

    #[test]
    fn login_request_hides_phone_and_sms_but_keeps_cid() {
        let body = json!({
            "openCode": "", "authCode": "654321", "un": "13800001234",
            "cid": "drinkwaterapp123456789"
        })
        .to_string();
        let summary = summarize_plain(&body);
        assert!(summary.contains("un="));
        assert!(summary.contains("authCode="));
        assert!(summary.contains("openCode=<empty>"));
        assert!(summary.contains("drinkwaterapp123456789"));
        assert!(!summary.contains("13800001234"));
        assert!(!summary.contains("654321"));
    }

    #[test]
    fn query_signature_is_masked_but_parameter_name_is_kept() {
        let masked = mask_url(
            "https://i.ilife798.com/api/v1/acc/score/score-send?sign=deadbeefcafe&s=true",
            &mut None,
        );
        assert!(masked.starts_with("https://i.ilife798.com/api/v1/acc/score/score-send?sign="));
        assert!(masked.contains("s=true"));
        assert!(!masked.contains("deadbeefcafe"));
        let masked = mask_url("https://x/api?phone=13800001234&page=0", &mut None);
        assert!(!masked.contains("13800001234"));
        assert!(masked.contains("page=0"));
        assert!(masked.contains("phone=<redacted"));
    }

    #[test]
    fn non_json_body_is_shown_but_scrubbed() {
        let summary = summarize_plain(
            "EXCEPTION UnknownHostException: Unable to resolve host for 13800001234",
        );
        assert!(!summary.contains("13800001234"));
        assert!(summary.contains("non-json"));
        assert!(summary.contains("UnknownHostException"));
        assert_eq!("(empty)", summarize_plain("  "));
    }

    #[test]
    fn timestamp_is_not_mistaken_for_phone() {
        let summary = summarize_plain(r#"{"ctime":1761234567890,"refId":1761234567890123}"#);
        assert!(summary.contains("ctime=1761234567890"));
        assert!(summary.contains("1761234567890123"));
    }

    #[test]
    fn masked_phone_ip_and_geo_are_scrubbed() {
        let text = "pkPn=138******99 ip=203.0.113.9 geo={coordinates=[123.4567000,45.6789000]}";
        let scrubbed = scrub_free_text(text, &mut None);
        assert!(!scrubbed.contains("138******99"));
        assert!(!scrubbed.contains("203.0.113.9"));
        assert!(!scrubbed.contains("123.4567000"));
        assert!(!scrubbed.contains("45.6789000"));
    }

    #[test]
    fn address_and_company_inside_parentheses_are_scrubbed() {
        let text = "msg=管线/饮水机设备(示例校区A栋101室)消费 abbr=(示例科技有限公司)";
        let scrubbed = scrub_free_text(text, &mut None);
        assert!(!scrubbed.contains("示例校区A栋101室"));
        assert!(!scrubbed.contains("示例科技有限公司"));
        assert!(scrub_free_text("(非json len=108)", &mut None).contains("非json len=108"));
    }

    #[test]
    fn nested_location_path_is_redacted() {
        let body = json!({
            "code": 0, "data": {
                "addr": {"city": "示例市", "detail": "示例大学"},
                "aw": {"ep": {"abbr": "示例公司"}}
            }
        })
        .to_string();
        let summary = summarize_plain(&body);
        assert!(!summary.contains("示例市"));
        assert!(!summary.contains("示例大学"));
        assert!(!summary.contains("示例公司"));
    }

    #[test]
    fn nested_arrays_and_unknown_keys_are_handled() {
        let token = "eyJhbGciOiJIUzI1NiJ9.fake-token-value-for-test";
        let body = json!({
            "code": -99, "msg": "登录已过期",
            "data": [{"token": token}, {"token": token}]
        })
        .to_string();
        let summary = summarize_plain(&body);
        assert!(summary.contains("code=-99"));
        assert!(summary.contains("登录已过期"));
        assert!(!summary.contains(token));
    }

    #[test]
    fn sensitive_key_matching_is_case_insensitive() {
        assert!(is_sensitive_key("Token"));
        assert!(is_sensitive_key("REFRESHTOKEN"));
        assert!(is_sensitive_key("phoneNumber"));
        assert!(!is_sensitive_key("code"));
        assert!(!is_sensitive_key("msg"));
        assert!(is_sensitive_path("a.b.Token"));
        assert!(!is_sensitive_path(""));
    }

    #[test]
    fn phone_and_sms_echoed_in_message_are_scrubbed() {
        let body = json!({"code": -1, "msg": "验证码已发送至 13800001234，请查收"}).to_string();
        let summary = summarize_plain(&body);
        assert!(!summary.contains("13800001234"));
        assert!(summary.contains("验证码已发送至"));
        assert!(summary.contains("<redacted"));
        let body = json!({"code": 0, "msg": "短信验证码 654321 已发送"}).to_string();
        let summary = summarize_plain(&body);
        assert!(!summary.contains("654321"));
        assert!(summary.contains("<redacted"));
    }

    #[test]
    fn free_text_scrubber_catches_id_card_and_phone() {
        let scrubbed = scrub_free_text("联系人 13800001234 证件 11010119900307123X", &mut None);
        assert!(!scrubbed.contains("13800001234"));
        assert!(!scrubbed.contains("11010119900307123X"));
    }

    #[test]
    fn default_redaction_reveals_only_length() {
        let token = "eyJhbGciOiJIUzI1NiJ9.fake-token-value-for-test";
        let a = redact(token, &mut None);
        let b = redact(token, &mut None);
        let different = format!("{}X", &token[..token.len() - 1]);
        assert_eq!(a, b);
        assert_eq!(a, redact(&different, &mut None));
        assert!(a.starts_with("<redacted len="));
        assert!(!a.contains("tag="));
        assert!(!a.contains("sha256="));
        assert_eq!("<empty>", redact("", &mut None));
    }

    #[test]
    fn tagger_adds_stable_short_tag_only_in_verbose_mode() {
        let mut tagger = |_value: &str| Some("a7f3c9d2".to_string());
        let token = "eyJhbGciOiJIUzI1NiJ9.fake-token-value-for-test";
        let a = redact(token, &mut Some(&mut tagger));
        let b = redact(&format!("{token}x"), &mut Some(&mut tagger));
        assert!(a.contains("tag=a7f3c9d2"));
        assert!(!a.contains(token));
        assert!(b.contains("tag=a7f3c9d2"));
    }

    #[test]
    fn large_body_is_parsed_before_truncation() {
        let token = "eyJhbGciOiJIUzI1NiJ9.fake-token-value-for-test";
        let big = "x".repeat(20000);
        let body = json!({
            "code": 0, "msg": big,
            "data": {"token": token, "expiresIn": 259200}
        })
        .to_string();
        assert!(body.len() > 8192);
        let summary = summarize_plain(&body);
        assert!(summary.contains("code=0"));
        assert!(summary.contains("token="));
        assert!(summary.contains("expiresIn=259200"));
        assert!(!summary.contains("non-json"));
        assert!(!summary.contains(token));
    }

    #[test]
    fn device_identifiers_are_redacted() {
        let body: Value = serde_json::from_str(
            r#"{"data":{"did":"device-abc-123456","id":"9876543210","oid":"oid-value-xyz","deviceId":"dev-000111"}}"#,
        )
        .unwrap();
        let summary = summarize_plain(&body.to_string());
        assert!(!summary.contains("device-abc-123456"));
        assert!(!summary.contains("9876543210"));
        assert!(!summary.contains("oid-value-xyz"));
        assert!(!summary.contains("dev-000111"));
        assert!(summary.contains("did="));
        assert!(summary.contains("oid="));
    }

    #[test]
    fn mask_token_blanks_short_tokens_and_reveals_only_outer_four_chars() {
        assert_eq!("未登录", mask_token(""));
        assert_eq!("未登录", mask_token("   \t"));
        assert_eq!("••••••••", mask_token("12345678"));
        assert_eq!("••••••••", mask_token("short"));
        assert_eq!("1234••••••••6789", mask_token("123456789"));
        let masked = mask_token("eyJhbGciOiJIUzI1NiJ9.fake-token-value-for-test");
        assert_eq!("eyJh••••••••test", masked);
        assert!(!masked.contains("fake-token"));
    }
}
