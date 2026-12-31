//! Pure timing and result helpers for `WaterService`.
//!
//! Migrated from `WaterService.java` static helpers; Android polling,
//! handlers and foreground-service orchestration stay in Java.

pub const POLL_INTERVAL_MILLIS: i64 = 10_000;
pub const FAST_POLL_INTERVAL_MILLIS: i64 = 2_000;
pub const FAST_POLL_WINDOW_MILLIS: i64 = 60_000;

/// Mirrors `WaterService.nextPollDelayMillis`.
pub fn next_poll_delay_millis(elapsed_millis: i64, fast_polls: i32) -> i64 {
    if fast_polls > 0 || elapsed_millis < FAST_POLL_WINDOW_MILLIS {
        FAST_POLL_INTERVAL_MILLIS
    } else {
        POLL_INTERVAL_MILLIS
    }
}

/// Mirrors `WaterService.scoreSinceMillis`: without a captured baseline, a
/// same-second record is ambiguous and must not be attributed to this session.
pub fn score_since_millis(started_at: i64, baseline_captured: bool) -> i64 {
    if baseline_captured {
        started_at
    } else {
        started_at + 1_000
    }
}

/// Mirrors `WaterService.isSuccessStatus`: non-null, contains "成功" and not "失败".
pub fn is_success_status(status: Option<&str>) -> bool {
    match status {
        Some(status) => status.contains("成功") && !status.contains("失败"),
        None => false,
    }
}

/// Mirrors `WaterService.startFailureDetail`: strips the "启动失败：" prefix,
/// blank/null yields the generic guidance message.
pub fn start_failure_detail(status: Option<&str>) -> String {
    let stripped = status
        .map(|status| status.strip_prefix("启动失败：").unwrap_or(status))
        .unwrap_or("");
    if stripped.trim().is_empty() {
        "请返回应用检查设备与登录信息".to_string()
    } else {
        stripped.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_polling_applies_first_minute_or_when_fast_polls_remain() {
        assert_eq!(2_000, next_poll_delay_millis(8_000, 0));
        assert_eq!(2_000, next_poll_delay_millis(59_999, 0));
        assert_eq!(10_000, next_poll_delay_millis(60_000, 0));
        assert_eq!(10_000, next_poll_delay_millis(300_000, 0));
        assert_eq!(2_000, next_poll_delay_millis(300_000, 5));
    }

    #[test]
    fn score_start_waits_one_extra_second_without_baseline() {
        let started = 1_788_327_983_000i64;
        assert_eq!(started, score_since_millis(started, true));
        assert_eq!(started + 1_000, score_since_millis(started, false));
    }

    #[test]
    fn success_status_requires_success_without_failure() {
        assert!(is_success_status(Some("设备 成功 ✓")));
        assert!(!is_success_status(Some("启动失败：登录已过期")));
        assert!(!is_success_status(Some("成功但部分失败")));
        assert!(!is_success_status(Some("")));
        assert!(!is_success_status(None));
    }

    #[test]
    fn failure_detail_strips_prefix_and_falls_back() {
        assert_eq!(
            "登录已过期，请重新登录",
            start_failure_detail(Some("启动失败：登录已过期，请重新登录"))
        );
        assert_eq!("设备繁忙", start_failure_detail(Some("设备繁忙")));
        assert_eq!(
            "请返回应用检查设备与登录信息",
            start_failure_detail(Some("  "))
        );
        assert_eq!(
            "请返回应用检查设备与登录信息",
            start_failure_detail(Some("启动失败： "))
        );
        assert_eq!(
            "请返回应用检查设备与登录信息",
            start_failure_detail(None)
        );
    }
}

