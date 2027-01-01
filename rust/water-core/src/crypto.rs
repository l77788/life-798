use md5::{Digest, Md5};

/// Lower-case hexadecimal MD5 digest, matching Kotlin `%02x` formatting.
pub fn md5_hex(input: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(32);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Last `n` characters, mirroring Kotlin `takeLast`/`substring` on ASCII tokens.
pub(crate) fn take_last_chars(value: &str, n: usize) -> String {
    let chars: Vec<char> = value.chars().collect();
    let start = chars.len().saturating_sub(n);
    chars[start..].iter().collect()
}

