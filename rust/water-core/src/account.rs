//! Account data-model logic: legacy device migration, remembered/selected
//! devices, aliases, JSON persistence and token metadata updates.
//!
//! Migrated from `Account.java`. Java keeps the public fields (read directly
//! across the app) and delegates each pure operation through JNI by handing
//! over a JSON snapshot of the current fields.

use serde_json::{json, Map, Value};

#[derive(Clone, Debug, Default)]
struct AccountState {
    phone: String,
    token: String,
    app_token: String,
    uid: String,
    eid: String,
    name: String,
    device_id: String,
    score: i64,
    recent_device_ids: Vec<String>,
    device_names: Vec<(String, String)>,
    device_aliases: Vec<(String, String)>,
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn value_to_i64(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

fn opt_string(obj: &Map<String, Value>, key: &str, default: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn opt_int(obj: &Map<String, Value>, key: &str, default: i64) -> i64 {
    obj.get(key).and_then(value_to_i64).unwrap_or(default)
}

fn parse_map(value: Option<&Value>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(Value::Object(map)) = value {
        for (key, raw) in map {
            let text = value_to_string(raw);
            if !key.is_empty() && !text.is_empty() {
                out.push((key.clone(), text));
            }
        }
    }
    out
}

fn map_get(entries: &[(String, String)], key: &str) -> Option<String> {
    entries
        .iter()
        .find(|(existing, _)| existing == key)
        .map(|(_, value)| value.clone())
}

fn map_set(entries: &mut Vec<(String, String)>, key: String, value: String) {
    if let Some(entry) = entries.iter_mut().find(|(existing, _)| *existing == key) {
        entry.1 = value;
    } else {
        entries.push((key, value));
    }
}

fn map_remove(entries: &mut Vec<(String, String)>, key: &str) {
    entries.retain(|(existing, _)| existing != key);
}

fn map_to_value(entries: &[(String, String)]) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        if !key.is_empty() && !value.is_empty() {
            map.insert(key.clone(), json!(value));
        }
    }
    Value::Object(map)
}

fn clean(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&#38;", "&")
        .replace("amp;", "")
        .trim()
        .to_string()
}

fn parse_state(state_json: &str) -> Result<AccountState, String> {
    let value: Value = serde_json::from_str(state_json).map_err(|e| e.to_string())?;
    let obj = value
        .as_object()
        .ok_or_else(|| "account state must be an object".to_string())?;
    let recent = match obj.get("recentDeviceIds") {
        Some(Value::Array(items)) => items.iter().map(value_to_string).collect(),
        _ => Vec::new(),
    };
    Ok(AccountState {
        phone: opt_string(obj, "phone", ""),
        token: opt_string(obj, "token", ""),
        app_token: opt_string(obj, "appToken", ""),
        uid: opt_string(obj, "uid", ""),
        eid: opt_string(obj, "eid", ""),
        name: opt_string(obj, "name", ""),
        device_id: opt_string(obj, "deviceId", ""),
        score: opt_int(obj, "score", 0),
        recent_device_ids: recent,
        device_names: parse_map(obj.get("deviceNames")),
        device_aliases: parse_map(obj.get("deviceAliases")),
    })
}

impl AccountState {
    fn to_state_value(&self) -> Value {
        json!({
            "phone": self.phone,
            "token": self.token,
            "appToken": self.app_token,
            "uid": self.uid,
            "eid": self.eid,
            "name": self.name,
            "deviceId": self.device_id,
            "score": self.score,
            "recentDeviceIds": self.recent_device_ids,
            "deviceNames": map_to_value(&self.device_names),
            "deviceAliases": map_to_value(&self.device_aliases),
        })
    }

    fn to_state_json(&self) -> String {
        self.to_state_value().to_string()
    }

    fn to_public_json(&self) -> String {
        self.to_state_json()
    }

    fn selected_device_id(&self) -> String {
        if !self.device_id.is_empty() {
            return self.device_id.clone();
        }
        self.recent_device_ids
            .iter()
            .find(|id| !id.is_empty())
            .cloned()
            .unwrap_or_default()
    }

    fn remembered_devices(&self) -> Vec<String> {
        let mut unique: Vec<String> = Vec::new();
        let selected = self.selected_device_id();
        if !selected.is_empty() {
            unique.push(selected);
        }
        for id in &self.recent_device_ids {
            if !unique.contains(id) {
                unique.push(id.clone());
            }
        }
        unique
    }

    fn remember_device(&mut self, device_id: &str, device_name: &str) {
        if device_id.is_empty() {
            return;
        }
        let mut unique: Vec<String> = vec![device_id.to_string()];
        for id in &self.recent_device_ids {
            if !unique.contains(id) {
                unique.push(id.clone());
            }
        }
        self.recent_device_ids = unique;
        if !device_name.is_empty() {
            map_set(
                &mut self.device_names,
                device_id.to_string(),
                clean(device_name),
            );
        }
    }

