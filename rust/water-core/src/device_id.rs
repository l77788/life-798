//! Device number extraction from QR links, URLs and manual input.
//!
//! Migrated from `DeviceIdParser.kt`.

use regex::Regex;
use std::sync::OnceLock;
use url::Url;

const EXPLICIT_PATH_MARKERS: [&str; 7] = [
    "device", "devices", "did", "bind", "binding", "q", "qr",
];

fn device_key_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?i)(?:[?&#;,\s{]|^)["']?(?:did|deviceId|device_id|id)["']?\s*(?:=|:)\s*["']?([^&#/,\s}"']+)"#,
        )
        .expect("valid device key regex")
    })
}

fn strong_device_id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\d{8,32}$").expect("valid strong id regex"))
}

fn flexible_device_id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^[A-Za-z0-9][A-Za-z0-9_-]{5,63}$").expect("valid flexible id regex")
    })
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Java `URLDecoder.decode(value, "UTF-8")` compatible decoding. Returns
/// `None` when the input contains an invalid escape or invalid UTF-8, which
/// mirrors the Kotlin `runCatching { ... }.getOrDefault(value)` fallback.
pub(crate) fn url_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' => {
                if index + 2 >= bytes.len() {
                    return None;
                }
                let high = hex_value(bytes[index + 1])?;
                let low = hex_value(bytes[index + 2])?;
                out.push(high * 16 + low);
                index += 3;
            }
            other => {
                out.push(other);
                index += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

fn decode_or_original(value: &str) -> String {
    url_decode(value).unwrap_or_else(|| value.to_string())
}

fn is_strong_device_id(value: &str) -> bool {
    strong_device_id_regex().is_match(value)
}

fn is_flexible_device_id(value: &str) -> bool {
    flexible_device_id_regex().is_match(value) && value.chars().any(|c| c.is_ascii_digit())
}

fn extract_from_url_path(value: &str) -> Option<String> {
    let url = Url::parse(value).ok()?;
    let scheme = url.scheme().to_lowercase();
    if scheme != "http" && scheme != "https" && scheme != "ilife" {
        return None;
    }
    let segments: Vec<String> = url
        .path()
        .split('/')
        .map(decode_or_original)
        .map(|segment| segment.trim().to_string())
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.is_empty() {
        return None;
    }
    let host = url.host_str().unwrap_or("").to_lowercase();
    if host == "hnkzy.com" || host.ends_with(".hnkzy.com") {
        if let Some(found) = segments.iter().rev().find(|segment| is_strong_device_id(segment)) {
            return Some(found.clone());
        }
    }
    let marker_index = segments.iter().rposition(|segment| {
        let lower = segment.to_lowercase();
        EXPLICIT_PATH_MARKERS.contains(&lower.as_str())
    });
    if let Some(marker_index) = marker_index {
        if let Some(found) = segments[marker_index + 1..]
            .iter()
            .rev()
            .find(|segment| is_flexible_device_id(segment))
        {
            return Some(found.clone());
        }
    }
    segments
        .last()
        .filter(|segment| is_strong_device_id(segment))
        .cloned()
}

fn remove_surrounding(value: &str, delimiter: &str) -> String {
    if value.len() >= delimiter.len() * 2
        && value.starts_with(delimiter)
        && value.ends_with(delimiter)
    {
        value[delimiter.len()..value.len() - delimiter.len()].to_string()
    } else {
        value.to_string()
    }
}

/// Mirrors `DeviceIdParser.normalize`.
pub fn normalize(raw: &str) -> String {
    let input = raw.trim();
    if input.is_empty() {
        return String::new();
    }
    let decoded = decode_or_original(input);
    let from_key = device_key_regex()
        .captures(&decoded)
        .and_then(|captures| captures.get(1))
        .map(|matched| matched.as_str().to_string());
    let from_path = if from_key.is_none() {
        extract_from_url_path(&decoded)
    } else {
        None
    };
    let mut result = from_key
        .or(from_path)
        .unwrap_or_else(|| decoded.clone());
    result = result.trim().to_string();
    result = remove_surrounding(&result, "\"");
    result = remove_surrounding(&result, "'");
    if let Some(stripped) = result.strip_prefix("did:") {
        result = stripped.to_string();
    }
    if let Some(stripped) = result.strip_prefix("DID:") {
        result = stripped.to_string();
    }
    result.chars().take(160).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG_ID: &str = "123456789012345";

    #[test]
    fn keeps_plain_device_id() {
        assert_eq!("device-001", normalize("  device-001  "));
    }

    #[test]
    fn extracts_device_id_from_qr_link() {
        assert_eq!(
            "device-001",
            normalize("https://example.test/device?deviceId=device-001&source=qr")
        );
    }

    #[test]
    fn extracts_from_hnkzy_links() {
        assert_eq!(
            LONG_ID,
            normalize(&format!(
                "https://cloud.hnkzy.com/h5/?atype=1&id={LONG_ID}#/pages/app/index"
            ))
        );
        assert_eq!(
            LONG_ID,
            normalize(&format!("https://i.hnkzy.com/q/1/{LONG_ID}"))
        );
    }

    #[test]
    fn extracts_from_known_device_path_and_generic_path() {
        assert_eq!(
            "A-123456",
            normalize("https://example.test/devices/A-123456")
        );
        assert_eq!(
            LONG_ID,
            normalize(&format!("https://example.test/share/{LONG_ID}"))
        );
    }

    #[test]
    fn extracts_from_json_payload_and_encoded_qr_link() {
        assert_eq!(
            LONG_ID,
            normalize(&format!(r#"{{"device_id":"{LONG_ID}","type":1}}"#))
        );
        assert_eq!(
            "A-123",
            normalize("ilife://bind?did=A-123%26ignored")
        );
    }

    #[test]
    fn does_not_treat_ordinary_short_path_segment_as_device_id() {
        assert_eq!(
            "https://example.test/q/1/help",
            normalize("https://example.test/q/1/help")
        );
    }

    #[test]
    fn strips_prefix_quotes_and_caps_length() {
        assert_eq!("ABC123", normalize("did:'ABC123'"));
        let long = "a".repeat(200);
        assert_eq!(160, normalize(&long).chars().count());
        assert_eq!("", normalize("   "));
        assert_eq!("bad%ZZ", normalize("bad%ZZ"));
    }
}
