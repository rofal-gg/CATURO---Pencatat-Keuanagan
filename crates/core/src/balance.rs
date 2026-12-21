use chrono::NaiveDate;
use rusqlite::params;

use crate::{Error, Repository, Result};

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
    let delta: i64 = conn.query_row(
        "SELECT COALESCE(SUM(CASE
             WHEN kind = 'income' THEN amount
             WHEN kind = 'expense' THEN -amount
             WHEN kind = 'adjustment' THEN amount
             WHEN kind = 'transfer' AND wallet_id = ?1 THEN -amount
             WHEN kind = 'transfer' AND to_wallet_id = ?1 THEN amount
             ELSE 0 END), 0)
         FROM transactions WHERE wallet_id = ?1 OR to_wallet_id = ?1",
        params![wallet_id],
        |row| row.get(0),
    )?;
    opening.checked_add(delta).ok_or(Error::InvalidAmount)
}

pub fn total_balance(repo: &Repository) -> Result<i64> {
    let conn = repo.connection();
    let openings: i64 = conn.query_row(
        "SELECT COALESCE(SUM(opening_balance), 0) FROM wallets",
        [],
        |row| row.get(0),
    )?;
    let deltas: i64 = conn.query_row(
        "SELECT COALESCE(SUM(CASE
             WHEN kind = 'income' THEN amount
             WHEN kind = 'expense' THEN -amount
             WHEN kind = 'adjustment' THEN amount
             ELSE 0 END), 0)
         FROM transactions",
        [],
        |row| row.get(0),
    )?;
    openings.checked_add(deltas).ok_or(Error::InvalidAmount)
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
    let (income, expense): (i64, i64) = repo.connection().query_row(
        "SELECT
             COALESCE(SUM(CASE WHEN kind = 'income' THEN amount ELSE 0 END), 0),
             COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount ELSE 0 END), 0)
         FROM transactions
         WHERE kind IN ('income', 'expense') AND occurred_on >= ?1 AND occurred_on <= ?2",
        params![from, to],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(Cashflow {
        income,
        expense,
        net: income.checked_sub(expense).ok_or(Error::InvalidAmount)?,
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