    fn device_display_name(&self, device_id: &str) -> String {
        if let Some(alias) = map_get(&self.device_aliases, device_id) {
            if !alias.is_empty() {
                return clean(&alias);
            }
        }
        if let Some(official) = map_get(&self.device_names, device_id) {
            if !official.is_empty() {
                return clean(&official);
            }
        }
        let chars: Vec<char> = device_id.chars().collect();
        let start = chars.len().saturating_sub(6);
        let suffix: String = chars[start..].iter().collect();
        if suffix.is_empty() {
            "未命名设备".to_string()
        } else {
            format!("设备 {suffix}")
        }
    }
}

fn changed_result(state: &AccountState, changed: bool) -> String {
    json!({ "changed": changed, "state": state.to_state_value() }).to_string()
}

/// Mirrors `Account.fromJson`: reads standard fields, migrates legacy
/// `hotDid`/`coldDid`, rebuilds the remembered-device order and selects the
/// current device. Returns normalized account state JSON.
pub fn from_json(json_text: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(json_text).map_err(|e| e.to_string())?;
    let Some(obj) = value.as_object() else {
        return Err("account json must be an object".to_string());
    };
    let mut state = AccountState {
        phone: opt_string(obj, "phone", ""),
        token: opt_string(obj, "token", ""),
        app_token: opt_string(obj, "appToken", ""),
        uid: opt_string(obj, "uid", ""),
        eid: opt_string(obj, "eid", ""),
        name: opt_string(obj, "name", ""),
        device_id: opt_string(obj, "deviceId", ""),
        score: opt_int(obj, "score", 0),
        recent_device_ids: Vec::new(),
        device_names: parse_map(obj.get("deviceNames")),
        device_aliases: parse_map(obj.get("deviceAliases")),
    };
    if let Some(Value::Array(items)) = obj.get("recentDeviceIds") {
        for item in items {
            let id = value_to_string(item);
            state.remember_device(&id, "");
        }
    }
    let legacy_hot = opt_string(obj, "hotDid", "");
    let legacy_cold = opt_string(obj, "coldDid", "");
    state.remember_device(&legacy_cold, "");
    state.remember_device(&legacy_hot, "");
    if state.device_id.is_empty() {
        state.device_id = if !legacy_hot.is_empty() {
            legacy_hot
        } else {
            legacy_cold
        };
    }
    let selected = state.device_id.clone();
    state.remember_device(&selected, "");
    Ok(state.to_state_json())
}

/// Mirrors `Account.toJson`.
pub fn to_json(state_json: &str) -> Result<String, String> {
    Ok(parse_state(state_json)?.to_public_json())
}

pub fn selected_device_id(state_json: &str) -> Result<String, String> {
    Ok(parse_state(state_json)?.selected_device_id())
}

pub fn has_devices(state_json: &str) -> Result<bool, String> {
    Ok(!parse_state(state_json)?.selected_device_id().is_empty())
}

pub fn remembered_devices(state_json: &str) -> Result<String, String> {
    let devices = parse_state(state_json)?.remembered_devices();
    serde_json::to_string(&devices).map_err(|e| e.to_string())
}

pub fn device_display_name(state_json: &str, device_id: &str) -> Result<String, String> {
    Ok(parse_state(state_json)?.device_display_name(device_id))
}

pub fn select_device(state_json: &str, selected: &str) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    if !selected.is_empty() {
        state.device_id = selected.to_string();
        state.remember_device(selected, "");
    }
    Ok(state.to_state_json())
}

pub fn remember_device(state_json: &str, device_id: &str, device_name: &str) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    state.remember_device(device_id, device_name);
    Ok(state.to_state_json())
}

pub fn set_device_alias(state_json: &str, device_id: &str, alias: &str) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    if !device_id.is_empty() {
        let cleaned = clean(alias);
        if cleaned.is_empty() {
            map_remove(&mut state.device_aliases, device_id);
        } else {
            map_set(&mut state.device_aliases, device_id.to_string(), cleaned);
        }
    }
    Ok(state.to_state_json())
}

pub fn forget_device(state_json: &str, device_id: &str) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    if !device_id.is_empty() {
        state.recent_device_ids.retain(|id| id != device_id);
        map_remove(&mut state.device_names, device_id);
        map_remove(&mut state.device_aliases, device_id);
        if state.device_id == device_id {
            state.device_id = state
                .recent_device_ids
                .first()
                .cloned()
                .unwrap_or_default();
        }
    }
    Ok(state.to_state_json())
}

/// Returns `{changed, state}`.
pub fn update_score_for_token(state_json: &str, expected_token: &str, value: i64) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    let changed = if expected_token.is_empty() || value < 0 {
        false
    } else if expected_token == state.token || expected_token == state.app_token {
        state.score = value;
        true
    } else {
        false
    };
    Ok(changed_result(&state, changed))
}

