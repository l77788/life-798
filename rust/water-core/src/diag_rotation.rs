//! File rotation and truncation primitives for diagnostic logs.
//!
//! Migrated from `RotatingLog` / `TruncatingLog` in `DiagLog.kt`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

fn log_file(dir: &Path, prefix: &str, index: i64) -> PathBuf {
    dir.join(format!("{prefix}{index}.log"))
}

/// Appends `bytes` to `prefix0.log`, rotating `0 -> 1 -> ... -> count-1` and
/// deleting the oldest file when `current_size + bytes.len() > max_bytes`.
/// Returns the new current size; I/O errors are swallowed like Kotlin.
pub fn rotating_append(
    dir: &Path,
    prefix: &str,
    max_bytes: i64,
    count: i64,
    current_size: i64,
    bytes: &[u8],
) -> i64 {
    let mut size = current_size;
    if size + bytes.len() as i64 > max_bytes {
        let _ = fs::remove_file(log_file(dir, prefix, count - 1));
        let mut index = count - 2;
        while index >= 0 {
            let from = log_file(dir, prefix, index);
            let to = log_file(dir, prefix, index + 1);
            if from.exists() {
                let _ = fs::rename(&from, &to);
            }
            index -= 1;
        }
        size = 0;
    }
    if fs::create_dir_all(dir).is_err() {
        return size;
    }
    let path = log_file(dir, prefix, 0);
    match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(mut file) => {
            if file.write_all(bytes).is_ok() {
                size += bytes.len() as i64;
            }
        }
        Err(_) => {}
    }
    size
}

fn trim_file(file: &Path, max_bytes: i64, keep_ratio: f64) -> i64 {
    let Ok(text) = fs::read_to_string(file) else {
        return 0;
    };
    let chars: Vec<char> = text.chars().collect();
    let keep_chars = ((max_bytes as f64) * keep_ratio) as i64;
    let keep_chars = if keep_chars < 0 { 0 } else { keep_chars as usize };
    let cut = chars.len().saturating_sub(keep_chars);
    let newline = (cut..chars.len()).find(|&index| chars[index] == '\n');
    let kept: String = match newline {
        Some(index) => chars[index + 1..].iter().collect(),
        None => {
            let start = chars.len().saturating_sub(keep_chars);
            chars[start..].iter().collect()
        }
    };
    if fs::write(file, kept.as_bytes()).is_err() {
        return 0;
    }
    kept.as_bytes().len() as i64
}

/// Appends `bytes` to a single log file, trimming from the head down to
/// `keep_ratio * max_bytes` (aligned to the next newline) when over limit.
pub fn truncating_append(
    file: &Path,
    max_bytes: i64,
    keep_ratio: f64,
    current_size: i64,
    bytes: &[u8],
) -> i64 {
    let mut size = current_size;
    if size + bytes.len() as i64 > max_bytes {
        size = trim_file(file, max_bytes, keep_ratio);
    }
    if let Some(parent) = file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match OpenOptions::new().create(true).append(true).open(file) {
        Ok(mut out) => {
            if out.write_all(bytes).is_ok() {
                size += bytes.len() as i64;
            }
        }
        Err(_) => {}
    }
    size
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_dir(name: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "water-core-diag-{}-{name}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn rotating_log_keeps_only_configured_file_count() {
        let dir = temp_dir("rotating");
        let prefix = "diag.";
        let max_bytes = 100;
        let count = 3;
        let mut size = 0;
        for index in 0..60 {
            let line = format!("line-{index}\n");
            size = rotating_append(&dir, prefix, max_bytes, count, size, line.as_bytes());
        }
        let mut existing = 0;
        for index in 0..count {
            if log_file(&dir, prefix, index).exists() {
                existing += 1;
            }
        }
        assert!(existing >= 1 && existing <= 3);
        let current = fs::read_to_string(log_file(&dir, prefix, 0)).unwrap();
        assert!(current.contains("line-59"));
        assert!(!current.contains("line-0\n"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn truncating_log_trims_from_head_and_keeps_recent() {
        let dir = temp_dir("truncating");
        let file = dir.join("diag-error.log");
        let mut size = 0;
        for index in 0..50 {
            let line = format!("error-{index}\n");
            size = truncating_append(&file, 200, 0.75, size, line.as_bytes());
        }
        let metadata_len = fs::metadata(&file).unwrap().len();
        assert!(metadata_len <= 400);
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("error-49"));
        assert!(!text.contains("error-0\n"));
        assert_eq!(metadata_len, size as u64);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn truncating_log_survives_repeated_overflow() {
        let dir = temp_dir("overflow");
        let file = dir.join("diag-error.log");
        let mut size = 0;
        for index in 0..200 {
            let line = format!("x{index}\n");
            size = truncating_append(&file, 128, 0.75, size, line.as_bytes());
        }
        assert!(file.exists());
        let len = fs::metadata(&file).unwrap().len();
        assert!(len > 0 && len <= 256);
        assert_eq!(len, size as u64);
        let _ = fs::remove_dir_all(&dir);
    }
}

