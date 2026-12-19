use chrono::NaiveDate;

use crate::models::{CategoryKind, Kind, NewTransaction, Source};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Utterance {
    pub amount: Option<i64>,
    pub kind: Kind,
    pub category: String,
    pub note: String,
}

impl Utterance {
    pub fn into_new_transaction(
        self,
        wallet_id: Option<i64>,
        category_id: Option<i64>,
        occurred_on: NaiveDate,
    ) -> Option<NewTransaction> {
        let amount = self.amount?;
        Some(NewTransaction {
            wallet_id,
            category_id,
            kind: self.kind,
            amount,
            to_wallet_id: None,
            note: self.note,
            occurred_on,
            source: Source::Voice,
            recurring_id: None,
        })
    }
}

pub fn category_kind(kind: Kind) -> CategoryKind {
    match kind {
        Kind::Income => CategoryKind::Income,
        _ => CategoryKind::Expense,
    }
}

pub fn parse_utterance(text: &str) -> Utterance {
    let lower = text.to_lowercase();
    let tokens: Vec<String> = lower
        .split_whitespace()
        .map(|token| token.strip_prefix("rp").unwrap_or(token).to_string())
        .collect();
    let amount = parse_amount_tokens(&tokens);
    let kind = detect_kind(&lower);
    let category = detect_category(&lower, kind);
    let note = build_note(&tokens, amount.used.iter().copied());

    Utterance {
        amount: amount.value,
        kind,
        category,
        note,
    }
}

struct AmountParse {
    value: Option<i64>,
    used: Vec<bool>,
}

enum TokenKind {
    Digit(DigitValue),
    Role(Role),
}

struct DigitValue {
    whole: i64,
    fraction: Option<(i64, u32)>,
    scale: i64,
}

enum Role {
    Unit(i64),
    Whole(i64),
    Teen,
    Puluh,
    Ratus,
    Ribu,
    Juta,
    Miliar,
    Half,
}

fn parse_amount_tokens(tokens: &[String]) -> AmountParse {
    let mut used = vec![false; tokens.len()];
    let mut total = 0_i64;
    let mut group = 0_i64;
    let mut last_unit = 0_i64;
    let mut pending_fraction: Option<(i64, i64, u32)> = None;
    let mut half = false;
    let mut found = false;

    let mut index = 0;
    while index < tokens.len() {
        if tokens[index] == "rp" {
            used[index] = true;
            index += 1;
            continue;
        }
        let Some(token) = classify(&tokens[index]) else {
            index += 1;
            continue;
        };
        used[index] = true;

        match token {
            TokenKind::Digit(digit) => {
                found = true;
                if digit.scale > 1 {
                    total += scale_value(digit.whole, digit.fraction, digit.scale);
                    group = 0;
                    last_unit = 0;
                } else if let Some((fraction, length)) = digit.fraction {
                    pending_fraction = Some((digit.whole, fraction, length));
                } else {
                    group += digit.whole;
                    last_unit = digit.whole;
                }
            }
            TokenKind::Role(role) => match role {
                Role::Unit(value) => {
                    found = true;
                    group += value;
                    last_unit = value;
                }
                Role::Whole(value) => {
                    found = true;
                    group += value;
                    last_unit = value;
                }
                Role::Teen => {
                    found = true;
                    group += 10;
                    last_unit = 0;
                }
                Role::Puluh => {
                    found = true;
                    group = group - last_unit + last_unit * 10;
                    last_unit = 0;
                }
                Role::Ratus => {
                    found = true;
                    group = group - last_unit + last_unit * 100;
                    last_unit = 0;
                }
                Role::Ribu => {
                    found = true;
                    total += apply_scale(group, pending_fraction.take(), half, 1_000);
                    group = 0;
                    last_unit = 0;
                    half = false;
                }
                Role::Juta => {
                    found = true;
                    total += apply_scale(group, pending_fraction.take(), half, 1_000_000);
                    group = 0;
                    last_unit = 0;
                    half = false;
                }
                Role::Miliar => {
                    found = true;
                    total += apply_scale(group, pending_fraction.take(), half, 1_000_000_000);
                    group = 0;
                    last_unit = 0;
                    half = false;
                }
                Role::Half => {
                    if !tokens[index + 1..].iter().any(|next| {
                        matches!(
                            classify(next),
                            Some(TokenKind::Role(Role::Ribu | Role::Juta | Role::Miliar))
                        )
                    }) {
                        used[index] = false;
                    } else {
                        found = true;
                        half = true;
                    }
                }
            },
        }
        index += 1;
    }

    if let Some((whole, fraction, length)) = pending_fraction {
        total += whole + fraction / 10_i64.pow(length);
    }
    total += group;

    AmountParse {
        value: found.then_some(total),
        used,
    }
}

