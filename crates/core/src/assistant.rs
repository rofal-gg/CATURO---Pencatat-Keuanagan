use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate};

use crate::Kind;
use crate::budget::budget_range;
use crate::error::Result;
use crate::money::format_rupiah;
use crate::repository::Repository;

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

const RULES: &str = "Aturan wajib: jawab singkat dalam bahasa Indonesia yang ramah, maksimal 3 kalimat. \
DILARANG menghitung, menjumlahkan, mengurangi, mengalikan, membagi, atau memperkirakan angka apa pun. \
Hanya gunakan angka yang tertulis persis di ringkasan ini. \
Bila angka yang ditanya tidak ada di ringkasan, katakan angka itu tidak tersedia di data Caturo. \
Jangan menyimpan, mengubah, atau menghapus data.";

pub fn finance_summary(repo: &Repository, today: NaiveDate) -> Result<String> {
    let mut lines = Vec::new();
    lines.push(format!(
        "Ringkasan keuangan Caturo per {} (semua angka Rupiah, dihitung oleh aplikasi):",
        format_date(today)
    ));

    let wallets = repo.list_wallets()?;
    let categories = repo.list_categories(None)?;
    let mut category_names = BTreeMap::new();
    for category in &categories {
        category_names.insert(category.id, category.name.clone());
    }

    let mut total = 0_i64;
    let mut wallet_lines = Vec::new();
    for wallet in wallets.iter().filter(|wallet| !wallet.archived) {
        let balance = crate::balance::wallet_balance(repo, wallet.id)?;
        total = total.saturating_add(balance);
        wallet_lines.push(format!("{}: {}", wallet.name, format_rupiah(balance)));
    }
    lines.push(format!("TOTAL SALDO: {}", format_rupiah(total)));
    if !wallet_lines.is_empty() {
        lines.push(format!("SALDO PER DOMPET: {}", wallet_lines.join("; ")));
    }

    let transactions = repo.list_transactions()?;
    let first_of_month = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
    let month_label = format!("{} {}", MONTHS[(today.month() - 1) as usize], today.year());

    let mut all_income = 0_i64;
    let mut all_expense = 0_i64;
    let mut month_income = 0_i64;
    let mut month_expense = 0_i64;
    let mut month_income_by_category: BTreeMap<String, i64> = BTreeMap::new();
    let mut month_expense_by_category: BTreeMap<String, i64> = BTreeMap::new();
    let mut month_count = 0_usize;

    for tx in &transactions {
        let amount = tx.amount.abs();
        let name = tx
            .category_id
            .and_then(|id| category_names.get(&id))
            .cloned()
            .unwrap_or_else(|| "Tanpa kategori".to_string());
        match tx.kind {
            Kind::Income => {
                all_income = all_income.saturating_add(amount);
                if tx.occurred_on >= first_of_month && tx.occurred_on <= today {
                    month_income = month_income.saturating_add(amount);
                    let entry = month_income_by_category.entry(name).or_insert(0);
                    *entry = entry.saturating_add(amount);
                    month_count += 1;
                }
            }
            Kind::Expense => {
                all_expense = all_expense.saturating_add(amount);
                if tx.occurred_on >= first_of_month && tx.occurred_on <= today {
                    month_expense = month_expense.saturating_add(amount);
                    let entry = month_expense_by_category.entry(name).or_insert(0);
                    *entry = entry.saturating_add(amount);
                    month_count += 1;
                }
            }
            Kind::Transfer | Kind::Adjustment => {}
        }
    }

    lines.push(format!(
        "ARUS KAS BULAN INI ({month_label}): Pemasukan {}; Pengeluaran {}; Laba Bersih {}",
        format_rupiah(month_income),
        format_rupiah(month_expense),
        format_rupiah(month_income.saturating_sub(month_expense))
    ));
    lines.push(format!(
        "ARUS KAS SELURUH WAKTU: Pemasukan {}; Pengeluaran {}; Laba Bersih {}",
        format_rupiah(all_income),
        format_rupiah(all_expense),
        format_rupiah(all_income.saturating_sub(all_expense))
    ));
    lines.push(format!(
        "JUMLAH TRANSAKSI: {month_count} pada bulan ini, {} seluruhnya",
        transactions.len()
    ));

    let sorted_expense = sorted_totals(&month_expense_by_category);
    if !sorted_expense.is_empty() {
        lines.push(format!(
            "PENGELUARAN PER KATEGORI BULAN INI (terbesar ke terkecil): {}",
            join_totals(&sorted_expense)
        ));
    }
    let sorted_income = sorted_totals(&month_income_by_category);
    if !sorted_income.is_empty() {
        lines.push(format!(
            "PEMASUKAN PER KATEGORI BULAN INI (terbesar ke terkecil): {}",
            join_totals(&sorted_income)
        ));
    }

    for budget in repo.list_budgets()? {
        let spent = crate::budget::budget_spent(repo, budget.id)?;
        let remaining = budget.amount.saturating_sub(spent);
        let (start, end) = budget_range(&budget);
        let status = if spent > budget.amount {
            "terlampaui"
        } else {
            "tersisa"
        };
        lines.push(format!(
            "ANGGARAN {} ({} s.d. {}): batas {}, terpakai {}, sisa {} ({status})",
            budget.name,
            format_date(start),
            format_date(end),
            format_rupiah(budget.amount),
            format_rupiah(spent),
            format_rupiah(remaining)
        ));
    }

    for goal in repo.list_savings_goals()? {
        let saved = repo
            .list_savings_entries(goal.id)?
            .iter()
            .fold(0_i64, |sum, entry| sum.saturating_add(entry.amount));
        lines.push(format!(
            "TARGET TABUNGAN {}: terkumpul {}, target {}, sisa {}",
            goal.name,
            format_rupiah(saved),
            format_rupiah(goal.target),
            format_rupiah(goal.target.saturating_sub(saved))
        ));
    }

    if transactions.is_empty() {
        lines.push("BELUM ADA TRANSAKSI YANG TERSIMPAN".to_string());
    } else {
        let mut recent: Vec<&crate::Transaction> = transactions.iter().collect();
        recent.sort_by(|a, b| {
            b.occurred_on
                .cmp(&a.occurred_on)
                .then_with(|| b.id.cmp(&a.id))
        });
        let items: Vec<String> = recent
            .into_iter()
            .take(5)
            .map(|tx| {
                let label = match tx.kind {
                    Kind::Income => "Pemasukan",
                    Kind::Expense => "Pengeluaran",
                    Kind::Transfer => "Transfer",
                    Kind::Adjustment => "Penyesuaian",
                };
                let category = tx
                    .category_id
                    .and_then(|id| category_names.get(&id))
                    .cloned()
                    .unwrap_or_default();
                let note = tx.note.trim();
                let detail = if !note.is_empty() {
                    note.to_string()
                } else {
                    category
                };
                format!(
                    "{} {label} {} ({})",
                    format_date(tx.occurred_on),
                    format_rupiah(tx.amount.abs()),
                    detail
                )
            })
            .collect();
        lines.push(format!("TRANSAKSI TERAKHIR: {}", items.join(" | ")));
    }

    Ok(lines.join("\n"))
}

