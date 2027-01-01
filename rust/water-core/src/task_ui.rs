//! Task screen UI state derivation from accounts, run flags and logs.
//!
//! Migrated from `TaskUiStateFactory` in `ui/TaskUiState.kt`.

use crate::task_log;
use serde_json::{json, Map, Value};

fn clean_text(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&#38;", "&")
        .replace("amp;", "")
        .trim()
        .to_string()
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn value_to_i64(value: &Value) -> i64 {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
        _ => 0,
    }
}

/// Mirrors `TaskUiStateFactory.from`; returns a JSON object with
/// `totalAccounts`, `runnableAccounts`, `dualPlatformAccounts`, `canRun`,
/// `summary`, `hasFailures`, `totalGainedText`, `running`, and `accountLabels`.
pub fn build_state(input_json: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input_json).map_err(|e| e.to_string())?;
    let input = value
        .as_object()
        .ok_or_else(|| "task ui input must be an object".to_string())?;
    let accounts = input
        .get("accounts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let running = input.get("running").and_then(Value::as_bool).unwrap_or(false);
    let total_gained = input.get("totalGained").map(value_to_i64).unwrap_or(0);
    let logs: Vec<String> = input
        .get("logs")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let total_accounts = accounts.len() as i64;
    let mut runnable = 0i64;
    let mut labels = Map::new();
    for account in &accounts {
        let obj = account.as_object();
        let app_token = obj
            .map(|o| opt_string(o, "appToken", ""))
            .unwrap_or_default();
        if !app_token.is_empty() {
            runnable += 1;
        }
        let phone = obj
            .map(|o| opt_string(o, "phone", ""))
            .unwrap_or_default();
        let name = obj.map(|o| opt_string(o, "name", "")).unwrap_or_default();
        let source = if !name.is_empty() { name } else { phone.clone() };
        labels.insert(phone, json!(clean_text(&source)));
    }
    let dual = 0i64;
    let can_run = !running && runnable > 0;
    let summary = if accounts.is_empty() {
        "请先添加账户".to_string()
    } else if runnable == 0 {
        "请先完成账号登录".to_string()
    } else {
        format!("{runnable} 个账号可运行")
    };
    let has_failures = logs.iter().any(|line| task_log::is_failure(line));
    let state = json!({
        "totalAccounts": total_accounts,
        "runnableAccounts": runnable,
        "dualPlatformAccounts": dual,
        "running": running,
        "totalGainedText": total_gained.to_string(),
        "canRun": can_run,
        "summary": summary,
        "hasFailures": has_failures,
        "accountLabels": labels,
    });
    Ok(state.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn account(phone: &str, name: &str, token: &str, app_token: &str) -> Value {
        json!({"phone": phone, "name": name, "token": token, "appToken": app_token})
    }

    fn state(accounts: Vec<Value>, running: bool, total: i64, logs: Vec<&str>) -> Value {
        let input = json!({
            "accounts": accounts,
            "running": running,
            "totalGained": total,
            "logs": logs,
        });
        serde_json::from_str(&build_state(&input.to_string()).unwrap()).unwrap()
    }

    #[test]
    fn only_app_credential_accounts_are_runnable() {
        let out = state(
            vec![
                account("账号A", "", "token", "app"),
                account("账号B", "", "token", ""),
                account("账号C", "", "", ""),
            ],
            false,
            0,
            vec![],
        );
        assert_eq!(1, out["runnableAccounts"]);
        assert_eq!(0, out["dualPlatformAccounts"]);
        assert_eq!(true, out["canRun"]);
    }

    #[test]
    fn running_disables_start_and_shows_progress() {
        let out = state(vec![], true, 42, vec!["开始运行"]);
        assert_eq!(false, out["canRun"]);
        assert_eq!("42", out["totalGainedText"]);
    }

    #[test]
    fn logs_with_errors_mark_failure_state() {
        let out = state(vec![], false, 0, vec!["正常", "❌ 网络错误"]);
        assert_eq!(true, out["hasFailures"]);
    }

    #[test]
    fn app_only_account_can_run() {
        let out = state(vec![account("账号A", "", "", "app-token")], false, 0, vec![]);
        assert_eq!(true, out["canRun"]);
        assert_eq!(1, out["runnableAccounts"]);
    }

    #[test]
    fn no_accounts_prompts_to_add_account_first() {
        let out = state(vec![], false, 0, vec![]);
        assert_eq!(false, out["canRun"]);
        assert_eq!("请先添加账户", out["summary"]);
    }

    #[test]
    fn account_labels_use_name_or_phone_and_clean_html_entities() {
        let out = state(
            vec![
                account("13800000000", "一教 &amp; 二楼", "", ""),
                account("13900000000", "", "", ""),
            ],
            false,
            0,
            vec![],
        );
        assert_eq!("一教 & 二楼", out["accountLabels"]["13800000000"]);
        assert_eq!("13900000000", out["accountLabels"]["13900000000"]);
    }
}

