//! App release version parsing, ordering and GitHub release selection.
//!
//! Migrated from `AppUpdates.kt` (`ReleaseVersion` and `AppUpdates.newest` /
//! `shouldCheck`). Networking and Android preferences stay in Kotlin.

use regex::Regex;
use serde_json::{json, Map, Value};
use std::cmp::Ordering;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseVersion {
    major: i64,
    minor: i64,
    patch: i64,
    suffix: Option<String>,
    revision: i64,
}

impl ReleaseVersion {
    fn ordering_key(&self) -> (i64, i64, i64, i64, &str, i64) {
        (
            self.major,
            self.minor,
            self.patch,
            if self.suffix.is_none() { 1 } else { 0 },
            self.suffix.as_deref().unwrap_or(""),
            self.revision,
        )
    }

    pub fn to_json(&self) -> String {
        json!({
            "major": self.major,
            "minor": self.minor,
            "patch": self.patch,
            "suffix": self.suffix,
            "revision": self.revision,
        })
        .to_string()
    }
}

impl Ord for ReleaseVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.ordering_key().cmp(&other.ordering_key())
    }
}

impl PartialOrd for ReleaseVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn version_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        // `-personal.N` / `-alpha.N` 等通道号后允许再带一个可选的版本文案后缀，例如
        // `5.6.2-personal.5-liquid-glass`、`5.6.2-personal.4-bocchi`。文案不参与排序，
        // 同一 base 版本内仍按通道 + revision 数字比较。
        Regex::new(r"^v?(\d+)\.(\d+)\.(\d+)(?:-(personal|alpha|beta|rc)\.(\d+)(?:-[0-9a-z][0-9a-z-]*)?)?$")
            .expect("valid release version regex")
    })
}

fn parse_long(text: &str) -> Option<i64> {
    text.parse::<i64>().ok()
}

/// Mirrors `ReleaseVersion.parse`: anchored match, `Long` overflow yields null.
pub fn parse_version(value: &str) -> Option<ReleaseVersion> {
    let captures = version_regex().captures(value)?;
    let major = parse_long(captures.get(1)?.as_str())?;
    let minor = parse_long(captures.get(2)?.as_str())?;
    let patch = parse_long(captures.get(3)?.as_str())?;
    let suffix = captures
        .get(4)
        .map(|m| m.as_str().to_string())
        .filter(|s| !s.is_empty());
    let revision = match captures.get(5) {
        Some(m) if !m.as_str().is_empty() => parse_long(m.as_str())?,
        _ => 0,
    };
    Some(ReleaseVersion {
        major,
        minor,
        patch,
        suffix,
        revision,
    })
}

pub fn parse_version_json(value: &str) -> Option<String> {
    parse_version(value).map(|version| version.to_json())
}

fn version_from_json(json_text: &str) -> Option<ReleaseVersion> {
    let value: Value = serde_json::from_str(json_text).ok()?;
    let obj = value.as_object()?;
    Some(ReleaseVersion {
        major: obj.get("major")?.as_i64()?,
        minor: obj.get("minor")?.as_i64()?,
        patch: obj.get("patch")?.as_i64()?,
        suffix: match obj.get("suffix") {
            Some(Value::String(s)) => Some(s.clone()),
            _ => None,
        },
        revision: obj.get("revision")?.as_i64()?,
    })
}

/// Compares two version JSON objects produced by `parse_version_json`.
pub fn compare_versions_json(left: &str, right: &str) -> Option<i32> {
    let left = version_from_json(left)?;
    let right = version_from_json(right)?;
    Some(match left.cmp(&right) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    })
}

