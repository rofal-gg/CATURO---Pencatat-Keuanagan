use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use rusqlite::params;

use crate::{Kind, Period, Repository, Result};

const MONTHS: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

const WEEKDAYS: [&str; 7] = [
    "Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu",
];
const SHORT_WEEKDAYS: [&str; 7] = ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportFilter {
    pub period: Period,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub wallet_id: Option<i64>,
    pub income_category_id: Option<i64>,
    pub expense_category_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryTotal {
    pub name: String,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowPoint {
    pub label: String,
    pub income: i64,
    pub expense: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub income: i64,
    pub expense: i64,
    pub net: i64,
    pub count: usize,
    pub categories: Vec<CategoryTotal>,
    pub income_categories: Vec<CategoryTotal>,
    pub flow: Vec<FlowPoint>,
}

pub fn period_range(
    period: Period,
    anchor: NaiveDate,
    custom_from: NaiveDate,
    custom_to: NaiveDate,
) -> (NaiveDate, NaiveDate) {
    match period {
        Period::Daily => (anchor, anchor),
        Period::Weekly => (anchor - Duration::days(6), anchor),
        Period::Monthly => {
            let first = NaiveDate::from_ymd_opt(anchor.year(), anchor.month(), 1).unwrap_or(anchor);
            let (next_year, next_month) = if anchor.month() == 12 {
                (anchor.year() + 1, 1)
            } else {
                (anchor.year(), anchor.month() + 1)
            };
            let last = NaiveDate::from_ymd_opt(next_year, next_month, 1)
                .and_then(|date| date.pred_opt())
                .unwrap_or(anchor);
            (first, last)
        }
        Period::Custom => {
            if custom_from <= custom_to {
                (custom_from, custom_to)
            } else {
                (custom_to, custom_from)
            }
        }
    }
}

pub fn shifted_anchor(period: Period, anchor: NaiveDate, delta: i32) -> NaiveDate {
    match period {
        Period::Daily => anchor + Duration::days(delta as i64),
        Period::Weekly => anchor + Duration::days(7 * delta as i64),
        Period::Monthly => {
            let total = anchor.year() * 12 + (anchor.month() - 1) as i32 + delta;
            let year = total.div_euclid(12);
            let month = total.rem_euclid(12) as u32 + 1;
            period_range(
                Period::Monthly,
                NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(anchor),
                anchor,
                anchor,
            )
            .1
        }
        Period::Custom => anchor + Duration::days(delta as i64),
    }
}

pub fn period_label(period: Period, from: NaiveDate, to: NaiveDate) -> String {
    match period {
        Period::Daily => long_date(from),
        Period::Weekly if from.month() == to.month() && from.year() == to.year() => {
            format!(
                "{}–{} {} {}",
                from.day(),
                to.day(),
                MONTHS[(to.month() - 1) as usize],
                to.year()
            )
        }
        Period::Monthly => format!("{} {}", MONTHS[(to.month() - 1) as usize], to.year()),
        _ if from == to => long_date(from),
        _ => format!("{} — {}", short_date(from), short_date(to)),
    }
}

pub fn long_date(date: NaiveDate) -> String {
    format!(
        "{}, {} {} {}",
        WEEKDAYS[date.weekday().num_days_from_sunday() as usize],
        date.day(),
        MONTHS[(date.month() - 1) as usize],
        date.year()
    )
}

fn short_date(date: NaiveDate) -> String {
    format!(
        "{} {} {}",
        date.day(),
        MONTHS[(date.month() - 1) as usize]
            .chars()
            .take(3)
            .collect::<String>(),
        date.year()
    )
}

#[derive(Clone)]
struct RawRow {
    kind: Kind,
    amount: i64,
    occurred_on: NaiveDate,
    category: String,
}

fn filtered_rows(repo: &Repository, filter: &ReportFilter) -> Result<Vec<RawRow>> {
    let from = filter.from.format("%Y-%m-%d").to_string();
    let to = filter.to.format("%Y-%m-%d").to_string();
    let mut stmt = repo.connection().prepare(
        "SELECT t.kind, t.amount, t.occurred_on, COALESCE(c.name, 'Lain-lain')
         FROM transactions t LEFT JOIN categories c ON c.id = t.category_id
         WHERE t.occurred_on >= ?1 AND t.occurred_on <= ?2
           AND t.kind IN ('income', 'expense')
            AND (?3 IS NULL OR t.wallet_id = ?3)
            AND (?4 IS NULL OR t.kind != 'income' OR t.category_id = ?4)
            AND (?5 IS NULL OR t.kind != 'expense' OR t.category_id = ?5)
          ORDER BY t.occurred_on, t.id",
    )?;
    let rows = stmt.query_map(
        params![
            from,
            to,
            filter.wallet_id,
            filter.income_category_id,
            filter.expense_category_id
        ],
        |row| {
            let kind = Kind::parse(&row.get::<_, String>(0)?)
                .ok_or_else(|| rusqlite::Error::InvalidQuery)?;
            let date = NaiveDate::parse_from_str(&row.get::<_, String>(2)?, "%Y-%m-%d")
                .map_err(|_| rusqlite::Error::InvalidQuery)?;
            Ok(RawRow {
                kind,
                amount: row.get(1)?,
                occurred_on: date,
                category: row.get(3)?,
            })
        },
    )?;
    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

fn sorted_totals(totals: HashMap<String, i64>) -> Vec<CategoryTotal> {
    let mut result: Vec<CategoryTotal> = totals
        .into_iter()
        .map(|(name, amount)| CategoryTotal { name, amount })
        .collect();
    result.sort_by(|a, b| b.amount.cmp(&a.amount).then_with(|| a.name.cmp(&b.name)));
    result
}

pub fn build_report(repo: &Repository, filter: &ReportFilter) -> Result<Report> {
    let rows = filtered_rows(repo, filter)?;
    let mut income = 0_i64;
    let mut expense = 0_i64;
    let mut by_category: HashMap<String, i64> = HashMap::new();
    let mut by_income_category: HashMap<String, i64> = HashMap::new();
    let mut by_day: HashMap<NaiveDate, (i64, i64)> = HashMap::new();
    for row in &rows {
        let entry = by_day.entry(row.occurred_on).or_insert((0, 0));
        if row.kind == Kind::Income {
            income += row.amount;
            entry.0 += row.amount;
            *by_income_category.entry(row.category.clone()).or_insert(0) += row.amount;
        } else {
            expense += row.amount;
            entry.1 += row.amount;
            *by_category.entry(row.category.clone()).or_insert(0) += row.amount;
        }
    }
    let categories = sorted_totals(by_category);
    let income_categories = sorted_totals(by_income_category);
    Ok(Report {
        income,
        expense,
        net: income - expense,
        count: rows.len(),
        categories,
        income_categories,
        flow: flow_points(filter, &by_day),
    })
}

fn flow_points(filter: &ReportFilter, by_day: &HashMap<NaiveDate, (i64, i64)>) -> Vec<FlowPoint> {
    let days = (filter.to - filter.from).num_days().max(0) as u64 + 1;
    let buckets = days.clamp(1, 7);
    (0..buckets)
        .map(|bucket| {
            let start = bucket * days / buckets;
            let end = ((bucket + 1) * days / buckets).max(start + 1);
            let mut point = FlowPoint {
                label: flow_label(filter.period, filter.from + Duration::days(start as i64)),
                income: 0,
                expense: 0,
            };
            for offset in start..end {
                if let Some((day_income, day_expense)) =
                    by_day.get(&(filter.from + Duration::days(offset as i64)))
                {
                    point.income += day_income;
                    point.expense += day_expense;
                }
            }
            point
        })
        .collect()
}

fn flow_label(period: Period, date: NaiveDate) -> String {
    match period {
        Period::Daily => "Hari ini".to_string(),
        Period::Weekly => {
            SHORT_WEEKDAYS[date.weekday().num_days_from_sunday() as usize].to_string()
        }
        _ => format!("{}/{}", date.day(), date.month()),
    }
}

fn csv_field(value: &str) -> String {
    if value
        .chars()
        .any(|ch| matches!(ch, ',' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

pub fn export_csv(repo: &Repository, filter: &ReportFilter) -> Result<String> {
    let mut text = String::from("tanggal,nominal,jenis,kategori,catatan\n");
    let mut stmt = repo.connection().prepare(
        "SELECT t.occurred_on, t.amount, t.kind, COALESCE(c.name, 'Lain-lain'), t.note
         FROM transactions t LEFT JOIN categories c ON c.id = t.category_id
         WHERE t.occurred_on >= ?1 AND t.occurred_on <= ?2
           AND t.kind IN ('income', 'expense')
            AND (?3 IS NULL OR t.wallet_id = ?3)
            AND (?4 IS NULL OR t.kind != 'income' OR t.category_id = ?4)
            AND (?5 IS NULL OR t.kind != 'expense' OR t.category_id = ?5)
          ORDER BY t.occurred_on, t.id",
    )?;
    let from = filter.from.format("%Y-%m-%d").to_string();
    let to = filter.to.format("%Y-%m-%d").to_string();
    let rows = stmt.query_map(
        params![
            from,
            to,
            filter.wallet_id,
            filter.income_category_id,
            filter.expense_category_id
        ],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        },
    )?;
    for row in rows {
        let (date, amount, kind, category, note) = row?;
        let jenis = if Kind::parse(&kind) == Some(Kind::Income) {
            "pemasukan"
        } else {
            "pengeluaran"
        };
        text.push_str(&format!(
            "{},{},{},{},{}\n",
            date,
            amount,
            jenis,
            csv_field(&category),
            csv_field(&note)
        ));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CategoryKind, NewTransaction, Source};

    const DAY: NaiveDate = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();

    fn fixture() -> Repository {
        let repo = Repository::in_memory().unwrap();
        let category = |name: &str, kind: CategoryKind| {
            repo.insert_category(&crate::NewCategory {
                name: name.to_string(),
                kind,
                icon: String::new(),
                color: String::new(),
                sort_order: 0,
            })
            .unwrap()
        };
        let food = category("Makan & Minum", CategoryKind::Expense);
        let transport = category("Transportasi", CategoryKind::Expense);
        let sales = category("Penjualan", CategoryKind::Income);
        let add = |kind, amount, category_id: Option<i64>, day: NaiveDate, note: &str| {
            repo.insert_transaction(&NewTransaction {
                wallet_id: Some(1),
                category_id,
                kind,
                amount,
                to_wallet_id: None,
                note: note.to_string(),
                occurred_on: day,
                source: Source::Manual,
                recurring_id: None,
            })
            .unwrap();
        };
        add(Kind::Income, 500_000, Some(sales), DAY, "Penjualan nasi");
        add(Kind::Expense, 25_000, Some(food), DAY, "Kopi, pagi");
        add(Kind::Expense, 20_000, Some(transport), DAY, "Bensin");
        add(Kind::Expense, 15_000, None, DAY, "");
        add(
            Kind::Expense,
            30_000,
            Some(food),
            DAY - Duration::days(5),
            "Akhir pekan",
        );
        repo
    }

    fn filter(period: Period) -> ReportFilter {
        ReportFilter {
            period,
            from: DAY,
            to: DAY,
            wallet_id: None,
            income_category_id: None,
            expense_category_id: None,
        }
    }

    #[test]
    fn period_ranges_are_inclusive_and_custom_is_ordered() {
        assert_eq!(period_range(Period::Daily, DAY, DAY, DAY), (DAY, DAY));
        assert_eq!(
            period_range(Period::Weekly, DAY, DAY, DAY),
            (DAY - Duration::days(6), DAY)
        );
        assert_eq!(
            period_range(Period::Monthly, DAY, DAY, DAY),
            (
                NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()
            )
        );
        assert_eq!(
            period_range(
                Period::Custom,
                DAY,
                NaiveDate::from_ymd_opt(2026, 12, 25).unwrap(),
                DAY
            ),
            (DAY, NaiveDate::from_ymd_opt(2026, 12, 25).unwrap())
        );
    }

    #[test]
    fn daily_label_shows_the_actual_date() {
        let label = period_label(Period::Daily, DAY, DAY);
        assert_eq!(label, "Minggu, 20 Desember 2026");
        assert!(!label.contains("Hari ini"));
    }

    #[test]
    fn shifting_anchor_keeps_period_boundaries() {
        assert_eq!(
            shifted_anchor(Period::Daily, DAY, 1),
            DAY + Duration::days(1)
        );
        assert_eq!(
            shifted_anchor(Period::Weekly, DAY, -1),
            DAY - Duration::days(7)
        );
        assert_eq!(
            shifted_anchor(Period::Monthly, DAY, 1),
            NaiveDate::from_ymd_opt(2027, 1, 31).unwrap()
        );
        assert_eq!(
            shifted_anchor(Period::Monthly, DAY, -1),
            NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()
        );
    }

    #[test]
    fn report_numbers_match_test_transactions() {
        let repo = fixture();
        let report = build_report(&repo, &filter(Period::Daily)).unwrap();
        assert_eq!(report.income, 500_000);
        assert_eq!(report.expense, 60_000);
        assert_eq!(report.net, 440_000);
        assert_eq!(report.count, 4);
        assert_eq!(
            report.categories,
            vec![
                CategoryTotal {
                    name: "Makan & Minum".to_string(),
                    amount: 25_000
                },
                CategoryTotal {
                    name: "Transportasi".to_string(),
                    amount: 20_000
                },
                CategoryTotal {
                    name: "Lain-lain".to_string(),
                    amount: 15_000
                },
            ]
        );
        assert_eq!(
            report.income_categories,
            vec![CategoryTotal {
                name: "Penjualan".to_string(),
                amount: 500_000
            }]
        );
        assert_eq!(report.flow.len(), 1);
        assert_eq!(report.flow[0].income, 500_000);
        assert_eq!(report.flow[0].expense, 60_000);

        let monthly = build_report(
            &repo,
            &ReportFilter {
                from: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                to: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
                ..filter(Period::Monthly)
            },
        )
        .unwrap();
        assert_eq!(monthly.expense, 90_000);
        assert_eq!(monthly.count, 5);
        assert_eq!(
            monthly.flow.iter().map(|point| point.expense).sum::<i64>(),
            monthly.expense
        );
    }

    #[test]
    fn wallet_and_category_filters_are_applied() {
        let repo = fixture();
        let mut filtered = filter(Period::Daily);
        filtered.expense_category_id = Some(
            repo.find_category("Makan & Minum", CategoryKind::Expense)
                .unwrap()
                .unwrap()
                .id,
        );
        let report = build_report(&repo, &filtered).unwrap();
        assert_eq!(report.income, 500_000);
        assert_eq!(report.expense, 25_000);
        assert_eq!(report.count, 2);

        let mut filtered = filter(Period::Daily);
        filtered.wallet_id = Some(999);
        assert_eq!(build_report(&repo, &filtered).unwrap().count, 0);
    }

    #[test]
    fn income_and_expense_category_filters_are_independent() {
        let repo = fixture();
        let sales: i64 = repo
            .connection()
            .query_row(
                "SELECT category_id FROM transactions WHERE kind = 'income' LIMIT 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let food: i64 = repo
            .connection()
            .query_row(
                "SELECT category_id FROM transactions WHERE kind = 'expense' AND amount = 25000 LIMIT 1",
                [],
                |row| row.get(0),
            )
            .unwrap();

        let mut income_only = filter(Period::Daily);
        income_only.income_category_id = Some(sales);
        let report = build_report(&repo, &income_only).unwrap();
        assert_eq!(report.income, 500_000);
        assert_eq!(report.expense, 60_000);
        assert_eq!(report.count, 4);

        let mut expense_only = filter(Period::Daily);
        expense_only.expense_category_id = Some(food);
        let report = build_report(&repo, &expense_only).unwrap();
        assert_eq!(report.income, 500_000);
        assert_eq!(report.expense, 25_000);
        assert_eq!(report.count, 2);

        let mut both = filter(Period::Daily);
        both.income_category_id = Some(sales);
        both.expense_category_id = Some(food);
        let report = build_report(&repo, &both).unwrap();
        assert_eq!(report.income, 500_000);
        assert_eq!(report.expense, 25_000);
        assert_eq!(report.count, 2);
        let csv = export_csv(&repo, &both).unwrap();
        assert!(csv.contains("2026-12-20,25000,pengeluaran,Makan & Minum,\"Kopi, pagi\"\n"));
        assert!(!csv.contains("Transportasi"));
    }

    #[test]
    fn exported_csv_round_trips_to_the_import_format() {
        let repo = fixture();
        let csv = export_csv(&repo, &filter(Period::Daily)).unwrap();
        assert!(csv.starts_with("tanggal,nominal,jenis,kategori,catatan\n"));
        assert!(csv.contains("2026-12-20,500000,pemasukan,Penjualan,Penjualan nasi\n"));
        assert!(csv.contains("\"Kopi, pagi\""));
        let preview = crate::csv::preview_csv(&csv).unwrap();
        assert_eq!(preview.valid_rows, 4);
        assert_eq!(preview.income, 500_000);
        assert_eq!(preview.expense, 60_000);
    }

    #[test]
    fn empty_report_has_zero_totals_and_no_bars() {
        let repo = Repository::in_memory().unwrap();
        let report = build_report(&repo, &filter(Period::Daily)).unwrap();
        assert_eq!(report.income, 0);
        assert_eq!(report.expense, 0);
        assert_eq!(report.net, 0);
        assert!(report.categories.is_empty());
        assert!(report.income_categories.is_empty());
        assert!(
            report
                .flow
                .iter()
                .all(|point| point.income == 0 && point.expense == 0)
        );
    }
}
