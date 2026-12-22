use chrono::NaiveDate;

use crate::models::Kind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationEvent {
    pub id: i64,
    pub package: String,
    pub title: String,
    pub body: String,
    pub received_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedNotification {
    pub package: String,
    pub title: String,
    pub body: String,
    pub amount: i64,
    pub kind: Kind,
    pub note: String,
    pub category: String,
    pub occurred_on: NaiveDate,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationDraft {
    pub id: i64,
    pub package: String,
    pub title: String,
    pub body: String,
    pub amount: i64,
    pub kind: Kind,
    pub note: String,
    pub category: String,
    pub occurred_on: NaiveDate,
    pub created_at: String,
}

const INCOME_WORDS: [&str; 13] = [
    "transfer masuk",
    "saldo masuk",
    "uang masuk",
    "dana masuk",
    "penerimaan",
    "diterima",
    "menerima",
    "refund",
    "cashback masuk",
    "kredit",
    "gaji",
    "dividen",
    "penjualan",
];

const EXPENSE_WORDS: [&str; 14] = [
    "pembayaran",
    "pembelian",
    "bayar",
    "transfer keluar",
    "kirim uang",
    "dikirim",
    "penarikan",
    "tarik tunai",
    "debit",
    "belanja",
    "tagihan",
    "biaya admin",
    "potongan",
    "keluar",
];

const GENERIC_TITLES: [&str; 18] = [
    "notifikasi",
    "notifikasi transaksi",
    "info",
    "informasi",
    "sms",
    "bank",
    "bca",
    "bni",
    "bri",
    "mandiri",
    "gopay",
    "ovo",
    "dana",
    "linkaja",
    "shopeepay",
    "shopee pay",
    "transfer",
    "pembayaran",
];

pub fn parse_notification(
    package: &str,
    title: &str,
    body: &str,
    occurred_on: NaiveDate,
    created_at: &str,
) -> Option<ParsedNotification> {
    let text = format!("{title} {body}").to_lowercase();
    if text.contains("otp") || text.contains("kode verifikasi") || text.contains("password") {
        return None;
    }
    let amount = detect_amount(&text)?;
    if amount <= 0 {
        return None;
    }
    let income_hits = INCOME_WORDS
        .iter()
        .filter(|word| text.contains(*word))
        .count();
    let expense_hits = EXPENSE_WORDS
        .iter()
        .filter(|word| text.contains(*word))
        .count();
    let kind = if income_hits > expense_hits {
        Kind::Income
    } else {
        Kind::Expense
    };
    let note = detect_note(title, body, package);
    let category = detect_category(&note, &text, kind);
    Some(ParsedNotification {
        package: package.to_string(),
        title: title.to_string(),
        body: body.to_string(),
        amount,
        kind,
        note,
        category,
        occurred_on,
        created_at: created_at.to_string(),
    })
}

fn detect_amount(text: &str) -> Option<i64> {
    let mut search = 0;
    while let Some(relative) = text[search..].find("rp") {
        let start = search + relative + 2;
        if let Some(amount) = read_number(&text[start..], true) {
            return Some(amount);
        }
        search = start;
    }
    read_number(text, false)
}

fn read_number(text: &str, has_rp: bool) -> Option<i64> {
    let trimmed = text.trim_start_matches(|ch: char| ch == '.' || ch == ':' || ch.is_whitespace());
    let end = trimmed
        .find(|ch: char| !ch.is_ascii_digit() && ch != '.' && ch != ',')
        .unwrap_or(trimmed.len());
    let token = &trimmed[..end];
    if token.is_empty() || !token.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let tail = trimmed[end..].trim_start();
    let lowered = tail.to_lowercase();
    let multiplier: i64 = if lowered.starts_with("juta") || lowered.starts_with("jt") {
        1_000_000
    } else if lowered.starts_with("ribu") || lowered.starts_with("rb") {
        1_000
    } else {
        1
    };
    if multiplier == 1 && !has_rp {
        return None;
    }

    let comma_parts: Vec<&str> = token.split(',').collect();
    let has_decimal_comma = comma_parts.len() == 2
        && comma_parts[1].len() <= 2
        && multiplier > 1
        && !token.contains('.');
    let digits: String = if has_decimal_comma {
        format!("{}{}", comma_parts[0], comma_parts[1])
    } else {
        token.chars().filter(|ch| ch.is_ascii_digit()).collect()
    };
    let mut value: i64 = digits.parse().ok()?;
    if has_decimal_comma {
        let divisor = 10_i64.pow(comma_parts[1].len() as u32);
        value = value.saturating_mul(multiplier) / divisor;
    } else {
        value = value.saturating_mul(multiplier);
    }
    if value <= 0 {
        return None;
    }
    Some(value)
}

fn detect_note(title: &str, body: &str, package: &str) -> String {
    let lower = body.to_lowercase();
    for marker in [" ke ", " di ", " dari ", " untuk "] {
        if let Some(position) = lower.find(marker) {
            let tail = &body[position + marker.len()..];
            let punctuation = tail
                .find(|ch: char| {
                    ch == '.' || ch == ',' || ch == ';' || ch == ':' || ch == '(' || ch == '\n'
                })
                .unwrap_or(tail.len());
            let money = tail.to_lowercase().find("rp").unwrap_or(tail.len());
            let mut cut = punctuation.min(money);
            while !tail.is_char_boundary(cut) {
                cut -= 1;
            }
            let words: Vec<&str> = tail[..cut]
                .split_whitespace()
                .take_while(|word| {
                    !matches!(
                        word.to_lowercase().as_str(),
                        "berhasil" | "gagal" | "pukul" | "tanggal" | "pada" | "sebesar" | "dengan"
                    )
                })
                .collect();
            let candidate = words.join(" ").trim().to_string();
            if candidate.chars().count() >= 3 && candidate.chars().count() <= 40 {
                return candidate;
            }
        }
    }
    let clean_title = title.trim();
    if !clean_title.is_empty() && !GENERIC_TITLES.contains(&clean_title.to_lowercase().as_str()) {
        return clean_title.chars().take(48).collect();
    }
    package.to_string()
}

fn detect_category(note: &str, text: &str, kind: Kind) -> String {
    if kind == Kind::Income {
        let lower = format!("{note} {text}").to_lowercase();
        if lower.contains("gaji") {
            return "Gaji".to_string();
        }
        if lower.contains("jual") || lower.contains("penjualan") || lower.contains("qris") {
            return "Penjualan".to_string();
        }
        if lower.contains("investasi") || lower.contains("dividen") || lower.contains("saham") {
            return "Investasi".to_string();
        }
        if lower.contains("bonus") || lower.contains("cashback") || lower.contains("refund") {
            return "Bonus".to_string();
        }
        return "Lain-lain".to_string();
    }
    let lower = format!("{note} {text}").to_lowercase();
    if [
        "kopi",
        "nasi",
        "makan",
        "warung",
        "restoran",
        "cafe",
        "kedai",
        "bakso",
        "ayam",
        "jajan",
        "roti",
        "snack",
        "es teh",
        "kulakan",
        "indomaret",
        "alfamart",
    ]
    .iter()
    .any(|word| lower.contains(word))
    {
        "Makan & Minum".to_string()
    } else if [
        "pertamina",
        "shell",
        "bensin",
        "spbu",
        "parkir",
        "tol",
        "grab",
        "gojek",
        "kereta",
        "maskapai",
        "tiket",
        "ojek",
    ]
    .iter()
    .any(|word| lower.contains(word))
    {
        "Transportasi".to_string()
    } else if [
        "pln", "listrik", "pdam", "internet", "pulsa", "telkom", "bpjs", "tagihan", "cicilan",
        "sewa",
    ]
    .iter()
    .any(|word| lower.contains(word))
    {
        "Tagihan & Cicilan".to_string()
    } else if ["donasi", "sedekah", "amal", "zakat"]
        .iter()
        .any(|word| lower.contains(word))
    {
        "Sosial & Amal".to_string()
    } else {
        "Belanja & Hiburan".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::money::format_rupiah;

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()
    }

    #[test]
    fn parses_bank_and_ewallet_expenses() {
        let cases = [
            (
                "BCA Mobile",
                "Pembayaran QRIS Rp 25.000 ke Kopi Kenangan berhasil",
                25_000,
                Kind::Expense,
                "Makan & Minum",
            ),
            (
                "BRI",
                "Pembelian bensin Pertamina Rp 50.000 di SPBU Sudirman",
                50_000,
                Kind::Expense,
                "Transportasi",
            ),
            (
                "PLN",
                "Tagihan listrik Rp 150.000 berhasil dibayar",
                150_000,
                Kind::Expense,
                "Tagihan & Cicilan",
            ),
            (
                "GoPay",
                "Pembayaran Rp 1.250.000 ke Indomaret",
                1_250_000,
                Kind::Expense,
                "Makan & Minum",
            ),
            (
                "DANA",
                "Transfer Rp 75 ribu ke Budi Santoso",
                75_000,
                Kind::Expense,
                "Belanja & Hiburan",
            ),
        ];
        for (title, body, amount, kind, category) in cases {
            let parsed = parse_notification("id.bca", title, body, day(), "2026-12-22")
                .unwrap_or_else(|| panic!("tidak terbaca: {body}"));
            assert_eq!(parsed.amount, amount, "{body}");
            assert_eq!(parsed.kind, kind, "{body}");
            assert_eq!(parsed.category, category, "{body}");
            assert_eq!(parsed.occurred_on, day());
        }
    }

    #[test]
    fn parses_incoming_money_and_ignores_otp() {
        let income = parse_notification(
            "id.bca",
            "BCA",
            "Transfer masuk dari PT Maju Rp 1.500.000 diterima",
            day(),
            "2026-12-22",
        )
        .unwrap();
        assert_eq!(income.amount, 1_500_000);
        assert_eq!(income.kind, Kind::Income);
        assert_eq!(format_rupiah(income.amount), "Rp 1.500.000");

        let refund = parse_notification(
            "id.gopay",
            "GoPay",
            "Refund Rp 15.000 diterima ke saldo",
            day(),
            "2026-12-22",
        )
        .unwrap();
        assert_eq!(refund.amount, 15_000);
        assert_eq!(refund.kind, Kind::Income);

        assert!(parse_notification("id.bca", "BCA", "Kode OTP Anda 123456", day(), "x").is_none());
        assert!(
            parse_notification("id.bca", "Promo", "Cashback 10% hari ini", day(), "x").is_none()
        );
        assert!(parse_notification("id.bca", "Info", "Saldo Anda Rp 0", day(), "x").is_none());
    }

    #[test]
    fn parses_decimal_juta_and_plain_rupiah() {
        let parsed = parse_notification(
            "id.mandiri",
            "Mandiri",
            "Transfer keluar Rp 1,5 juta ke Toko Besar",
            day(),
            "x",
        )
        .unwrap();
        assert_eq!(parsed.amount, 1_500_000);
        assert_eq!(parsed.note, "Toko Besar");

        let incoming = parse_notification(
            "android",
            "Bank Uji",
            "Transfer masuk dari PT Maju Rp 100.000 diterima",
            day(),
            "x",
        )
        .unwrap();
        assert_eq!(incoming.amount, 100_000);
        assert_eq!(incoming.kind, Kind::Income);
        assert_eq!(incoming.note, "PT Maju");
    }
}