/// Returns `{changed, state}`.
pub fn invalidate_token(state_json: &str, expected_token: &str, app: bool) -> Result<String, String> {
    let mut state = parse_state(state_json)?;
    let changed = if expected_token.is_empty() {
        false
    } else if app && expected_token == state.app_token {
        state.app_token.clear();
        true
    } else if !app && expected_token == state.token {
        state.token.clear();
        true
    } else {
        false
    };
    Ok(changed_result(&state, changed))
}

/// Mirrors `Account.toString`.
pub fn to_string(state_json: &str) -> Result<String, String> {
    let state = parse_state(state_json)?;
    let source = if !state.name.is_empty() {
        state.name
    } else {
        state.phone
    };
    Ok(clean(&source))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn state(json: Value) -> String {
        from_json(&json.to_string()).unwrap()
    }

    fn parsed(state_json: &str) -> Value {
        serde_json::from_str(state_json).unwrap()
    }

    fn remembered(state_json: &str) -> Vec<String> {
        serde_json::from_str(&remembered_devices(state_json).unwrap()).unwrap()
    }

    #[test]
    fn legacy_hot_cold_devices_migrate_to_current_and_keep_list() {
        let state = state(json!({"phone": "13800000000", "hotDid": "device-hot", "coldDid": "device-cold"}));
        assert_eq!("device-hot", selected_device_id(&state).unwrap());
        assert_eq!(vec!["device-hot", "device-cold"], remembered(&state));
        assert!(has_devices(&state).unwrap());
        let public = parsed(&to_json(&state).unwrap());
        assert!(public.get("hotDid").is_none());
        assert!(public.get("coldDid").is_none());
    }

    #[test]
    fn selecting_devices_moves_them_to_front_and_roundtrips() {
        let mut state = state(json!({"phone": "13800000000"}));
        state = select_device(&state, "device-001").unwrap();
        state = select_device(&state, "device-002").unwrap();
        let restored = from_json(&to_json(&state).unwrap()).unwrap();
        assert_eq!("device-002", selected_device_id(&restored).unwrap());
        assert_eq!(vec!["device-002", "device-001"], remembered(&restored));
        assert_eq!("device-002", parsed(&to_json(&restored).unwrap())["deviceId"]);
    }

    #[test]
    fn names_aliases_and_removal_persist() {
        let mut state = state(json!({"phone": "13800000000"}));
        state = remember_device(&state, "device-001", "官方名称").unwrap();
        state = set_device_alias(&state, "device-001", "宿舍饮水机").unwrap();
        let restored = from_json(&to_json(&state).unwrap()).unwrap();
        assert_eq!(
            "宿舍饮水机",
            device_display_name(&restored, "device-001").unwrap()
        );
        let restored = forget_device(&restored, "device-001").unwrap();
        assert!(remembered(&restored).is_empty());
        assert_eq!("未命名设备", device_display_name(&restored, "").unwrap());
    }

    #[test]
    fn device_list_is_not_limited_to_twelve() {
        let mut state = state(json!({"phone": "13800000000"}));
        for index in 0..30 {
            state = remember_device(&state, &format!("device-{index}"), &format!("设备 {index}")).unwrap();
        }
        assert_eq!(30, remembered(&state).len());
    }

    #[test]
    fn display_name_prefers_alias_then_official_then_suffix() {
        let mut state = state(json!({"phone": "13800000000"}));
        state = remember_device(&state, "DEV-123456", "官方 &amp; 名称").unwrap();
        assert_eq!("官方 & 名称", device_display_name(&state, "DEV-123456").unwrap());
        state = set_device_alias(&state, "DEV-123456", " 别名 &amp; 名称 ").unwrap();
        assert_eq!("别名 & 名称", device_display_name(&state, "DEV-123456").unwrap());
        assert_eq!("设备 654321", device_display_name(&state, "XX-654321").unwrap());
        assert_eq!("未命名设备", device_display_name(&state, "").unwrap());
    }

    #[test]
    fn stale_credentials_cannot_update_score_or_clear_new_tokens() {
        let mut state = state(json!({"phone": "test", "token": "new-main", "appToken": "new-app", "score": 10}));
        let out = parsed(&update_score_for_token(&state, "old-app", 99).unwrap());
        assert_eq!(false, out["changed"]);
        assert_eq!(10, out["state"]["score"]);
        let out = parsed(&update_score_for_token(&state, "new-app", 0).unwrap());
        assert_eq!(true, out["changed"]);
        assert_eq!(0, out["state"]["score"]);
        state = out["state"].to_string();
        let out = parsed(&invalidate_token(&state, "new-app", true).unwrap());
        assert_eq!(true, out["changed"]);
        assert_eq!("", out["state"]["appToken"]);
        assert_eq!("new-main", out["state"]["token"]);
        assert_eq!(false, parsed(&update_score_for_token(&state, "", 5).unwrap())["changed"]);
        assert_eq!(false, parsed(&update_score_for_token(&state, "new-app", -1).unwrap())["changed"]);
    }
}
