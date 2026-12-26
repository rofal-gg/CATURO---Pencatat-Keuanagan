use chrono::NaiveDate;

use crate::models::{Kind, NewTransaction, Source};
use crate::money::parse_amount;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptDraft {
    pub amount: Option<i64>,
    pub store: String,
    pub occurred_on: Option<NaiveDate>,
    pub category: String,
    pub note: String,
}

impl ReceiptDraft {
    pub fn into_new_transaction(
        self,
        wallet_id: Option<i64>,
        category_id: Option<i64>,
        fallback_date: NaiveDate,
    ) -> Option<NewTransaction> {
        let amount = self.amount?;
        Some(NewTransaction {
            wallet_id,
            category_id,
            kind: Kind::Expense,
            amount,
            to_wallet_id: None,
            note: self.note,
            occurred_on: self.occurred_on.unwrap_or(fallback_date),
            source: Source::Ocr,
            recurring_id: None,
        })
    }
}

const NOISE: [&str; 24] = [
    "NPWP", "TELP", "TELEPON", "PHONE", "NOMOR", "NO.", "STRUK", "NOTA", "KWITANSI", "TANGGAL",
    "TGL", "DATE", "TIME", "SUBTOTAL", "TUNAI", "KEMBALI", "MEMBER", "KASIR", "CASHIER", "PROMO",
    "DISKON", "HEMAT", "ITEM", "QTY",
];

const MONTHS: [(&str, &str); 24] = [
    ("JANUARI", "01"),
    ("FEBRUARI", "02"),
    ("MARET", "03"),
    ("APRIL", "04"),
    ("MEI", "05"),
    ("JUNI", "06"),
    ("JULI", "07"),
    ("AGUSTUS", "08"),
    ("SEPTEMBER", "09"),
    ("OKTOBER", "10"),
    ("NOVEMBER", "11"),
    ("DESEMBER", "12"),
    ("JAN", "01"),
    ("FEB", "02"),
    ("MAR", "03"),
    ("APR", "04"),
    ("JUN", "06"),
    ("JUL", "07"),
    ("AGU", "08"),
    ("AGS", "08"),
    ("SEP", "09"),
    ("OKT", "10"),
    ("NOV", "11"),
    ("DES", "12"),
];

pub fn parse_receipt(text: &str) -> ReceiptDraft {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let store = detect_store(&lines);
    let occurred_on = lines.iter().find_map(|line| parse_date(line));
    let category = detect_category(&store, text);
    ReceiptDraft {
        amount: detect_total(&lines),
        note: store.clone(),
        store,
        occurred_on,
        category,
    }
}

fn detect_total(lines: &[&str]) -> Option<i64> {
    let mut grand_total = None;
    let mut plain_total = None;
    for (index, line) in lines.iter().enumerate() {
        let upper = line.to_uppercase();
        if NOISE.iter().any(|marker| upper.contains(marker)) {
            continue;
        }
        let (position, length, is_grand) = if let Some(position) = upper.find("GRAND TOTAL") {
            (position, "GRAND TOTAL".len(), true)
        } else if let Some(position) = upper.find("TOTAL") {
            (position, "TOTAL".len(), false)
        } else {
            continue;
        };
        let tail = upper[position + length..]
            .trim_start_matches(|character: char| character == ':' || character.is_whitespace());
        let Some(value) = first_money(tail).or_else(|| money_on_following_line(lines, index + 1))
        else {
            continue;
        };
        if is_grand {
            grand_total = Some(value);
        } else if plain_total.is_none() {
            plain_total = Some(value);
        }
    }
    grand_total.or(plain_total)
}

fn money_on_following_line(lines: &[&str], start: usize) -> Option<i64> {
    for line in lines.iter().skip(start).take(2) {
        if line.chars().any(|character| character.is_alphabetic()) {
            return None;
        }
        if let Some(value) = money_only_line(line) {
            return Some(value);
        }
    }
    None
}

fn money_only_line(line: &str) -> Option<i64> {
    let trimmed = line.trim();
    if trimmed.is_empty() || !trimmed.chars().any(|character| character.is_ascii_digit()) {
        return None;
    }
    if looks_like_phone(trimmed) {
        return None;
    }
    parse_amount(trimmed).filter(|value| *value > 0)
}

fn first_money(text: &str) -> Option<i64> {
    for token in text.split_whitespace() {
        if !token.chars().any(|character| character.is_ascii_digit()) {
            continue;
        }
        if looks_like_phone(token) {
            continue;
        }
        let value = parse_amount(token)?;
        if value > 0 {
            return Some(value);
        }
    }
    None
}

fn looks_like_phone(token: &str) -> bool {
    let digits: String = token
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect();
    if digits.len() < 9 || digits.len() > 15 {
        return false;
    }
    let cleaned = token.trim_start_matches('+').replace(['-', ' ', '.'], "");
    cleaned.starts_with("62") || cleaned.starts_with("08")
}