pub fn build_system_prompt(repo: &Repository, today: NaiveDate) -> Result<String> {
    Ok(format!("{}\n\n{}", finance_summary(repo, today)?, RULES))
}

fn format_date(date: NaiveDate) -> String {
    format!(
        "{} {} {}",
        date.day(),
        MONTHS[(date.month() - 1) as usize],
        date.year()
    )
}

fn sorted_totals(map: &BTreeMap<String, i64>) -> Vec<(String, i64)> {
    let mut items: Vec<(String, i64)> = map
        .iter()
        .map(|(name, amount)| (name.clone(), *amount))
        .collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    items
}

fn join_totals(items: &[(String, i64)]) -> String {
    items
        .iter()
        .map(|(name, amount)| format!("{name} {}", format_rupiah(*amount)))
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CategoryKind, NewBudget, NewCategory, NewSavingsGoal, NewTransaction, Period, Source,
    };

    fn fixture() -> (Repository, i64, i64, NaiveDate) {
        let repo = Repository::in_memory().unwrap();
        let food = repo
            .insert_category(&NewCategory {
                name: "Makan & Minum".into(),
                kind: CategoryKind::Expense,
                icon: "card".into(),
                color: "#000000".into(),
                sort_order: 0,
            })
            .unwrap();
        let sales = repo
            .insert_category(&NewCategory {
                name: "Penjualan".into(),
                kind: CategoryKind::Income,
                icon: "chart".into(),
                color: "#000000".into(),
                sort_order: 0,
            })
            .unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let wallet_id = repo.list_wallets().unwrap()[0].id;
        for (kind, category_id, amount, note) in [
            (Kind::Income, Some(sales), 500_000_i64, "Jual nasi"),
            (Kind::Expense, Some(food), 25_000_i64, "Kopi"),
            (Kind::Expense, Some(food), 20_000_i64, "Makan siang"),
            (Kind::Expense, None, 15_000_i64, "Bensin"),
        ] {
            repo.insert_transaction(&NewTransaction {
                wallet_id: Some(wallet_id),
                category_id,
                kind,
                amount,
                to_wallet_id: None,
                note: note.into(),
                occurred_on: today,
                source: Source::Manual,
                recurring_id: None,
            })
            .unwrap();
        }
        let budget_id = repo
            .insert_budget(&NewBudget {
                name: "Operasional".into(),
                amount: 200_000,
                period: Period::Monthly,
                start_on: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                end_on: None,
            })
            .unwrap();
        let goal_id = repo
            .insert_savings_goal(&NewSavingsGoal {
                name: "Liburan".into(),
                target: 1_000_000,
                target_date: today,
                color: "#000000".into(),
                note: String::new(),
            })
            .unwrap();
        repo.insert_savings_entry(goal_id, 150_000, today).unwrap();
        (repo, food, budget_id, today)
    }

    #[test]
    fn summary_contains_rust_computed_numbers_and_no_arithmetic_instructions() {
        let (repo, _food, _budget_id, today) = fixture();
        let summary = finance_summary(&repo, today).unwrap();
        assert!(summary.contains("TOTAL SALDO: Rp 440.000"), "{summary}");
        assert!(
            summary.contains("Pemasukan Rp 500.000; Pengeluaran Rp 60.000; Laba Bersih Rp 440.000"),
            "{summary}"
        );
        assert!(summary.contains("Makan & Minum Rp 45.000"), "{summary}");
        assert!(
            summary.contains("batas Rp 200.000, terpakai Rp 60.000, sisa Rp 140.000"),
            "{summary}"
        );
        assert!(
            summary.contains("terkumpul Rp 150.000, target Rp 1.000.000, sisa Rp 850.000"),
            "{summary}"
        );
        assert!(
            summary.contains("4 pada bulan ini, 4 seluruhnya"),
            "{summary}"
        );
        let prompt = build_system_prompt(&repo, today).unwrap();
        assert!(prompt.contains("DILARANG menghitung"));
    }

    #[test]
    fn empty_database_reports_no_transactions() {
        let repo = Repository::in_memory().unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        let summary = finance_summary(&repo, today).unwrap();
        assert!(summary.contains("TOTAL SALDO: Rp 0"), "{summary}");
        assert!(summary.contains("BELUM ADA TRANSAKSI"), "{summary}");
    }
}
