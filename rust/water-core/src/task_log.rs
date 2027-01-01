//! User-facing task run log formatting, success aggregation and grouping.
//!
//! Migrated from `ui/TaskLogFormatter.kt`.

use regex::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;

fn account_prefix() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\[(.+?)]\s+(.+)$").expect("valid account prefix regex"))
}

fn account_header() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^-+\s*\[(.+?)]\s+通道.+?-+$").expect("valid header regex"))
}

fn account_result() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\[(.+?)]\s+本账号(?:预计)?获得\s+(\d+)\s+分$").expect("valid result regex")
    })
}

fn all_done() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^=+\s*全部完成，本次(?:预计)?获得\s+(\d+)\s+分\s*=+$").expect("valid all-done regex")
    })
}

fn partial_done() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^=+\s*任务结束，部分未完成，本次(?:预计)?获得\s+(\d+)\s+分\s*=+$")
            .expect("valid partial-done regex")
    })
}

fn task_plan() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\[\d+/\d+]\s+\[(?:APP|支付宝)]").expect("valid plan regex"))
}

fn sign_in_success() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\[(.+?)]\s+签到成功\s+\+(\d+)分(?:（重试）)?$").expect("valid sign-in regex")
    })
}

fn sign_in_reward() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\[(.+?)]\s+连签奖励\s+\+(\d+)分(（.+）)?$").expect("valid reward regex")
    })
}

fn mission_success() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\[(.+?)]\s+(\[(?:APP|支付宝)])\s+(.+)：成功\s+\+(\d+)分$")
            .expect("valid mission regex")
    })
}

fn mission_round() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+\(\d+/\d+\)$").expect("valid round regex"))
}

fn whitespace() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s+").expect("valid whitespace regex"))
}

