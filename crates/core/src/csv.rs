use chrono::NaiveDate;

use crate::error::{Error, Result};
use crate::models::{CategoryKind, Kind, NewTransaction, Source};
use crate::money::parse_amount;
use crate::repository::Repository;

pub const MAX_ROWS: usize = 5_000;

const HEADER: [&str; 5] = ["tanggal", "nominal", "jenis", "kategori", "catatan"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvProblem {
    pub line: usize,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvPreview {
    pub total_rows: usize,
    pub valid_rows: usize,
    pub problems: Vec<CsvProblem>,
    pub income: i64,
    pub expense: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedRow {
    occurred_on: NaiveDate,
    amount: i64,
    kind: Kind,
    category: String,
    note: String,
}

pub fn preview_csv(text: &str) -> Result<CsvPreview> {
    let (preview, _) = parse_csv(text)?;
    Ok(preview)
}

pub fn import_csv(repo: &Repository, text: &str) -> Result<CsvPreview> {
    let (preview, rows) = parse_csv(text)?;
    let tx = repo.connection().unchecked_transaction()?;
    for row in rows {
        let category_kind = match row.kind {
            Kind::Income => CategoryKind::Income,
            _ => CategoryKind::Expense,
        };
        let category_id = repo
            .find_category(&row.category, category_kind)?
            .or_else(|| {
                repo.find_category("Lain-lain", category_kind)
                    .ok()
                    .flatten()
            })
            .map(|category| category.id);
        repo.insert_transaction(&NewTransaction {
            wallet_id: None,
            category_id,
            kind: row.kind,
            amount: row.amount,
            to_wallet_id: None,
            note: row.note,
            occurred_on: row.occurred_on,
            source: Source::Csv,
            recurring_id: None,
        })?;
    }
    tx.commit()?;
    Ok(preview)
}

fn parse_csv(text: &str) -> Result<(CsvPreview, Vec<ParsedRow>)> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default();
    let header_fields = split_csv_line(header);
    if header_fields.len() != HEADER.len()
        || header_fields
            .iter()
            .zip(HEADER)
            .any(|(found, expected)| !found.trim().eq_ignore_ascii_case(expected))
    {
        return Err(Error::InvalidTransaction("csv header"));
    }

    let mut problems = Vec::new();
    let mut rows = Vec::new();
    let mut total_rows = 0;
    for (line_number, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        total_rows += 1;
        if total_rows > MAX_ROWS {
            return Err(Error::TooManyRows(total_rows));
        }
        match parse_row(line) {
            Ok(row) => rows.push(row),
            Err(reason) => problems.push(CsvProblem {
                line: line_number + 2,
                reason,
            }),
        }
    }

    let income = rows
        .iter()
        .filter(|row| row.kind == Kind::Income)
        .map(|row| row.amount)
        .sum();
    let expense = rows
        .iter()
        .filter(|row| row.kind == Kind::Expense)
        .map(|row| row.amount)
        .sum();
    let preview = CsvPreview {
        total_rows,
        valid_rows: rows.len(),
        problems,
        income,
        expense,
    };
    Ok((preview, rows))
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                current.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == ',' {
            fields.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    fields.push(current);
    fields
}

fn parse_row(line: &str) -> std::result::Result<ParsedRow, String> {
    let fields = split_csv_line(line);
    if fields.len() != HEADER.len() {
        return Err("jumlah kolom harus 5".to_string());
    }
    let values: Vec<&str> = fields.iter().map(|value| value.trim()).collect();
    let occurred_on = NaiveDate::parse_from_str(values[0], "%Y-%m-%d")
        .map_err(|_| "tanggal tidak valid".to_string())?;
    let amount = parse_amount(values[1]).ok_or_else(|| "nominal tidak valid".to_string())?;
    if amount <= 0 {
        return Err("nominal harus positif".to_string());
    }
    let kind = match values[2].to_lowercase().as_str() {
        "income" | "pemasukan" | "masuk" => Kind::Income,
        "expense" | "pengeluaran" | "keluar" => Kind::Expense,
        _ => return Err("jenis tidak valid".to_string()),
    };
    let category = if values[3].is_empty() {
        "Lain-lain".to_string()
    } else {
        values[3].to_string()
    };
    Ok(ParsedRow {
        occurred_on,
        amount,
        kind,
        category,
        note: values[4].to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER_LINE: &str = "tanggal,nominal,jenis,kategori,catatan";

    #[test]
    fn preview_summarizes_valid_rows() {
        let text = format!(
            "{HEADER_LINE}\n2026-01-01,15000,pengeluaran,Makan & Minum,kopi\n\
             2026-01-02,Rp 250.000,pemasukan,Penjualan,nasi\n"
        );
        let preview = preview_csv(&text).unwrap();
        assert_eq!(preview.total_rows, 2);
        assert_eq!(preview.valid_rows, 2);
        assert!(preview.problems.is_empty());
        assert_eq!(preview.expense, 15_000);
        assert_eq!(preview.income, 250_000);
    }

    #[test]
    fn problematic_rows_are_reported_with_line_numbers() {
        let text = format!(
            "{HEADER_LINE}\n2026-01-01,10000,expense,Transportasi,bensin\n\
             tidak-tanggal,10000,expense,Transportasi,salah\n\
             2026-01-03,abc,expense,Transportasi,salah\n\
             2026-01-04,10000,unknown,Transportasi,salah\n\
             2026-01-05,10000,expense\n"
        );
        let preview = preview_csv(&text).unwrap();
        assert_eq!(preview.total_rows, 5);
        assert_eq!(preview.valid_rows, 1);
        assert_eq!(
            preview
                .problems
                .iter()
                .map(|problem| problem.line)
                .collect::<Vec<_>>(),
            vec![3, 4, 5, 6]
        );
        assert_eq!(preview.expense, 10_000);
    }

    #[test]
    fn import_saves_only_valid_rows_with_csv_source() {
        let repo = Repository::in_memory().unwrap();
        let text = format!(
            "{HEADER_LINE}\n2026-01-01,15000,pengeluaran,Makan & Minum,kopi\n\
             bad-date,10000,expense,Transportasi,skip\n"
        );
        let preview = import_csv(&repo, &text).unwrap();
        assert_eq!(preview.valid_rows, 1);
        let transactions = repo.list_transactions().unwrap();
        assert_eq!(transactions.len(), 1);
        assert_eq!(transactions[0].source, Source::Csv);
        assert_eq!(transactions[0].amount, 15_000);
        assert_eq!(
            transactions[0].category_id,
            repo.find_category("Makan & Minum", CategoryKind::Expense)
                .unwrap()
                .map(|category| category.id)
        );
    }

    #[test]
    fn unknown_category_falls_back_to_lain_lain() {
        let repo = Repository::in_memory().unwrap();
        let text = format!("{HEADER_LINE}\n2026-01-01,15000,expense,Kategori Baru,catatan\n");
        import_csv(&repo, &text).unwrap();
        let transaction = repo.list_transactions().unwrap().remove(0);
        let category = repo
            .find_category("Lain-lain", CategoryKind::Expense)
            .unwrap()
            .unwrap();
        assert_eq!(transaction.category_id, Some(category.id));
    }

    #[test]
    fn more_than_5000_rows_is_rejected_without_changes() {
        let repo = Repository::in_memory().unwrap();
        let mut text = HEADER_LINE.to_string();
        for _ in 0..=MAX_ROWS {
            text.push_str("\n2026-01-01,1000,expense,Transportasi,bensin");
        }
        assert!(matches!(
            import_csv(&repo, &text),
            Err(Error::TooManyRows(5001))
        ));
        assert!(repo.list_transactions().unwrap().is_empty());
    }

    #[test]
    fn quoted_fields_keep_commas_and_escaped_quotes() {
        let text = format!(
            "{HEADER_LINE}\n2026-01-01,15000,expense,\"Makan, Minum\",\"Kopi \"\"hitam\"\"\"\n"
        );
        let repo = Repository::in_memory().unwrap();
        import_csv(&repo, &text).unwrap();
        let transaction = repo.list_transactions().unwrap().remove(0);
        assert_eq!(transaction.note, "Kopi \"hitam\"");
        assert_eq!(
            repo.list_categories(None)
                .unwrap()
                .into_iter()
                .find(|category| category.id == transaction.category_id.unwrap())
                .map(|category| category.name),
            Some("Lain-lain".to_string())
        );
    }

    #[test]
    fn bad_header_is_rejected() {
        assert!(matches!(
            preview_csv("tanggal,nominal\n2026-01-01,1000"),
            Err(Error::InvalidTransaction("csv header"))
        ));
    }
}