fn detect_store(lines: &[&str]) -> String {
    for line in lines {
        let upper = line.to_uppercase();
        if NOISE.iter().any(|marker| upper.contains(marker)) {
            continue;
        }
        if parse_date(line).is_some() || looks_like_phone(line) {
            continue;
        }
        let letters = line
            .chars()
            .filter(|character| character.is_alphabetic())
            .count();
        let digits = line
            .chars()
            .filter(|character| character.is_ascii_digit())
            .count();
        if letters < 3 || digits > letters {
            continue;
        }
        return line.to_string();
    }
    String::new()
}

fn parse_date(line: &str) -> Option<NaiveDate> {
    let upper = line.trim().to_uppercase();
    let value = ["TANGGAL:", "TGL:", "DATE:"]
        .iter()
        .find_map(|prefix| upper.strip_prefix(prefix).map(str::trim))
        .unwrap_or(&upper);
    let first = value.split_whitespace().next()?;
    for format in [
        "%d/%m/%Y", "%d-%m-%Y", "%d.%m.%Y", "%Y-%m-%d", "%d/%m/%y", "%d-%m-%y",
    ] {
        if let Ok(date) = NaiveDate::parse_from_str(first, format) {
            return Some(date);
        }
    }
    let normalized = normalize_months(value);
    let parts: Vec<&str> = normalized
        .split_whitespace()
        .filter(|part| {
            part.chars()
                .all(|character| character.is_ascii_digit() || matches!(character, '/' | '-' | '.'))
        })
        .take(3)
        .collect();
    if parts.len() == 3 {
        let joined = parts.join(" ");
        for format in ["%d %m %Y", "%d %m %y", "%Y %m %d"] {
            if let Ok(date) = NaiveDate::parse_from_str(&joined, format) {
                return Some(date);
            }
        }
    }
    None
}

