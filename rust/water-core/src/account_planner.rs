//! Account concurrency lane planning.
//!
//! Migrated from `AccountExecutionPlanner.kt`. Kotlin passes a JSON array of
//! `{phone,uid,token,appToken}` objects and receives an array of lanes, each
//! holding the original account indices in order.

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

fn find(parent: &mut [usize], mut index: usize) -> usize {
    while parent[index] != index {
        parent[index] = parent[parent[index]];
        index = parent[index];
    }
    index
}

fn union(parent: &mut [usize], first: usize, second: usize) {
    let first_root = find(parent, first);
    let second_root = find(parent, second);
    if first_root != second_root {
        parent[second_root] = first_root;
    }
}

pub fn plan(accounts_json: &str) -> Result<String, String> {
    let accounts: Vec<Value> = serde_json::from_str(accounts_json).map_err(|e| e.to_string())?;
    let count = accounts.len();
    if count == 0 {
        return Ok("[]".to_string());
    }
    let mut parent: Vec<usize> = (0..count).collect();
    let mut owner_by_token: HashMap<String, usize> = HashMap::new();

    for (index, account) in accounts.iter().enumerate() {
        let obj = account
            .as_object()
            .ok_or_else(|| "account must be an object".to_string())?;
        let mut tokens: Vec<String> = Vec::new();
        for (field, prefix) in [
            ("phone", "account"),
            ("uid", "uid"),
            ("token", "token"),
            ("appToken", "token"),
        ] {
            let raw = obj
                .get(field)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if !raw.is_empty() {
                tokens.push(format!("{prefix}:{raw}"));
            }
        }
        let mut seen: HashSet<String> = HashSet::new();
        for token in tokens {
            if !seen.insert(token.clone()) {
                continue;
            }
            if let Some(&owner) = owner_by_token.get(&token) {
                union(&mut parent, owner, index);
            } else {
                owner_by_token.insert(token, index);
            }
        }
    }

    let mut root_order: Vec<usize> = Vec::new();
    let mut lanes: HashMap<usize, Vec<usize>> = HashMap::new();
    for index in 0..count {
        let root = find(&mut parent, index);
        if !lanes.contains_key(&root) {
            root_order.push(root);
        }
        lanes.entry(root).or_default().push(index);
    }
    let out: Vec<Value> = root_order
        .into_iter()
        .map(|root| json!(lanes[&root]))
        .collect();
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lanes(json_text: &str) -> Vec<Vec<usize>> {
        serde_json::from_str(&plan(json_text).unwrap()).unwrap()
    }

    #[test]
    fn accounts_with_distinct_tokens_get_separate_lanes() {
        let accounts = r#"[
            {"phone":"100","token":"main-1","appToken":"app-1"},
            {"phone":"200","token":"main-2","appToken":"app-2"}
        ]"#;
        assert_eq!(vec![vec![0], vec![1]], lanes(accounts));
    }

    #[test]
    fn shared_token_keeps_accounts_in_same_serial_lane() {
        let accounts = r#"[
            {"phone":"100","token":"shared-main","appToken":"app-1"},
            {"phone":"200","token":"main-2","appToken":"shared-main"},
            {"phone":"300","token":"main-3","appToken":"app-3"}
        ]"#;
        assert_eq!(vec![vec![0, 1], vec![2]], lanes(accounts));
    }

    #[test]
    fn accounts_linked_through_shared_tokens_merge_into_one_lane() {
        let accounts = r#"[
            {"phone":"100","token":"token-a","appToken":""},
            {"phone":"200","token":"token-a","appToken":"token-b"},
            {"phone":"300","token":"token-b","appToken":""}
        ]"#;
        assert_eq!(vec![vec![0, 1, 2]], lanes(accounts));
    }

    #[test]
    fn same_phone_or_uid_keeps_accounts_serial() {
        let same_phone = r#"[
            {"phone":"100","token":"main-1","appToken":"app-1"},
            {"phone":"100","token":"main-2","appToken":"app-2"}
        ]"#;
        assert_eq!(vec![vec![0, 1]], lanes(same_phone));
        let same_uid = r#"[
            {"phone":"100","uid":"uid-a","token":"main-1","appToken":"app-1"},
            {"phone":"200","uid":"uid-a","token":"main-2","appToken":"app-2"}
        ]"#;
        assert_eq!(vec![vec![0, 1]], lanes(same_uid));
    }

    #[test]
    fn empty_input_and_whitespace_tokens() {
        assert_eq!(Vec::<Vec<usize>>::new(), lanes("[]"));
        let accounts = r#"[
            {"phone":"  ","uid":null,"token":"  ","appToken":null},
            {"phone":"","token":"","appToken":""}
        ]"#;
        assert_eq!(vec![vec![0], vec![1]], lanes(accounts));
    }
}