fn group(captures: &regex::Captures, index: usize) -> String {
    captures
        .get(index)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

pub fn readable_text(message: &str) -> String {
    message
        .replace("核验累计积分变化", "正在确认积分到账")
        .replace("无可用 Token", "尚未登录")
        .replace("已核验新增", "已确认增加")
        .replace("已核验增加", "已确认增加")
        .replace("此前已核验积分", "此前已确认的积分")
        .replace("到账核验失败", "暂时无法确认到账")
        .replace("到账待核验", "等待确认到账")
        .replace("重试仍受限", "再次尝试仍被拒绝")
}

#[derive(Clone, Debug)]
struct SuccessRecord {
    label: String,
    unit_score: i64,
}

fn success_record(line: &str) -> Option<SuccessRecord> {
    if let Some(captures) = sign_in_success().captures(line) {
        return Some(SuccessRecord {
            label: format!("[{}] 签到成功", group(&captures, 1)),
            unit_score: group(&captures, 2).parse().ok()?,
        });
    }
    if let Some(captures) = sign_in_reward().captures(line) {
        return Some(SuccessRecord {
            label: format!("[{}] 连签奖励{}", group(&captures, 1), group(&captures, 3)),
            unit_score: group(&captures, 2).parse().ok()?,
        });
    }
    if let Some(captures) = mission_success().captures(line) {
        let task_name = mission_round()
            .replace(&group(&captures, 3), "")
            .to_string();
        return Some(SuccessRecord {
            label: format!(
                "[{}] {} {}",
                group(&captures, 1),
                group(&captures, 2),
                task_name
            ),
            unit_score: group(&captures, 4).parse().ok()?,
        });
    }
    None
}

fn render_success(success: &SuccessRecord, count: i64) -> String {
    let total = success.unit_score * count;
    if count == 1 {
        format!("{} +{}分", success.label, total)
    } else {
        format!(
            "{} +{}分（{}分 × {}）",
            success.label, total, success.unit_score, count
        )
    }
}

fn count_for(line: &str, success: &SuccessRecord) -> Option<i64> {
    if line == render_success(success, 1) {
        return Some(1);
    }
    let pattern = format!(
        r"^{} \+\d+分（{}分 × (\d+)）$",
        regex::escape(&success.label),
        success.unit_score
    );
    let re = Regex::new(&pattern).ok()?;
    re.captures(line)
        .and_then(|captures| captures.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
}

fn append_success(logs: &[String], success: &SuccessRecord) -> Vec<String> {
    let existing_index = logs.iter().position(|line| count_for(line, success).is_some());
    let Some(index) = existing_index else {
        let mut out = logs.to_vec();
        out.push(render_success(success, 1));
        return out;
    };
    let Some(count) = count_for(&logs[index], success) else {
        let mut out = logs.to_vec();
        out.push(render_success(success, 1));
        return out;
    };
    let mut out = logs.to_vec();
    out[index] = render_success(success, count + 1);
    out
}

/// Mirrors `TaskLogFormatter.format`.
pub fn format(raw: &str) -> Option<String> {
    let line = raw.trim();
    if line.trim().is_empty() {
        return None;
    }
    if line.contains("已核验增加") {
        return Some(line.trim_matches('=').trim().to_string());
    }
    if let Some(success) = success_record(line) {
        return Some(render_success(&success, 1));
    }
    if let Some(captures) = account_header().captures(line) {
        return Some(format!("正在处理：{}", group(&captures, 1)));
    }
    if let Some(captures) = account_result().captures(line) {
        return Some(format!(
            "[{}] 完成 · 获得 {} 分",
            group(&captures, 1),
            group(&captures, 2)
        ));
    }
    if let Some(captures) = all_done().captures(line) {
        return Some(format!("全部完成 · 本次获得 {} 分", group(&captures, 1)));
    }
    if let Some(captures) = partial_done().captures(line) {
        return Some(format!(
            "任务结束 · 部分未完成 · 本次获得 {} 分",
            group(&captures, 1)
        ));
    }
    if line.contains("首页任务中心：一键运行全部账号") {
        return Some("开始运行全部账号".to_string());
    }
    if line.contains("安全通道并发执行")
        || line.contains("共享账号标识")
        || line.contains("当前积分:")
        || line.contains("官方 App 任务数:")
        || line.starts_with("待执行 ")
        || line.contains("每日签到: 未签到")
        || line.contains("每日签到: 无签到数据")
        || task_plan().is_match(line)
    {
        return None;
    }
    let cleaned = line.replace("❌ ", "").replace("⏳ ", "");
    Some(whitespace().replace_all(&cleaned, " ").to_string())
}

/// Mirrors `TaskLogFormatter.append`.
pub fn append(logs_json: &str, raw: &str, max_entries: i64) -> Result<String, String> {
    let logs: Vec<String> = serde_json::from_str(logs_json).map_err(|e| e.to_string())?;
    let line = raw.trim();
    let mut updated = if let Some(success) = success_record(line) {
        append_success(&logs, &success)
    } else {
        let Some(display_line) = format(line) else {
            return serde_json::to_string(&logs).map_err(|e| e.to_string());
        };
        let mut out = logs;
        out.push(display_line);
        out
    };
    let keep = max_entries.max(1) as usize;
    if updated.len() > keep {
        updated = updated.split_off(updated.len() - keep);
    }
    serde_json::to_string(&updated).map_err(|e| e.to_string())
}

/// Mirrors `TaskLogFormatter.groupByAccount`.
pub fn group_by_account(logs_json: &str) -> Result<String, String> {
    let logs: Vec<String> = serde_json::from_str(logs_json).map_err(|e| e.to_string())?;
    let mut groups: Vec<(Option<String>, Vec<String>)> = Vec::new();
    for line in logs {
        let (account, message) = if let Some(rest) = line.strip_prefix("正在处理：") {
            (Some(rest.to_string()), "开始处理".to_string())
        } else if let Some(captures) = account_prefix().captures(&line) {
            (Some(group(&captures, 1)), group(&captures, 2))
        } else {
            (None, line)
        };
        if let Some(existing) = groups
            .iter_mut()
            .find(|(existing_account, _)| *existing_account == account)
        {
            existing.1.push(message);
        } else {
            groups.push((account, vec![message]));
        }
    }
    // Stable sort by account (null sorts as empty string), mirroring `sortedBy`.
    groups.sort_by(|left, right| {
        let left_key = left.0.as_deref().unwrap_or("");
        let right_key = right.0.as_deref().unwrap_or("");
        left_key.cmp(right_key)
    });
    let out: Vec<Value> = groups
        .into_iter()
        .map(|(account, mut lines)| {
            lines.reverse();
            json!({ "account": account, "lines": lines })
        })
        .collect();
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

/// Mirrors `TaskLogFormatter.isFailure`.
pub fn is_failure(line: &str) -> bool {
    line.contains("❌")
        || line.contains("失败")
        || line.contains("错误")
        || line.contains("部分未完成")
        || line.contains("重试仍受限")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_internal_scheduling_details() {
        assert_eq!(None, format("共 2 个账号，分为 1 个安全通道并发执行；共享账号标识、uid 或 Token 的账号将串行执行。"));
        assert_eq!(None, format("[测试账号] 每日签到: 未签到，优先执行"));
        assert_eq!(None, format("   "));
    }

    #[test]
    fn converts_account_header_to_readable_progress() {
        assert_eq!(
            Some("正在处理：测试账号".to_string()),
            format("---------- [测试账号] 通道 1/2，账号 1/2 ----------")
        );
    }

    #[test]
    fn keeps_mission_results_and_final_summaries() {
        assert_eq!(None, format("[1/8] [APP] 浏览任务 +10分"));
        assert_eq!(
            Some("[测试账号] [APP] 浏览任务 +10分".to_string()),
            format("[测试账号] [APP] 浏览任务：成功 +10分")
        );
        assert_eq!(Some("✅ 已提交 +10分".to_string()), format("✅ 已提交 +10分"));
        assert_eq!(
            Some("[测试账号] 完成 · 获得 80 分".to_string()),
            format("[测试账号] 本账号预计获得 80 分")
        );
        assert_eq!(
            Some("全部完成 · 本次获得 80 分".to_string()),
            format("===== 全部完成，本次预计获得 80 分 =====")
        );
        assert_eq!(
            Some("全部完成 · 本次获得 80 分".to_string()),
            format("===== 全部完成，本次获得 80 分 =====")
        );
        assert_eq!(
            Some("任务结束 · 部分未完成 · 本次获得 30 分".to_string()),
            format("===== 任务结束，部分未完成，本次获得 30 分 =====")
        );
        assert_eq!(
            Some("✅ 已提交 +10分".to_string()),
            format("  ✅   已提交   +10分  ")
        );
    }

    #[test]
    fn readable_text_and_failure_classification() {
        assert_eq!("正在确认积分到账", readable_text("核验累计积分变化"));
        assert_eq!("尚未登录", readable_text("无可用 Token"));
        assert_eq!("再次尝试仍被拒绝", readable_text("重试仍受限"));
        assert!(is_failure("❌ 出错了"));
        assert!(is_failure("任务失败"));
        assert!(is_failure("部分未完成"));
        assert!(!is_failure("全部完成"));
    }

    #[test]
    fn keeps_each_account_line_separate() {
        let logs = append("[]", "[账号甲] 签到成功 +5分", 80).unwrap();
        let logs = append(&logs, "[账号乙] 签到成功 +5分", 80).unwrap();
        assert_eq!(
            json!(["[账号甲] 签到成功 +5分", "[账号乙] 签到成功 +5分"]).to_string(),
            logs
        );
    }

    #[test]
    fn aggregates_mission_rounds_within_one_account() {
        let mut logs = "[]".to_string();
        logs = append(&logs, "[账号甲] [APP] 浏览任务 (1/2)：成功 +10分", 80).unwrap();
        logs = append(&logs, "[账号甲] [APP] 浏览任务 (2/2)：成功 +10分", 80).unwrap();
        logs = append(&logs, "[账号乙] [APP] 浏览任务 (1/2)：成功 +10分", 80).unwrap();
        logs = append(&logs, "[账号乙] [支付宝] 浏览任务：成功 +10分", 80).unwrap();
        assert_eq!(
            json!([
                "[账号甲] [APP] 浏览任务 +20分（10分 × 2）",
                "[账号乙] [APP] 浏览任务 +10分",
                "[账号乙] [支付宝] 浏览任务 +10分"
            ])
            .to_string(),
            logs
        );
    }

    #[test]
    fn recheck_messages_stay_under_their_account() {
        let messages = [
            "复查发现仍有 2 次任务未完成，继续第 2 轮执行",
            "复查确认今日任务已全部完成",
        ];
        let mut logs = "[]".to_string();
        for message in messages {
            logs = append(&logs, &format!("  [测试账号] {message}"), 80).unwrap();
        }
        let grouped: Value = serde_json::from_str(&group_by_account(&logs).unwrap()).unwrap();
        assert_eq!(
            json!([{
                "account": "测试账号",
                "lines": [
                    "复查确认今日任务已全部完成",
                    "复查发现仍有 2 次任务未完成，继续第 2 轮执行"
                ]
            }]),
            grouped
        );
    }

    #[test]
    fn grouping_keeps_tasks_under_account_and_sorts_by_account() {
        let logs = json!([
            "正在处理：测试账号",
            "[测试账号] 签到成功 +5分",
            "[测试账号] [APP] 浏览任务 +10分",
            "未归属行"
        ])
        .to_string();
        let grouped: Value = serde_json::from_str(&group_by_account(&logs).unwrap()).unwrap();
        let arr = grouped.as_array().unwrap();
        assert_eq!(2, arr.len());
        assert!(arr[0]["account"].is_null());
        assert_eq!(json!(["未归属行"]), arr[0]["lines"]);
        assert_eq!("测试账号", arr[1]["account"]);
        assert_eq!(
            json!(["[APP] 浏览任务 +10分", "签到成功 +5分", "开始处理"]),
            arr[1]["lines"]
        );
    }

    #[test]
    fn append_respects_max_entries_and_ignores_hidden_lines() {
        let logs = append("[]", "安全通道并发执行", 80).unwrap();
        assert_eq!("[]", logs);
        let mut logs = "[]".to_string();
        for index in 0..5 {
            logs = append(&logs, &format!("第 {index} 行"), 3).unwrap();
        }
        let arr: Value = serde_json::from_str(&logs).unwrap();
        assert_eq!(json!(["第 2 行", "第 3 行", "第 4 行"]), arr);
    }
}