fn apply_scale(group: i64, fraction: Option<(i64, i64, u32)>, half: bool, scale: i64) -> i64 {
    if let Some((whole, fraction, length)) = fraction {
        scale_value(whole, Some((fraction, length)), scale)
    } else if half {
        scale / 2
    } else if group == 0 {
        scale
    } else {
        group * scale
    }
}

fn scale_value(whole: i64, fraction: Option<(i64, u32)>, scale: i64) -> i64 {
    match fraction {
        Some((fraction, length)) => whole * scale + fraction * scale / 10_i64.pow(length),
        None => whole * scale,
    }
}

fn classify(token: &str) -> Option<TokenKind> {
    if let Some(digit) = parse_digit(token) {
        return Some(TokenKind::Digit(digit));
    }
    let role = match token {
        "nol" | "kosong" => Role::Unit(0),
        "satu" => Role::Unit(1),
        "dua" => Role::Unit(2),
        "tiga" => Role::Unit(3),
        "empat" => Role::Unit(4),
        "lima" => Role::Unit(5),
        "enam" => Role::Unit(6),
        "tujuh" => Role::Unit(7),
        "delapan" => Role::Unit(8),
        "sembilan" => Role::Unit(9),
        "sepuluh" => Role::Whole(10),
        "sebelas" => Role::Whole(11),
        "seratus" => Role::Whole(100),
        "seribu" => Role::Whole(1_000),
        "sejuta" => Role::Whole(1_000_000),
        "belas" => Role::Teen,
        "puluh" => Role::Puluh,
        "ratus" => Role::Ratus,
        "ribu" => Role::Ribu,
        "juta" => Role::Juta,
        "miliar" => Role::Miliar,
        "setengah" => Role::Half,
        _ => return None,
    };
    Some(TokenKind::Role(role))
}

fn parse_digit(token: &str) -> Option<DigitValue> {
    let position = token.find(|ch: char| ch.is_ascii_digit())?;
    let mut rest = &token[position..];
    let mut scale = 1_i64;
    for (suffix, value) in [
        ("miliar", 1_000_000_000_i64),
        ("juta", 1_000_000),
        ("jt", 1_000_000),
        ("ribu", 1_000),
        ("rb", 1_000),
    ] {
        if let Some(stripped) = rest.strip_suffix(suffix)
            && stripped.chars().any(|ch| ch.is_ascii_digit())
        {
            rest = stripped;
            scale = value;
            break;
        }
    }
    let raw: String = rest.chars().filter(|ch| *ch != '.').collect();
    let (whole, fraction) = match raw.split_once(',') {
        Some((whole, fraction)) => {
            if fraction.is_empty() || !fraction.chars().all(|ch| ch.is_ascii_digit()) {
                return None;
            }
            let length = fraction.len() as u32;
            let whole = whole.parse::<i64>().ok()?;
            let fraction = fraction.parse::<i64>().ok()?;
            (whole, Some((fraction, length)))
        }
        None => (raw.parse::<i64>().ok()?, None),
    };
    Some(DigitValue {
        whole,
        fraction,
        scale,
    })
}

