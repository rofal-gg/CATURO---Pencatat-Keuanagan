use chrono::NaiveDate;
use rusqlite::params;

use crate::{Repository, Result};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cashflow {
    pub income: i64,
    pub expense: i64,
    pub net: i64,
}

pub fn wallet_balance(repo: &Repository, wallet_id: i64) -> Result<i64> {
    let conn = repo.connection();
    let opening: i64 = conn.query_row(
        "SELECT opening_balance FROM wallets WHERE id = ?1",
        params![wallet_id],
        |row| row.get(0),
    )?;
    let mut statement = conn.prepare(
        "SELECT kind, amount, wallet_id, to_wallet_id FROM transactions
         WHERE wallet_id = ?1 OR to_wallet_id = ?1",
    )?;
    let mut delta = 0i64;
    for row in statement.query_map(params![wallet_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, Option<i64>>(2)?,
            row.get::<_, Option<i64>>(3)?,
        ))
    })? {
        let (kind, amount, source, target) = row?;
        let contribution = match kind.as_str() {
            "income" | "adjustment" => amount,
            "expense" => amount.saturating_neg(),
            "transfer" if source == Some(wallet_id) => amount.saturating_neg(),
            "transfer" if target == Some(wallet_id) => amount,
            _ => 0,
        };
        delta = delta.saturating_add(contribution);
    }
    Ok(opening.saturating_add(delta))
}

pub fn total_balance(repo: &Repository) -> Result<i64> {
    let conn = repo.connection();
    let mut statement = conn.prepare("SELECT opening_balance FROM wallets")?;
    let mut total = 0i64;
    for value in statement.query_map([], |row| row.get::<_, i64>(0))? {
        total = total.saturating_add(value?);
    }
    let mut statement = conn.prepare("SELECT kind, amount FROM transactions")?;
    for row in statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })? {
        let (kind, amount) = row?;
        let contribution = match kind.as_str() {
            "income" | "adjustment" => amount,
            "expense" => amount.saturating_neg(),
            _ => 0,
        };
        total = total.saturating_add(contribution);
    }
    Ok(total)
}

pub fn cashflow(
    repo: &Repository,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
) -> Result<Cashflow> {
    let from = from
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let to = to
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "9999-12-31".to_string());
    let mut statement = repo.connection().prepare(
        "SELECT kind, amount FROM transactions
         WHERE kind IN ('income', 'expense') AND occurred_on >= ?1 AND occurred_on <= ?2",
    )?;
    let mut income = 0i64;
    let mut expense = 0i64;
    for row in statement.query_map(params![from, to], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })? {
        let (kind, amount) = row?;
        if kind == "income" {
            income = income.saturating_add(amount);
        } else {
            expense = expense.saturating_add(amount);
        }
    }
    Ok(Cashflow {
        income,
        expense,
        net: income.saturating_sub(expense),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;

    fn repo_with_wallets() -> (Repository, i64, i64) {
        let repo = Repository::in_memory().unwrap();
        let main = repo
            .insert_wallet(&NewWallet {
                name: "Utama".into(),
                icon: String::new(),
                color: String::new(),
                opening_balance: 100_000,
                sort_order: 0,
                is_default: true,
            })
            .unwrap();
        let second = repo
            .insert_wallet(&NewWallet {
                name: "Cadangan".into(),
                icon: String::new(),
                color: String::new(),
                opening_balance: 0,
                sort_order: 1,
                is_default: false,
            })
            .unwrap();
        (repo, main, second)
    }

    fn add(
        repo: &Repository,
        wallet_id: Option<i64>,
        to_wallet_id: Option<i64>,
        kind: Kind,
        amount: i64,
        date: NaiveDate,
    ) {
        repo.insert_transaction(&NewTransaction {
            wallet_id,
            category_id: None,
            kind,
            amount,
            to_wallet_id,
            note: String::new(),
            occurred_on: date,
            source: Source::Manual,
            recurring_id: None,
        })
        .unwrap();
    }

    #[test]
    fn balance_is_computed_from_transactions_not_stored() {
        let (repo, main, _) = repo_with_wallets();
        let date = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        assert_eq!(wallet_balance(&repo, main).unwrap(), 100_000);

        add(&repo, Some(main), None, Kind::Income, 50_000, date);
        assert_eq!(wallet_balance(&repo, main).unwrap(), 150_000);

        add(&repo, Some(main), None, Kind::Expense, 30_000, date);
        assert_eq!(wallet_balance(&repo, main).unwrap(), 120_000);

        let stored_balance_columns: i64 = repo
            .connection()
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('wallets')
                 WHERE name LIKE '%balance%' AND name <> 'opening_balance'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_balance_columns, 0);
    }

    #[test]
    fn overflow_saturates_instead_of_panicking() {
        let repo = Repository::in_memory().unwrap();
        for name in ["Batas Satu", "Batas Dua"] {
            repo.insert_wallet(&NewWallet {
                name: name.into(),
                icon: String::new(),
                color: String::new(),
                opening_balance: i64::MAX,
                sort_order: 0,
                is_default: false,
            })
            .unwrap();
        }
        assert_eq!(total_balance(&repo).unwrap(), i64::MAX);
    }

    #[test]
    fn transfer_is_not_income_or_expense() {
        let (repo, main, second) = repo_with_wallets();
        let date = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        add(&repo, Some(main), None, Kind::Income, 50_000, date);
        add(&repo, Some(main), None, Kind::Expense, 30_000, date);
        add(
            &repo,
            Some(main),
            Some(second),
            Kind::Transfer,
            20_000,
            date,
        );

        assert_eq!(wallet_balance(&repo, main).unwrap(), 100_000);
        assert_eq!(wallet_balance(&repo, second).unwrap(), 20_000);
        assert_eq!(total_balance(&repo).unwrap(), 120_000);

        let flow = cashflow(&repo, None, None).unwrap();
        assert_eq!(
            flow,
            Cashflow {
                income: 50_000,
                expense: 30_000,
                net: 20_000
            }
        );
    }

    #[test]
    fn adjustment_changes_balance_without_affecting_cashflow() {
        let (repo, main, _) = repo_with_wallets();
        let date = NaiveDate::from_ymd_opt(2026, 1, 3).unwrap();
        add(&repo, Some(main), None, Kind::Adjustment, -5_000, date);
        assert_eq!(wallet_balance(&repo, main).unwrap(), 95_000);
        assert_eq!(cashflow(&repo, None, None).unwrap().net, 0);
    }

    #[test]
    fn cashflow_respects_date_range() {
        let (repo, main, _) = repo_with_wallets();
        add(
            &repo,
            Some(main),
            None,
            Kind::Expense,
            10_000,
            NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(),
        );
        add(
            &repo,
            Some(main),
            None,
            Kind::Expense,
            7_000,
            NaiveDate::from_ymd_opt(2026, 2, 5).unwrap(),
        );
        let flow = cashflow(
            &repo,
            Some(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
            Some(NaiveDate::from_ymd_opt(2026, 1, 31).unwrap()),
        )
        .unwrap();
        assert_eq!(flow.expense, 10_000);
    }
}
