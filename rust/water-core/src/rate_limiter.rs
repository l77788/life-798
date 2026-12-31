//! Scheduling math for per-token task rate limiting.

/// Returns `(delayMillis, nextAllowedAt)` for one reservation.
pub fn reserve(previous_allowed_at: Option<i64>, now_millis: i64, minimum_interval_millis: i64) -> (i64, i64) {
    let allowed_at = previous_allowed_at.unwrap_or(now_millis);
    let scheduled_at = now_millis.max(allowed_at);
    (scheduled_at - now_millis, scheduled_at + minimum_interval_millis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_token_reservations_are_thirty_seconds_apart() {
        let first = reserve(None, 1_000, 30_000);
        assert_eq!((0, 31_000), first);
        let second = reserve(Some(first.1), 1_000, 30_000);
        assert_eq!((30_000, 61_000), second);
        let third = reserve(Some(second.1), 1_000, 30_000);
        assert_eq!((60_000, 91_000), third);
    }

    #[test]
    fn different_tokens_can_run_at_same_time() {
        assert_eq!((0, 31_000), reserve(None, 1_000, 30_000));
        assert_eq!((0, 31_000), reserve(None, 1_000, 30_000));
    }

    #[test]
    fn time_progress_waits_only_remaining_interval() {
        let first = reserve(None, 1_000, 30_000);
        assert_eq!((10_000, 61_000), reserve(Some(first.1), 21_000, 30_000));
    }
}
