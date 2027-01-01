//! Legacy MD5 signer kept for the mini-program compatibility path.

use crate::crypto::{md5_hex, take_last_chars};

/// Mirrors `Signer.signAt(adId, token, uid, salt, nowMillis)`.
pub fn sign_at(ad_id: &str, token: &str, uid: &str, salt: &str, now_millis: i64) -> String {
    if salt.is_empty() {
        return String::new();
    }
    let bucket = 30 * (now_millis / 30_000);
    let raw = format!(
        "{ad_id}{bucket}{}{}{salt}",
        take_last_chars(token, 8),
        take_last_chars(uid, 8)
    );
    md5_hex(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::md5_hex;

    #[test]
    fn signature_uses_thirty_second_buckets_and_eight_char_suffixes() {
        let expected = md5_hex("mission6012345678abcdefghsalt");
        assert_eq!(expected, sign_at("mission", "prefix12345678", "prefixabcdefgh", "salt", 89_999));
        assert_eq!(expected, sign_at("mission", "12345678", "abcdefgh", "salt", 60_000));
        assert_ne!(expected, sign_at("mission", "12345678", "abcdefgh", "salt", 90_000));
        assert_eq!("", sign_at("mission", "token", "uid", "", 90_000));
    }

    #[test]
    fn md5_matches_known_vector() {
        assert_eq!("900150983cd24fb0d6963f7d28e17f72", md5_hex("abc"));
    }
}

