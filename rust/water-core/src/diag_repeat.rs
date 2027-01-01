//! Duplicate log-line folding state machine for `DiagLog`.
//!
//! Migrated from the `DEDUPE_WINDOW_MS` / `lastText` / `lastAt` / `repeatCount`
//! logic in `DiagLog.writeNow` / `flushRepeats` / `clear`.

use serde_json::json;
use std::sync::{Mutex, OnceLock};

pub const DEDUPE_WINDOW_MS: i64 = 60_000;

#[derive(Default, Debug)]
pub struct RepeatTracker {
    last_text: Option<String>,
    last_at: i64,
    repeat_count: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Decision {
    pub emit: bool,
    pub flush_repeat_count: i64,
}

impl RepeatTracker {
    pub fn process(&mut self, text: &str, at: i64) -> Decision {
        if self.last_text.as_deref() == Some(text) && at - self.last_at <= DEDUPE_WINDOW_MS {
            self.repeat_count += 1;
            self.last_at = at;
            return Decision {
                emit: false,
                flush_repeat_count: 0,
            };
        }
        let flush = self.repeat_count;
        self.repeat_count = 0;
        self.last_text = Some(text.to_string());
        self.last_at = at;
        Decision {
            emit: true,
            flush_repeat_count: flush,
        }
    }

    pub fn reset(&mut self) {
        *self = RepeatTracker::default();
    }
}

fn global() -> &'static Mutex<RepeatTracker> {
    static GLOBAL: OnceLock<Mutex<RepeatTracker>> = OnceLock::new();
    GLOBAL.get_or_init(|| Mutex::new(RepeatTracker::default()))
}

/// JNI entry: returns `{emit, flushRepeatCount}`.
pub fn process_global(text: &str, at: i64) -> Result<String, String> {
    let mut guard = global().lock().map_err(|e| e.to_string())?;
    let decision = guard.process(text, at);
    Ok(json!({
        "emit": decision.emit,
        "flushRepeatCount": decision.flush_repeat_count,
    })
    .to_string())
}

/// JNI entry: reset folding state.
pub fn reset_global() -> Result<(), String> {
    let mut guard = global().lock().map_err(|e| e.to_string())?;
    guard.reset();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_within_window_is_folded_and_counted() {
        let mut tracker = RepeatTracker::default();
        assert_eq!(Decision { emit: true, flush_repeat_count: 0 }, tracker.process("same", 1_000));
        assert_eq!(Decision { emit: false, flush_repeat_count: 0 }, tracker.process("same", 2_000));
        assert_eq!(Decision { emit: false, flush_repeat_count: 0 }, tracker.process("same", 3_000));
        // 跨窗口的重复仍会作为新行写出，并先补上前面的重复计数。
        // 窗口相对上一次（被折叠的）写入时间滑动。
        assert_eq!(
            Decision { emit: true, flush_repeat_count: 2 },
            tracker.process("same", 3_000 + DEDUPE_WINDOW_MS + 1)
        );
    }

    #[test]
    fn different_text_flushes_previous_repeats() {
        let mut tracker = RepeatTracker::default();
        tracker.process("a", 1);
        tracker.process("a", 2);
        assert_eq!(Decision { emit: true, flush_repeat_count: 1 }, tracker.process("b", 3));
        assert_eq!(Decision { emit: true, flush_repeat_count: 0 }, tracker.process("a", 4));
    }

    #[test]
    fn exactly_sixty_seconds_is_still_folded_and_reset_clears_state() {
        let mut tracker = RepeatTracker::default();
        tracker.process("a", 1_000);
        assert_eq!(Decision { emit: false, flush_repeat_count: 0 }, tracker.process("a", 61_000));
        tracker.reset();
        assert_eq!(Decision { emit: true, flush_repeat_count: 0 }, tracker.process("a", 61_001));
    }

    #[test]
    fn clock_rollback_still_folds_equal_text() {
        let mut tracker = RepeatTracker::default();
        tracker.process("a", 10_000);
        assert_eq!(Decision { emit: false, flush_repeat_count: 0 }, tracker.process("a", 5_000));
    }
}

