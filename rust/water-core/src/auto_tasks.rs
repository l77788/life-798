//! Pure scheduling decisions for `AutoTasks`.
//!
//! Migrated from `AutoTasks.kt` catch-up planning, minute clamping and the
//! network-recovery grace check. `nextRun` stays in Kotlin because it relies
//! on `java.time` zone rules (DST gaps/overlaps).

use serde_json::json;

pub const CATCHUP_DELAYS_MS: [i64; 5] = [
    15 * 60_000,
    30 * 60_000,
    60 * 60_000,
    2 * 60 * 60_000,
    4 * 60 * 60_000,
];
pub const NETWORK_ARM_GRACE_MS: i64 = 90_000;
pub const MAX_MINUTE: i32 = 1439;

/// Mirrors `AutoTasks.minute`: persisted minute coerced into 0..=1439.
pub fn clamp_minute(value: i32) -> i32 {
    value.clamp(0, MAX_MINUTE)
}

/// Mirrors the `elapsed < NETWORK_ARM_GRACE_MS` check in `armNetworkRecovery`:
/// only callbacks arriving at or after 90 seconds count as a real recovery.
pub fn network_recovery_allowed(elapsed_millis: i64) -> bool {
    elapsed_millis >= NETWORK_ARM_GRACE_MS
}

/// Mirrors `scheduleCatchUp`'s decision table.
/// - disabled -> `{"action":"disabled"}`
/// - attempt >= 5 -> `{"action":"exhausted","attemptCount":5}`
/// - otherwise `{"action":"schedule","delayMs":...,"nextAttempt":attempt+1,"attemptCount":5}`
pub fn catch_up_plan(enabled: bool, attempt: i32) -> String {
    if !enabled {
        return json!({ "action": "disabled" }).to_string();
    }
    let attempt_count = CATCHUP_DELAYS_MS.len() as i32;
    if attempt >= attempt_count {
        return json!({
            "action": "exhausted",
            "attemptCount": attempt_count,
        })
        .to_string();
    }
    let index = attempt.max(0) as usize;
    let delay_ms = CATCHUP_DELAYS_MS[index];
    json!({
        "action": "schedule",
        "delayMs": delay_ms,
        "nextAttempt": attempt + 1,
        "attemptCount": attempt_count,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn parsed(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn minute_is_clamped_to_zero_through_1439() {
        assert_eq!(0, clamp_minute(-1));
        assert_eq!(0, clamp_minute(i32::MIN));
        assert_eq!(540, clamp_minute(540));
        assert_eq!(0, clamp_minute(0));
        assert_eq!(1439, clamp_minute(1439));
        assert_eq!(1439, clamp_minute(1440));
        assert_eq!(1439, clamp_minute(i32::MAX));
    }

    #[test]
    fn network_recovery_grace_requires_ninety_seconds() {
        assert!(!network_recovery_allowed(0));
        assert!(!network_recovery_allowed(89_999));
        assert!(network_recovery_allowed(90_000));
        assert!(network_recovery_allowed(200_000));
    }

    #[test]
    fn catch_up_plan_schedules_five_expanding_delays_then_exhausts() {
        let disabled = parsed(&catch_up_plan(false, 0));
        assert_eq!("disabled", disabled["action"]);
        assert_eq!("disabled", parsed(&catch_up_plan(false, 9))["action"]);

        let expected = [900_000i64, 1_800_000, 3_600_000, 7_200_000, 14_400_000];
        for (attempt, delay) in expected.iter().enumerate() {
            let plan = parsed(&catch_up_plan(true, attempt as i32));
            assert_eq!("schedule", plan["action"]);
            assert_eq!(*delay, plan["delayMs"]);
            assert_eq!((attempt + 1) as i64, plan["nextAttempt"]);
            assert_eq!(5, plan["attemptCount"]);
        }
        let exhausted = parsed(&catch_up_plan(true, 5));
        assert_eq!("exhausted", exhausted["action"]);
        assert_eq!(5, exhausted["attemptCount"]);
        assert_eq!("exhausted", parsed(&catch_up_plan(true, 99))["action"]);
    }
}