fn build_note(tokens: &[String], used: impl Iterator<Item = bool>) -> String {
    let words: Vec<&str> = tokens
        .iter()
        .zip(used)
        .filter_map(|(token, used)| (!used).then_some(token.as_str()))
        .collect();
    let note = words.join(" ");
    let mut characters = note.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

fn detect_kind(text: &str) -> Kind {
    let expense = contains(
        text,
        &[
            "beli",
            "bayar",
            "kulakan",
            "belanja",
            "token",
            "top up",
            "sedekah",
            "donasi",
            "zakat",
            "biaya",
            "pengeluaran",
            "transfer",
        ],
    );
    let salary_paid = contains(text, &["gaji", "upah", "honor"])
        && contains(text, &["karyawan", "pegawai", "staff"]);
    let income = contains(
        text,
        &[
            "jual",
            "penjualan",
            "omzet",
            "gaji",
            "upah",
            "honor",
            "bonus",
            "hadiah",
            "investasi",
            "dividen",
            "pemasukan",
            "terima",
        ],
    );
    if expense || salary_paid {
        Kind::Expense
    } else if income {
        Kind::Income
    } else {
        Kind::Expense
    }
}

fn detect_category(text: &str, kind: Kind) -> String {
    if kind == Kind::Income {
        for (keywords, category) in [
            (&["jual", "penjualan", "omzet"][..], "Penjualan"),
            (&["gaji", "upah", "honor"][..], "Gaji"),
            (&["bonus", "hadiah", "tip"][..], "Bonus"),
            (&["investasi", "dividen", "saham"][..], "Investasi"),
        ] {
            if contains(text, keywords) {
                return category.to_string();
            }
        }
        return "Lain-lain".to_string();
    }

    for (keywords, category) in [
        (
            &[
                "bensin",
                "pertamax",
                "solar",
                "ojek",
                "gojek",
                "grab",
                "taksi",
                "bus",
                "kereta",
                "tiket",
                "transportasi",
                "parkir",
                "tol",
            ][..],
            "Transportasi",
        ),
        (
            &[
                "token", "listrik", "air", "internet", "pulsa", "tagihan", "cicilan", "sewa",
                "bpjs", "asuransi",
            ][..],
            "Tagihan & Cicilan",
        ),
        (
            &["sedekah", "zakat", "donasi", "amal", "derma"][..],
            "Sosial & Amal",
        ),
        (
            &["kulakan", "bahan", "belanja", "pakaian", "elektronik"][..],
            "Belanja & Hiburan",
        ),
        (
            &[
                "makan", "minum", "kopi", "nasi", "lauk", "restoran", "warung", "camilan", "jajan",
                "sayur", "daging",
            ][..],
            "Makan & Minum",
        ),
    ] {
        if contains(text, keywords) {
            return category.to_string();
        }
    }
    "Lain-lain".to_string()
}

fn contains(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skill_examples_are_parsed_deterministically() {
        let cases = [
            (
                "jual nasi bungkus lima belas ribu",
                15_000,
                Kind::Income,
                "Penjualan",
                "Jual nasi bungkus",
            ),
            (
                "kulakan bahan setengah juta",
                500_000,
                Kind::Expense,
                "Belanja & Hiburan",
                "Kulakan bahan",
            ),
            (
                "token listrik lima puluh ribu",
                50_000,
                Kind::Expense,
                "Tagihan & Cicilan",
                "Token listrik",
            ),
            (
                "gaji karyawan sejuta",
                1_000_000,
                Kind::Expense,
                "Lain-lain",
                "Gaji karyawan",
            ),
            (
                "beli bensin dua puluh lima ribu",
                25_000,
                Kind::Expense,
                "Transportasi",
                "Beli bensin",
            ),
        ];
        for (text, amount, kind, category, note) in cases {
            let parsed = parse_utterance(text);
            assert_eq!(parsed.amount, Some(amount), "{text}");
            assert_eq!(parsed.kind, kind, "{text}");
            assert_eq!(parsed.category, category, "{text}");
            assert_eq!(parsed.note, note, "{text}");
        }
    }

    #[test]
    fn combined_number_words() {
        let parsed = parse_utterance("satu juta dua ratus ribu");
        assert_eq!(parsed.amount, Some(1_200_000));
        assert_eq!(parsed.kind, Kind::Expense);
    }

    #[test]
    fn digits_and_decimal_scale() {
        assert_eq!(parse_utterance("15rb").amount, Some(15_000));
        assert_eq!(parse_utterance("1,5 juta").amount, Some(1_500_000));
        assert_eq!(parse_utterance("Rp15.000").amount, Some(15_000));
        assert_eq!(parse_utterance("15 ribu").amount, Some(15_000));
        assert_eq!(
            parse_utterance("dua ratus tiga puluh lima ribu").amount,
            Some(235_000)
        );
        assert_eq!(
            parse_utterance("seratus dua puluh ribu").amount,
            Some(120_000)
        );
    }

    #[test]
    fn missing_amount_is_not_guessed() {
        let parsed = parse_utterance("beli kopi");
        assert_eq!(parsed.amount, None);
        assert_eq!(parsed.kind, Kind::Expense);
        assert_eq!(parsed.note, "Beli kopi");
        let parsed = parse_utterance("jual nasi");
        assert_eq!(parsed.amount, None);
        assert_eq!(parsed.kind, Kind::Income);
        assert_eq!(parsed.category, "Penjualan");
    }

    #[test]
    fn result_is_only_a_draft_until_converted() {
        let parsed = parse_utterance("jual nasi bungkus lima belas ribu");
        let transaction = parsed
            .into_new_transaction(
                Some(1),
                Some(7),
                NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            )
            .unwrap();
        assert_eq!(transaction.amount, 15_000);
        assert_eq!(transaction.kind, Kind::Income);
        assert_eq!(transaction.source, Source::Voice);
        assert_eq!(transaction.note, "Jual nasi bungkus");

        let no_amount = parse_utterance("beli kopi");
        assert!(
            no_amount
                .into_new_transaction(None, None, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap())
                .is_none()
        );
    }

    #[test]
    fn gaji_context_controls_direction() {
        assert_eq!(parse_utterance("gaji karyawan sejuta").kind, Kind::Expense);
        assert_eq!(parse_utterance("gaji sejuta").kind, Kind::Income);
        assert_eq!(parse_utterance("gaji sejuta").category, "Gaji");
    }
}
