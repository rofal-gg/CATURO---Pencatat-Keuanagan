use chrono::NaiveDate;

use crate::balance::wallet_balance;
use crate::error::{Error, Result};
use crate::models::{Kind, NewTransaction, Source};
use crate::repository::Repository;

pub fn adjust_wallet_balance(
    repo: &Repository,
    wallet_id: i64,
    target: i64,
    note: &str,
    on: NaiveDate,
) -> Result<i64> {
    let current = wallet_balance(repo, wallet_id)?;
    let delta = target.checked_sub(current).ok_or(Error::InvalidAmount)?;
    if delta == 0 {
        return Ok(0);
    }
    repo.insert_transaction(&NewTransaction {
        wallet_id: Some(wallet_id),
        category_id: None,
        kind: Kind::Adjustment,
        amount: delta,
        to_wallet_id: None,
        note: note.to_string(),
        occurred_on: on,
        source: Source::Manual,
        recurring_id: None,
    })?;
    Ok(delta)
}

pub fn transfer_between_wallets(
    repo: &Repository,
    from: i64,
    to: i64,
    amount: i64,
    note: &str,
    on: NaiveDate,
) -> Result<()> {
    if from == to {
        return Err(Error::InvalidTransaction("to_wallet_id"));
    }
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    repo.insert_transaction(&NewTransaction {
        wallet_id: Some(from),
        category_id: None,
        kind: Kind::Transfer,
        amount,
        to_wallet_id: Some(to),
        note: note.to_string(),
        occurred_on: on,
        source: Source::Manual,
        recurring_id: None,
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balance::cashflow;
    use crate::models::NewWallet;
    use chrono::NaiveDate;

    fn setup() -> (Repository, i64, i64) {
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

    #[test]
    fn adjustment_sets_exact_balance_without_touching_cashflow() {
        let (repo, main, _) = setup();
        let day = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        assert_eq!(
            adjust_wallet_balance(&repo, main, 175_000, "Sesuai kas", day).unwrap(),
            75_000
        );
        assert_eq!(wallet_balance(&repo, main).unwrap(), 175_000);
        assert_eq!(cashflow(&repo, None, None).unwrap().net, 0);
        assert_eq!(
            adjust_wallet_balance(&repo, main, 175_000, "", day).unwrap(),
            0
        );
        assert_eq!(repo.list_transactions().unwrap().len(), 1);
    }

    #[test]
    fn adjustment_can_lower_balance() {
        let (repo, main, _) = setup();
        let day = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        assert_eq!(
            adjust_wallet_balance(&repo, main, 40_000, "Kurang", day).unwrap(),
            -60_000
        );
        assert_eq!(wallet_balance(&repo, main).unwrap(), 40_000);
    }

    #[test]
    fn adjustment_overflow_returns_error_without_panic() {
        let repo = Repository::in_memory().unwrap();
        let wallet = repo
            .insert_wallet(&NewWallet {
                name: "Batas".into(),
                icon: String::new(),
                color: String::new(),
                opening_balance: i64::MAX,
                sort_order: 0,
                is_default: true,
            })
            .unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let result = adjust_wallet_balance(&repo, wallet, -2, "", day);
        assert!(matches!(result, Err(Error::InvalidAmount)));
        assert!(repo.list_transactions().unwrap().is_empty());
    }

    #[test]
    fn transfer_moves_money_without_changing_total_or_cashflow() {
        let (repo, main, second) = setup();
        let day = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        transfer_between_wallets(&repo, main, second, 30_000, "Pindah", day).unwrap();
        assert_eq!(wallet_balance(&repo, main).unwrap(), 70_000);
        assert_eq!(wallet_balance(&repo, second).unwrap(), 30_000);
        assert_eq!(cashflow(&repo, None, None).unwrap().net, 0);
        assert!(matches!(
            transfer_between_wallets(&repo, main, main, 1_000, "", day),
            Err(Error::InvalidTransaction("to_wallet_id"))
        ));
        assert!(matches!(
            transfer_between_wallets(&repo, main, second, 0, "", day),
            Err(Error::InvalidAmount)
        ));
    }
}