fn opt_bool(obj: &Map<String, Value>, key: &str) -> bool {
    match obj.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

fn value_to_i64(value: &Value) -> i64 {
    match value {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        Value::String(s) => s.trim().parse::<i64>().unwrap_or(0),
        Value::Bool(b) => i64::from(*b),
        _ => 0,
    }
}

fn opt_string(obj: &Map<String, Value>, key: &str) -> String {
    match obj.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// Mirrors `AppUpdates.newest`: skips drafts, unsupported tags, unready APK
/// assets and (unless opted in) pre-releases, then returns the highest version
/// together with the direct download URL / size / digest of its release APK.
pub fn newest(releases_json: &str, include_prereleases: bool) -> Option<String> {
    let value: Value = serde_json::from_str(releases_json).ok()?;
    let releases = value.as_array()?;
    let mut best: Option<(ReleaseVersion, String, String, bool, String, i64, String)> = None;
    for item in releases {
        let Some(obj) = item.as_object() else {
            continue;
        };
        if opt_bool(obj, "draft") {
            continue;
        }
        let tag = opt_string(obj, "tag_name");
        let Some(version) = parse_version(&tag) else {
            continue;
        };
        let preview = opt_bool(obj, "prerelease") || version.suffix.is_some();
        if preview && !include_prereleases {
            continue;
        }
        let Some(Value::Array(assets)) = obj.get("assets") else {
            continue;
        };
        let expected_name = format!("WaterWidget-{tag}-release.apk");
        let ready_asset = assets.iter().find_map(|asset| {
            let asset = asset.as_object()?;
            if opt_string(asset, "name") != expected_name {
                return None;
            }
            let size = asset.get("size").map(value_to_i64).unwrap_or(0);
            if size <= 0 {
                return None;
            }
            let state = match asset.get("state") {
                Some(Value::String(s)) => s.as_str(),
                _ => "uploaded",
            };
            if state != "uploaded" {
                return None;
            }
            let url = opt_string(asset, "browser_download_url");
            let digest = opt_string(asset, "digest");
            Some((url, size, digest))
        });
        let Some((apk_url, apk_size, apk_digest)) = ready_asset else {
            continue;
        };
        let notes: String = opt_string(obj, "body").chars().take(8000).collect();
        let replace = match &best {
            None => true,
            Some((current, _, _, _, _, _, _)) => version > *current,
        };
        if replace {
            best = Some((version, tag, notes, preview, apk_url, apk_size, apk_digest));
        }
    }
    best.map(|(version, tag, notes, prerelease, apk_url, apk_size, apk_digest)| {
        json!({
            "tag": tag,
            "version": {
                "major": version.major,
                "minor": version.minor,
                "patch": version.patch,
                "suffix": version.suffix,
                "revision": version.revision,
            },
            "notes": notes,
            "prerelease": prerelease,
            "apkUrl": apk_url,
            "apkSize": apk_size,
            "apkDigest": apk_digest,
        })
        .to_string()
    })
}

fn policy_interval(policy: &str) -> Option<i64> {
    match policy {
        "OFF" => Some(i64::MAX),
        "ON_OPEN" => Some(0),
        "DAILY" => Some(86_400_000),
        "WEEKLY" => Some(604_800_000),
        _ => None,
    }
}

/// Mirrors `AppUpdates.shouldCheck`: disabled policy never checks; a zero
/// last-attempt, clock rollback or elapsed interval triggers a check.
pub fn should_check(policy: &str, now: i64, last: i64) -> bool {
    let Some(interval) = policy_interval(policy) else {
        return false;
    };
    if policy == "OFF" {
        return false;
    }
    let elapsed = now.checked_sub(last);
    last == 0 || now < last || elapsed.map(|d| d >= interval).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn release(tag: &str, preview: bool, draft: bool, size: i64) -> Value {
        json!({
            "tag_name": tag,
            "prerelease": preview,
            "draft": draft,
            "assets": [{
                "name": format!("WaterWidget-{tag}-release.apk"),
                "size": size,
                "state": "uploaded",
            }],
        })
    }

    fn newest_tag(tags: &[Value], include_prereleases: bool) -> Option<String> {
        let input = Value::Array(tags.to_vec()).to_string();
        newest(&input, include_prereleases)
            .map(|raw| {
                let obj: Value = serde_json::from_str(&raw).unwrap();
                obj["tag"].as_str().unwrap().to_string()
            })
    }

    #[test]
    fn uses_numeric_versions_instead_of_release_or_lexicographic_order() {
        let tags = vec![
            release("v5.9.9", false, false, 100),
            release("v5.10.0", false, false, 100),
            release("v5.4.6", false, false, 100),
        ];
        assert_eq!(Some("v5.10.0".to_string()), newest_tag(&tags, false));
        let stable = parse_version("5.4.4").unwrap();
        let personal10 = parse_version("5.4.4-personal.10").unwrap();
        let personal2 = parse_version("5.4.4-personal.2").unwrap();
        assert!(stable > personal10);
        assert!(personal10 > personal2);
        // Theme / build descriptors after the personal revision must parse and order by revision.
        let bocchi = parse_version("v5.6.2-personal.4-bocchi").unwrap();
        let liquid = parse_version("v5.6.2-personal.5-liquid-glass").unwrap();
        let next = parse_version("v5.6.2-personal.6").unwrap();
        assert_eq!(Some("personal".to_string()), liquid.suffix);
        assert_eq!(5, liquid.revision);
        assert!(liquid > bocchi);
        assert!(next > liquid);
        assert!(parse_version("v5.6.2-personal.5-liquid glass").is_none());
        assert!(parse_version("v5.6.2-personal.5-../../etc").is_none());
        assert!(parse_version("v5.4.6/../../external").is_none());
        assert!(parse_version("v999999999999999999999.0.0").is_none());
        assert_eq!(Ordering::Equal, parse_version("v5.4.4").unwrap().cmp(&stable));
    }

    #[test]
    fn ignores_drafts_missing_apks_and_requires_opt_in_for_previews() {
        let mut tags = vec![
            release("v5.4.2-personal.1", true, true, 100),
            release("v5.4.5", true, false, 100),
            release("v5.4.6", false, false, 0),
        ];
        assert_eq!(None, newest_tag(&tags, false));
        assert_eq!(Some("v5.4.5".to_string()), newest_tag(&tags, true));
        tags.push(release("v5.4.6", false, false, 100));
        assert_eq!(Some("v5.4.6".to_string()), newest_tag(&tags, false));
    }

    #[test]
    fn preview_suffix_is_not_treated_as_stable_when_github_flag_is_wrong() {
        assert_eq!(
            None,
            newest_tag(&[release("v9.0.0-personal.1", false, false, 100)], false)
        );
    }

    #[test]
    fn personal_theme_suffix_releases_are_selectable_when_previews_are_included() {
        let tags = vec![
            release("v5.6.2-personal.4-bocchi", true, false, 100),
            release("v5.6.2-personal.5-liquid-glass", true, false, 100),
        ];
        assert_eq!(
            Some("v5.6.2-personal.5-liquid-glass".to_string()),
            newest_tag(&tags, true)
        );
        let next = vec![release("v5.6.2-personal.6", true, false, 100)];
        assert_eq!(Some("v5.6.2-personal.6".to_string()), newest_tag(&next, true));
    }

    #[test]
    fn auto_check_policy_handles_intervals_disabled_state_and_clock_rollback() {
        assert!(!should_check("OFF", 100, 0));
        assert!(should_check("DAILY", 100, 0));
        assert!(!should_check("DAILY", 200, 100));
        assert!(should_check("DAILY", 86_400_100, 100));
        assert!(should_check("DAILY", 50, 100));
        assert!(should_check("ON_OPEN", 100, 100));
        assert!(!should_check("WEEKLY", 604_800_099, 100));
        assert!(should_check("WEEKLY", 604_800_100, 100));
    }

    #[test]
    fn newest_returns_version_notes_and_prerelease_flag() {
        let tags = vec![json!({
            "tag_name": "v5.5.0",
            "prerelease": false,
            "draft": false,
            "body": "说明",
            "assets": [{
                "name": "WaterWidget-v5.5.0-release.apk",
                "size": 10,
                "state": "uploaded",
                "browser_download_url": "https://github.com/l77788/life-798/releases/download/v5.5.0/WaterWidget-v5.5.0-release.apk",
                "digest": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            }],
        })];
        let raw = newest(&Value::Array(tags).to_string(), false).unwrap();
        let obj: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!("v5.5.0", obj["tag"]);
        assert_eq!("说明", obj["notes"]);
        assert_eq!(false, obj["prerelease"]);
        assert_eq!(5, obj["version"]["major"]);
        assert_eq!(
            "https://github.com/l77788/life-798/releases/download/v5.5.0/WaterWidget-v5.5.0-release.apk",
            obj["apkUrl"]
        );
        assert_eq!(10, obj["apkSize"]);
        assert_eq!(
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            obj["apkDigest"]
        );
        let parsed = parse_version_json("v5.5.0").unwrap();
        assert_eq!(
            Some(0),
            compare_versions_json(&parsed, &parse_version_json("v5.5.0").unwrap())
        );
    }
}
