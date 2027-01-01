//! Pure session guards for `WaterControl` / `WaterControlSession`.
//!
//! Migrated from `WaterControl.kt`. The `MutableStateFlow` container and
//! coroutine-facing API stay in Kotlin.

/// Mirrors `WaterControlSession.canStop`: only the owning account/device may
/// stop a session, and only while it is RUNNING.
pub fn can_stop(
    session_account_key: &str,
    session_device_id: &str,
    session_phase: &str,
    account: &str,
    device: &str,
) -> bool {
    session_account_key == account && session_device_id == device && session_phase == "RUNNING"
}

/// Mirrors the `it?.reservationId == id` guard in `setPhase` / `clear`:
/// stale callbacks for an older reservation must not touch the new session.
pub fn is_current_reservation(has_current: bool, current_id: i64, reservation_id: i64) -> bool {
    has_current && current_id == reservation_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_stop_requires_owner_device_and_running_phase() {
        assert!(can_stop("account-a", "device-a", "RUNNING", "account-a", "device-a"));
        assert!(!can_stop("account-a", "device-a", "RUNNING", "account-b", "device-a"));
        assert!(!can_stop("account-a", "device-a", "RUNNING", "account-a", "device-b"));
        for phase in ["STARTING", "STOPPING", "SETTLING", "UNKNOWN"] {
            assert!(!can_stop("account-a", "device-a", phase, "account-a", "device-a"));
        }
    }

    #[test]
    fn stale_reservation_ids_are_rejected() {
        assert!(is_current_reservation(true, 1, 1));
        assert!(is_current_reservation(true, i64::MAX, i64::MAX));
        assert!(!is_current_reservation(false, 1, 1));
        assert!(!is_current_reservation(true, 2, 1));
        assert!(!is_current_reservation(true, 1, 2));
    }
}
