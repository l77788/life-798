//! Daily sign-in and consecutive-day reward planning.
//!
//! Migrated from `DailySignInPlanner.kt`.

use serde_json::{json, Value};

const VALID_WEEK_MASK: i32 = 0b1111111;

/// Returns the plan as a JSON object consumed by `DailySignInPlanner.plan`.
pub fn plan(
    week_mask: i32,
    week_day: i32,
    ad_id: Option<&str>,
    score: i32,
    rules_json: &str,
) -> Result<String, String> {
    if !(1..=7).contains(&week_day) {
        return Err("weekDay 必须在 1..7 之间".to_string());
    }
    let normalized_week = week_mask & VALID_WEEK_MASK;
    let today_bit = 1i32 << (week_day - 1);
    let already_signed = normalized_week & today_bit != 0;
    let new_week = normalized_week | today_bit;

    let rules: Vec<Value> = if rules_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(rules_json).map_err(|e| e.to_string())?
    };

    let mut rewards: Vec<Value> = Vec::new();
    if !already_signed {
        for rule in &rules {
            let Some(obj) = rule.as_object() else { continue };
            let rule_mask = obj.get("weekMask").and_then(Value::as_i64).unwrap_or(0) as i32;
            let rule_score = obj.get("score").and_then(Value::as_i64).unwrap_or(0) as i32;
            let description = obj
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let valid_rule = rule_mask > 0
                && rule_mask & VALID_WEEK_MASK == rule_mask
                && rule_score > 0;
            let was_satisfied = normalized_week & rule_mask == rule_mask;
            let is_satisfied = new_week & rule_mask == rule_mask;
            if valid_rule && !was_satisfied && is_satisfied {
                rewards.push(json!({ "score": rule_score, "description": description }));
            }
        }
    }
    let base_score = score.max(0);
    let bonus_score: i32 = rewards
        .iter()
        .map(|reward| reward["score"].as_i64().unwrap_or(0) as i32)
        .sum();
    let result = json!({
        "weekDay": week_day,
        "adId": ad_id.unwrap_or("").trim(),
        "alreadySigned": already_signed,
        "newWeek": new_week,
        "baseScore": base_score,
        "bonusScore": bonus_score,
        "totalScore": base_score + bonus_score,
        "rewards": rewards,
    });
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn plan_json(week_mask: i32, week_day: i32, ad_id: &str, score: i32, rules: &str) -> Value {
        serde_json::from_str(&plan(week_mask, week_day, Some(ad_id), score, rules).unwrap()).unwrap()
    }

    #[test]
    fn plans_sign_in_when_todays_bit_is_clear() {
        let p = plan_json(0b0000010, 1, "DAILY_CHECK_IN", 5, "[]");
        assert_eq!(false, p["alreadySigned"]);
        assert_eq!(5, p["baseScore"]);
        assert_eq!(5, p["totalScore"]);
    }

    #[test]
    fn skips_sign_in_when_todays_bit_is_set() {
        let p = plan_json(1 << 6, 7, "DAILY_CHECK_IN", 5, "[]");
        assert_eq!(true, p["alreadySigned"]);
        assert_eq!(0, p["bonusScore"]);
        assert_eq!(0, p["rewards"].as_array().unwrap().len());
    }

    #[test]
    fn normalizes_blank_ad_id_and_negative_score() {
        let p = plan_json(0, 3, " ", -1, "[]");
        assert_eq!("", p["adId"]);
        assert_eq!(0, p["baseScore"]);
        assert_eq!(0, p["totalScore"]);
    }

    #[test]
    fn adds_reward_when_third_day_is_first_reached() {
        let rules = r#"[{"weekMask":7,"score":5,"description":" 连签3天 "}]"#;
        let p = plan_json(0b0000011, 3, "DAILY_CHECK_IN", 5, rules);
        assert_eq!(0b0000111, p["newWeek"]);
        assert_eq!(5, p["bonusScore"]);
        assert_eq!(10, p["totalScore"]);
        assert_eq!("连签3天", p["rewards"][0]["description"]);
    }

    #[test]
    fn does_not_repeat_already_satisfied_reward() {
        let rules = r#"[{"weekMask":7,"score":5,"description":"连签3天"}]"#;
        let p = plan_json(0b0001111, 5, "DAILY_CHECK_IN", 5, rules);
        assert_eq!(0, p["bonusScore"]);
        assert_eq!(0, p["rewards"].as_array().unwrap().len());
        assert_eq!(5, p["totalScore"]);
    }

    #[test]
    fn adds_multiple_rewards_reached_by_same_sign_in() {
        let rules = r#"[{"weekMask":7,"score":5,"description":"连签3天"},{"weekMask":5,"score":2,"description":"周一周三"}]"#;
        let p = plan_json(0b0000011, 3, "DAILY_CHECK_IN", 5, rules);
        assert_eq!(7, p["bonusScore"]);
        assert_eq!(12, p["totalScore"]);
        assert_eq!(2, p["rewards"].as_array().unwrap().len());
    }

    #[test]
    fn ignores_invalid_and_negative_reward_rules() {
        let rules = r#"[{"weekMask":0,"score":10,"description":"空规则"},{"weekMask":128,"score":10,"description":"越界规则"},{"weekMask":1,"score":-3,"description":"负分规则"}]"#;
        let p = plan_json(0, 1, "DAILY_CHECK_IN", 5, rules);
        assert_eq!(0, p["bonusScore"]);
        assert_eq!(0, p["rewards"].as_array().unwrap().len());
        assert_eq!(5, p["totalScore"]);
    }

    #[test]
    fn rejects_invalid_weekday() {
        assert!(plan(0, 0, Some("DAILY_CHECK_IN"), 5, "[]").is_err());
        assert!(plan(0, 8, Some("DAILY_CHECK_IN"), 5, "[]").is_err());
    }
}
