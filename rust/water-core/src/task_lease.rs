//! In-process exclusive task-batch lease coordinator.
//!
//! Migrated from `TaskExecutionCoordinator.kt`. Key generation, conflict
//! detection, atomic ownership assignment and owner-checked release live here;
//! the delayed-release scheduler stays in Kotlin.

use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    pub owner_id: u64,
    pub keys: Vec<String>,
}

impl Lease {
    pub fn to_json(&self) -> String {
        json!({ "ownerId": self.owner_id, "keys": self.keys }).to_string()
    }
}

#[derive(Default)]
pub struct Coordinator {
    owner_by_key: HashMap<String, u64>,
    next_owner_id: u64,
}

fn opt_text(obj: &Map<String, Value>, key: &str) -> String {
    match obj.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

/// Mirrors `TaskExecutionCoordinator.accountKeys` over a batch of accounts.
pub fn account_keys(accounts_json: &str) -> Result<Vec<String>, String> {
    let accounts: Vec<Value> = serde_json::from_str(accounts_json).map_err(|e| e.to_string())?;
    let mut keys: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for account in accounts {
        let Some(obj) = account.as_object() else {
            continue;
        };
        for (field, prefix) in [
            ("phone", "phone"),
            ("uid", "uid"),
            ("token", "token"),
            ("appToken", "token"),
        ] {
            let value = opt_text(obj, field);
            if value.is_empty() {
                continue;
            }
            let key = format!("{prefix}:{value}");
            if seen.insert(key.clone()) {
                keys.push(key);
            }
        }
    }
    Ok(keys)
}

impl Coordinator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn try_acquire(&mut self, accounts_json: &str) -> Result<Option<Lease>, String> {
        let keys = account_keys(accounts_json)?;
        if keys.iter().any(|key| self.owner_by_key.contains_key(key)) {
            return Ok(None);
        }
        self.next_owner_id += 1;
        let owner_id = self.next_owner_id;
        for key in &keys {
            self.owner_by_key.insert(key.clone(), owner_id);
        }
        Ok(Some(Lease { owner_id, keys }))
    }

    /// Releases only keys still owned by this lease owner; repeated release is safe.
    pub fn release(&mut self, owner_id: u64, keys_json: &str) -> Result<bool, String> {
        let keys: Vec<String> = if keys_json.trim().is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(keys_json).map_err(|e| e.to_string())?
        };
        let mut changed = false;
        for key in keys {
            if self.owner_by_key.get(&key) == Some(&owner_id) {
                self.owner_by_key.remove(&key);
                changed = true;
            }
        }
        Ok(changed)
    }

    pub fn owner_of(&self, key: &str) -> Option<u64> {
        self.owner_by_key.get(key).copied()
    }
}

fn global() -> &'static Mutex<Coordinator> {
    static GLOBAL: OnceLock<Mutex<Coordinator>> = OnceLock::new();
    GLOBAL.get_or_init(|| Mutex::new(Coordinator::new()))
}

/// JNI entry: `accounts_json` -> lease JSON or `None` on conflict.
pub fn try_acquire_global(accounts_json: &str) -> Result<Option<String>, String> {
    let mut guard = global().lock().map_err(|e| e.to_string())?;
    Ok(guard.try_acquire(accounts_json)?.map(|lease| lease.to_json()))
}

/// JNI entry: release by owner id + keys JSON.
pub fn release_global(owner_id: u64, keys_json: &str) -> Result<bool, String> {
    let mut guard = global().lock().map_err(|e| e.to_string())?;
    guard.release(owner_id, keys_json)
}

