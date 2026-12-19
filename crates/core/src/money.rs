pub fn format_rupiah(amount: i64) -> String {
    let sign = if amount < 0 { "-" } else { "" };
    let digits = amount.unsigned_abs().to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    format!("Rp {sign}{grouped}")
}

pub fn parse_amount(value: &str) -> Option<i64> {
    let trimmed = value.trim().to_lowercase();
    let trimmed = trimmed.strip_prefix("rp").unwrap_or(&trimmed).trim();
    let negative = trimmed.starts_with('-');
    let cleaned: String = trimmed.chars().filter(|ch| ch.is_ascii_digit()).collect();
    if cleaned.is_empty() {
        return None;
    }
    let amount = cleaned.parse::<i64>().ok()?;
    Some(if negative { -amount } else { amount })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_uses_dot_as_thousand_separator() {
        assert_eq!(format_rupiah(1_250_000), "Rp 1.250.000");
        assert_eq!(format_rupiah(15_000), "Rp 15.000");
        assert_eq!(format_rupiah(1_000), "Rp 1.000");
        assert_eq!(format_rupiah(999), "Rp 999");
        assert_eq!(format_rupiah(0), "Rp 0");
        assert_eq!(format_rupiah(-5_000), "Rp -5.000");
    }

    #[test]
    fn parse_accepts_display_and_plain_forms() {
        assert_eq!(parse_amount("Rp15.000"), Some(15_000));
        assert_eq!(parse_amount("1.250.000"), Some(1_250_000));
        assert_eq!(parse_amount("15000"), Some(15_000));
        assert_eq!(parse_amount("Rp -5.000"), Some(-5_000));
        assert_eq!(parse_amount(""), None);
        assert_eq!(parse_amount("abc"), None);
    }
}
