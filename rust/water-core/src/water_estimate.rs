//! Water volume estimate formatting.
//!
//! Migrated from `WaterEstimate.kt`. Java's `String.format("%.1f"/"%.0f")`
//! rounds the shortest decimal representation with HALF_UP, which differs
//! from Rust's `{:.1}` for exact ties (e.g. 2.25 -> "2.3" in Java), so we
//! reproduce Java's rounding here.

/// Formats a finite float like Java `String.format(Locale.CHINA, "%.<decimals>f", value)`.
pub fn format_half_up(value: f64, decimals: usize) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    // Rust's Display prints the shortest round-trip decimal, like Java's
    // Double.toString (without exponent for the magnitudes used here).
    let text = format!("{value}");
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    let (int_part, frac_part) = match digits.find('.') {
        Some(index) => (&digits[..index], &digits[index + 1..]),
        None => (digits, ""),
    };
    let mut int_digits: Vec<u8> = int_part.bytes().map(|b| b - b'0').collect();
    if int_digits.is_empty() {
        int_digits.push(0);
    }
    let mut frac_digits: Vec<u8> = frac_part.bytes().map(|b| b - b'0').collect();
    while frac_digits.len() <= decimals {
        frac_digits.push(0);
    }
    let round_up = frac_digits[decimals] >= 5;
    let mut kept: Vec<u8> = frac_digits[..decimals].to_vec();
    if round_up {
        let mut carry: u8 = 1;
        for digit in kept.iter_mut().rev() {
            let sum = *digit + carry;
            *digit = sum % 10;
            carry = sum / 10;
            if carry == 0 {
                break;
            }
        }
        let mut index = int_digits.len();
        while carry > 0 {
            if index == 0 {
                int_digits.insert(0, 0);
                index = 1;
            }
            index -= 1;
            let sum = int_digits[index] + carry;
            int_digits[index] = sum % 10;
            carry = sum / 10;
        }
    }
    let int_text: String = int_digits
        .iter()
        .map(|digit| char::from(b'0' + *digit))
        .collect();
    let int_trimmed = int_text.trim_start_matches('0');
    let int_text = if int_trimmed.is_empty() {
        "0"
    } else {
        int_trimmed
    };
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    out.push_str(int_text);
    if decimals > 0 {
        out.push('.');
        for digit in kept {
            out.push(char::from(b'0' + digit));
        }
    }
    out
}

/// Mirrors `WaterEstimate.waterText(scoreEquivalent)`.
pub fn water_text(score_equivalent: i32, volume_ml: f64, amount_yuan: f64) -> String {
    let millilitres =
        (f64::from(score_equivalent) * (volume_ml / amount_yuan) / 1000.0).floor();
    if millilitres >= 1000.0 {
        format!("{} L", format_half_up(millilitres / 1000.0, 1))
    } else {
        let ml = ((millilitres + 5.0) / 10.0).floor() * 10.0;
        format!("{} ml", format_half_up(ml, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ratio_matches_verified_values() {
        assert_eq!("500 ml", water_text(160, 500.0, 0.16));
        assert_eq!("230 ml", water_text(72, 500.0, 0.16));
        assert_eq!("1.0 L", water_text(335, 500.0, 0.16));
        assert_eq!("7.2 L", water_text(2288, 500.0, 0.16));
        assert_eq!("780 ml", water_text(250, 500.0, 0.16));
    }

    #[test]
    fn java_half_up_rounding_on_ties() {
        // Verified with JDK 21 String.format(Locale.CHINA, "%.1f", n/1000.0).
        assert_eq!("1.1", format_half_up(1.05, 1));
        assert_eq!("2.3", format_half_up(2.25, 1));
        assert_eq!("3.1", format_half_up(3.05, 1));
        assert_eq!("1.0", format_half_up(1.046, 1));
        assert_eq!("2.0", format_half_up(1.95, 1));
        assert_eq!("5.0", format_half_up(4.95, 1));
        assert_eq!("2.3 L", water_text(720, 500.0, 0.16));
        assert_eq!("3.1 L", water_text(976, 500.0, 0.16));
    }

    #[test]
    fn zero_decimal_and_custom_ratio() {
        assert_eq!("0 ml", water_text(0, 500.0, 0.16));
        assert_eq!("0.10", format_half_up(0.1, 2));
        assert_eq!("1.0 L", water_text(320, 500.0, 0.16));
        // 改比例 1 元 / 1000 ml 后：100 分（0.1 元）对应 100 ml
        assert_eq!("100 ml", water_text(100, 1000.0, 1.0));
        assert_eq!("2.0 L", water_text(2000, 1000.0, 1.0));
    }
}
