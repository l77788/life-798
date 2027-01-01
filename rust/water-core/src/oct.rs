//! Official 3.1.10/3.1.11 keyed-BLAKE3 request signature.

/// Hard-coded public key prefix used by the official client protocol.
pub const KEY_PREFIX: &str = "Ys3yx=j7";

fn pad_start_take_last_8(value: &str) -> String {
    let padded = if value.len() >= 8 {
        value.to_string()
    } else {
        format!("{value:0>8}")
    };
    let chars: Vec<char> = padded.chars().collect();
    let start = chars.len().saturating_sub(8);
    chars[start..].iter().collect()
}

/// Mirrors `OctSignature.sign(payload, keySource, endpoint, bucketSeconds)`.
///
/// Returns an empty string when `keySource` is shorter than 8 characters or
/// the derived key is not the required 32 bytes (never happens for ASCII
/// tokens/phones used by the protocol).
pub fn oct_sign(payload: &str, key_source: &str, endpoint: &str, bucket_seconds: i64) -> String {
    let source: Vec<char> = key_source.chars().collect();
    if source.len() < 8 {
        return String::new();
    }
    let middle_start = (source.len() - 8) / 2;
    let middle: String = source[middle_start..middle_start + 8].iter().collect();

    let cleaned: String = endpoint
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        .collect();
    let path = pad_start_take_last_8(&cleaned);
    let bucket = pad_start_take_last_8(&bucket_seconds.to_string());
    let key = format!("{KEY_PREFIX}{bucket}{middle}{path}");
    let key_bytes: [u8; 32] = match key.as_bytes().try_into() {
        Ok(bytes) => bytes,
        Err(_) => return String::new(),
    };

    let mut hasher = blake3::Hasher::new_keyed(&key_bytes);
    hasher.update(payload.as_bytes());
    let hash = hasher.finalize();
    let mut out = String::with_capacity(32);
    for byte in &hash.as_bytes()[..16] {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_material_is_32_bytes_for_ascii_inputs() {
        let key = format!(
            "{KEY_PREFIX}{}{}{}",
            "00000000", "abcdefgh", "devstart"
        );
        assert_eq!(key.len(), 32);
    }

    #[test]
    fn endpoint_is_normalized_like_kotlin() {
        assert_eq!(pad_start_take_last_8("abc"), "00000abc");
        assert_eq!(pad_start_take_last_8("123456789"), "23456789");
    }
}