/// Resets process-global coordinator state (used by tests/tools).
pub fn reset_global() -> Result<(), String> {
    let mut guard = global().lock().map_err(|e| e.to_string())?;
    *guard = Coordinator::new();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accounts(entries: &[(&str, &str, &str, &str)]) -> String {
        let arr: Vec<Value> = entries
            .iter()
            .map(|(phone, token, app_token, uid)| {
                json!({"phone": phone, "token": token, "appToken": app_token, "uid": uid})
            })
            .collect();
        Value::Array(arr).to_string()
    }

    #[test]
    fn conflicting_batch_is_rejected_while_held_and_retry_succeeds_after_release() {
        let mut coordinator = Coordinator::new();
        let first = coordinator
            .try_acquire(&accounts(&[("100", "token-a", "app-a", "uid-a")]))
            .unwrap()
            .unwrap();
        assert_eq!(
            None,
            coordinator
                .try_acquire(&accounts(&[("200", "token-a", "app-b", "uid-b")]))
                .unwrap()
        );
        assert!(coordinator
            .release(first.owner_id, &json!(first.keys).to_string())
            .unwrap());
        let retry = coordinator
            .try_acquire(&accounts(&[("200", "token-a", "app-b", "uid-b")]))
            .unwrap();
        assert!(retry.is_some());
    }

    #[test]
    fn same_phone_or_uid_cannot_run_in_parallel() {
        let mut coordinator = Coordinator::new();
        let held = coordinator
            .try_acquire(&accounts(&[("100", "token-a", "app-a", "uid-a")]))
            .unwrap()
            .unwrap();
        assert_eq!(
            None,
            coordinator
                .try_acquire(&accounts(&[("100", "token-b", "app-b", "uid-b")]))
                .unwrap()
        );
        assert_eq!(
            None,
            coordinator
                .try_acquire(&accounts(&[("200", "token-c", "app-c", "uid-a")]))
                .unwrap()
        );
        coordinator
            .release(held.owner_id, &json!(held.keys).to_string())
            .unwrap();
    }

    #[test]
    fn conflicting_batch_does_not_partially_claim_uncontended_keys() {
        let mut coordinator = Coordinator::new();
        let held = coordinator
            .try_acquire(&accounts(&[("100", "token-a", "app-a", "uid-a")]))
            .unwrap()
            .unwrap();
        assert_eq!(
            None,
            coordinator
                .try_acquire(&accounts(&[
                    ("200", "token-b", "app-b", "uid-b"),
                    ("300", "token-a", "app-c", "uid-c"),
                ]))
                .unwrap()
        );
        let independent = coordinator
            .try_acquire(&accounts(&[("200", "token-b", "app-b", "uid-b")]))
            .unwrap();
        assert!(independent.is_some());
        coordinator
            .release(held.owner_id, &json!(held.keys).to_string())
            .unwrap();
        let independent = independent.unwrap();
        coordinator
            .release(independent.owner_id, &json!(independent.keys).to_string())
            .unwrap();
    }

    #[test]
    fn different_accounts_and_tokens_can_acquire_simultaneously() {
        let mut coordinator = Coordinator::new();
        let first = coordinator
            .try_acquire(&accounts(&[("100", "token-a", "app-a", "uid-a")]))
            .unwrap()
            .unwrap();
        let second = coordinator
            .try_acquire(&accounts(&[("200", "token-b", "app-b", "uid-b")]))
            .unwrap()
            .unwrap();
        assert_ne!(first.owner_id, second.owner_id);
    }

    #[test]
    fn account_keys_trim_ignore_blanks_and_share_token_namespace() {
        let json = accounts(&[(" 100 ", " t ", " t ", " "), ("", "", "", "")]);
        assert_eq!(
            vec!["phone:100".to_string(), "token:t".to_string()],
            account_keys(&json).unwrap()
        );
    }

    #[test]
    fn release_checks_owner_and_is_idempotent() {
        let mut coordinator = Coordinator::new();
        let first = coordinator
            .try_acquire(&accounts(&[("100", "token-a", "app-a", "uid-a")]))
            .unwrap()
            .unwrap();
        let leaked = first.clone();
        assert!(coordinator.release(first.owner_id, &json!(first.keys).to_string()).unwrap());
        assert!(!coordinator.release(first.owner_id, &json!(leaked.keys).to_string()).unwrap());
        let second = coordinator
            .try_acquire(&accounts(&[("100", "token-a", "app-a", "uid-a")]))
            .unwrap()
            .unwrap();
        assert_ne!(first.owner_id, second.owner_id);
        // Old lease id must not release the new owner.
        assert!(!coordinator.release(first.owner_id, &json!(leaked.keys).to_string()).unwrap());
        assert_eq!(Some(second.owner_id), coordinator.owner_of("phone:100"));
    }
}