fn normalize_months(value: &str) -> String {
    value
        .split_whitespace()
        .map(|word| {
            let clean = word.trim_matches(|character: char| !character.is_ascii_alphabetic());
            MONTHS
                .iter()
                .find(|(name, _)| *name == clean)
                .map(|(_, number)| word.replace(clean, number))
                .unwrap_or_else(|| word.to_string())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn detect_category(store: &str, text: &str) -> String {
    let lower = format!("{store} {text}").to_lowercase();
    let contains = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    if contains(&[
        "kopi", "nasi", "makan", "warung", "restoran", "cafe", "kedai", "bakso", "indomie", "ayam",
        "jajan", "roti", "snack", "es teh", "es jeruk",
    ]) {
        "Makan & Minum".to_string()
    } else if contains(&[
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
    ]) {
        "Transportasi".to_string()
    } else if contains(&[
        "pln", "listrik", "pdam", "internet", "pulsa", "telkom", "bpjs", "tagihan",
    ]) {
        "Tagihan & Cicilan".to_string()
    } else {
        "Belanja & Hiburan".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_receipts_are_parsed_into_drafts() {
        let cases = [
            (
                "INDOMARET\nJl. Merdeka No. 12\n12/12/2026 14:32\nIndomie Goreng 3.500\nAqua 600ml 4.000\nSUBTOTAL 7.500\nTOTAL 7.500\nTUNAI 10.000\nKEMBALI 2.500",
                7_500,
                "INDOMARET",
                NaiveDate::from_ymd_opt(2026, 12, 12),
                "Makan & Minum",
            ),
            (
                "ALFAMART\nTANGGAL: 20/12/2026\nSnack 12.000\nSUBTOTAL 12.000\nGRAND TOTAL 12.000\nTUNAI 20.000",
                12_000,
                "ALFAMART",
                NaiveDate::from_ymd_opt(2026, 12, 20),
                "Makan & Minum",
            ),
            (
                "WARUNG MAKAN BU IBU\n12 Desember 2026\nNasi Ayam 25.000\nTOTAL: Rp 25.000,-",
                25_000,
                "WARUNG MAKAN BU IBU",
                NaiveDate::from_ymd_opt(2026, 12, 12),
                "Makan & Minum",
            ),
            (
                "TOKO SUMBER REJEKI\nNPWP 01.234.567.890.123\nTELP 0812-3456-7890\n2026-12-20\nPakaian 150.000\nTOTAL 150.000",
                150_000,
                "TOKO SUMBER REJEKI",
                NaiveDate::from_ymd_opt(2026, 12, 20),
                "Belanja & Hiburan",
            ),
            (
                "KOPI KENANGAN\n20/12/2026 09:15\nKopi Latte 32.000\nTOTAL 32.000",
                32_000,
                "KOPI KENANGAN",
                NaiveDate::from_ymd_opt(2026, 12, 20),
                "Makan & Minum",
            ),
            (
                "MART ABC\nSUBTOTAL 90.000\nTUNAI 100.000",
                0,
                "MART ABC",
                None,
                "Belanja & Hiburan",
            ),
            (
                "APOTEK SEHAT\nTOTAL 87.500\nNo Telp: 021-555-1234",
                87_500,
                "APOTEK SEHAT",
                None,
                "Belanja & Hiburan",
            ),
            (
                "SPBU PERTAMINA\n2026-11-05\nPertamax 200.000\nGRAND TOTAL Rp 200.000",
                200_000,
                "SPBU PERTAMINA",
                NaiveDate::from_ymd_opt(2026, 11, 5),
                "Transportasi",
            ),
            (
                "PASAR MODERN\n1/1/2026\nSayur 18.000\nBuah 22.000\nTOTAL 40.000\nKEMBALI 10.000\nTUNAI 50.000",
                40_000,
                "PASAR MODERN",
                NaiveDate::from_ymd_opt(2026, 1, 1),
                "Belanja & Hiburan",
            ),
            (
                "BUKU & ALAT TULIS\n20 Des 2026\nBuku 45.000\nTOTAL 45.000",
                45_000,
                "BUKU & ALAT TULIS",
                NaiveDate::from_ymd_opt(2026, 12, 20),
                "Belanja & Hiburan",
            ),
            (
                "TOKO ELEKTRONIK\nTOTAL 1.250.000\nSUBTOTAL 1.200.000\nTOTAL ITEM 2",
                1_250_000,
                "TOKO ELEKTRONIK",
                None,
                "Belanja & Hiburan",
            ),
            (
                "PLN PASCA BAYAR\nTAGIHAN 175.000\nTOTAL 175.000\nTANGGAL: 05/11/2026",
                175_000,
                "PLN PASCA BAYAR",
                NaiveDate::from_ymd_opt(2026, 11, 5),
                "Tagihan & Cicilan",
            ),
        ];
        for (text, amount, store, date, category) in cases {
            let draft = parse_receipt(text);
            let expected = (amount > 0).then_some(amount);
            assert_eq!(draft.amount, expected, "{text}");
            assert_eq!(draft.store, store, "{text}");
            assert_eq!(draft.occurred_on, date, "{text}");
            assert_eq!(draft.category, category, "{text}");
            assert_eq!(draft.note, store, "{text}");
        }
    }

    #[test]
    fn subtotal_cash_and_change_are_ignored() {
        let draft = parse_receipt(
            "TOKO\nSUBTOTAL 10.000\nTUNAI 50.000\nKEMBALI 40.000\nNPWP 12.345\nTELP 0812-1111-2222",
        );
        assert_eq!(draft.amount, None);
        assert_eq!(draft.store, "TOKO");
    }

    #[test]
    fn total_and_value_on_separate_ocr_lines_are_paired() {
        let text = "KEDAI NUSANTARA\nJl.Melati No.12Jakarta\nTelp.021-1234567\nNo.Struk\nINV-20261120-0158\nMeja\n:\n08\nKasir\nAndi\nTanggal:\n20/11/2026\nJam13.02\n2 Nasi\nGoreng Kampung\n70.000\n1 Ayam Bakar Madu\n45.000\n2 Es Teh Manis\n20.000\n1 Jus Alpukat\n25.000\nSubtotal\n160.000\nService Charge 5%\n8.000\nPBJT10%\n16.800\nTOTAL\n184.800\nTunai\n200.000\nKembalian\n15.200\n***LUNAS ***\nTerima kasih atas\nkunjungan Anda!";
        let draft = parse_receipt(text);
        assert_eq!(draft.amount, Some(184_800));
        assert_eq!(draft.store, "KEDAI NUSANTARA");
        assert_eq!(draft.occurred_on, NaiveDate::from_ymd_opt(2026, 11, 20));
        assert_eq!(draft.category, "Makan & Minum");
    }

    #[test]
    fn grand_total_wins_over_subtotal_and_item_count() {
        let draft = parse_receipt("TOKO\nSUBTOTAL 500.000\nTOTAL ITEM 4\nGRAND TOTAL 525.000");
        assert_eq!(draft.amount, Some(525_000));
    }

    #[test]
    fn empty_text_produces_empty_draft() {
        let draft = parse_receipt("  \n \n");
        assert_eq!(draft.amount, None);
        assert_eq!(draft.store, "");
        assert_eq!(draft.occurred_on, None);
    }

    #[test]
    fn draft_becomes_an_editable_ocr_transaction() {
        let draft = parse_receipt("INDOMARET\n20/12/2026\nTOTAL 45.000");
        let transaction = draft
            .clone()
            .into_new_transaction(
                Some(1),
                Some(3),
                NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            )
            .unwrap();
        assert_eq!(transaction.amount, 45_000);
        assert_eq!(transaction.kind, Kind::Expense);
        assert_eq!(transaction.source, Source::Ocr);
        assert_eq!(transaction.note, "INDOMARET");
        assert_eq!(
            transaction.occurred_on,
            NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()
        );

        let without_amount = parse_receipt("INDOMARET\nBelanja");
        assert!(
            without_amount
                .into_new_transaction(None, None, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap())
                .is_none()
        );
    }
}
