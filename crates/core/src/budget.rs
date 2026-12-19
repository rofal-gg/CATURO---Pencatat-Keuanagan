use chrono::{Datelike, Duration, Months, NaiveDate};
use rusqlite::{params_from_iter, types::Value};

use crate::error::{Error, Result};
use crate::models::{Budget, Period};
use crate::repository::Repository;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetStatus {
    pub spent: i64,
    pub remaining: i64,
    pub exceeded: bool,
}

pub fn budget_range(budget: &Budget) -> (NaiveDate, NaiveDate) {
    let end = budget.end_on.unwrap_or_else(|| match budget.period {
        Period::Daily => budget.start_on,
        Period::Weekly => budget.start_on + Duration::days(6),
        Period::Monthly => budget
            .start_on
            .with_day(1)
            .unwrap()
            .checked_add_months(Months::new(1))
            .unwrap()
            .pred_opt()
            .unwrap(),
        Period::Custom => NaiveDate::from_ymd_opt(9999, 12, 31).unwrap(),
    });
    (budget.start_on, end)
}

pub fn budget_spent(repo: &Repository, budget_id: i64) -> Result<i64> {
    let budget = repo
        .list_budgets()?
        .into_iter()
        .find(|budget| budget.id == budget_id)
        .ok_or(Error::InvalidTransaction("budget"))?;
    let categories = repo.list_budget_categories(budget_id)?;
    let (start, end) = budget_range(&budget);
    let start = start.format("%Y-%m-%d").to_string();
    let end = end.format("%Y-%m-%d").to_string();

    let mut values: Vec<Value> = vec![Value::Text(start), Value::Text(end)];
    let sql = if categories.is_empty() {
        "SELECT COALESCE(SUM(amount), 0) FROM transactions
         WHERE kind = 'expense' AND occurred_on >= ?1 AND occurred_on <= ?2"
            .to_string()
    } else {
        let placeholders = (3..=categories.len() + 2)
            .map(|index| format!("?{index}"))
            .collect::<Vec<_>>()
            .join(", ");
        values.extend(categories.into_iter().map(Value::Integer));
        format!(
            "SELECT COALESCE(SUM(amount), 0) FROM transactions
             WHERE kind = 'expense' AND occurred_on >= ?1 AND occurred_on <= ?2
             AND category_id IN ({placeholders})"
        )
    };
    repo.connection()
        .query_row(&sql, params_from_iter(values), |row| row.get(0))
        .map_err(Error::from)
}

pub fn budget_status(repo: &Repository, budget_id: i64) -> Result<BudgetStatus> {
    let budget = repo
        .list_budgets()?
        .into_iter()
        .find(|budget| budget.id == budget_id)
        .ok_or(Error::InvalidTransaction("budget"))?;
    let spent = budget_spent(repo, budget_id)?;
    Ok(BudgetStatus {
        spent,
        remaining: budget.amount - spent,
        exceeded: spent > budget.amount,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CategoryKind, Kind, NewBudget, NewTransaction, Source};
    use chrono::NaiveDate;

    fn setup() -> (Repository, i64, i64) {
        let repo = Repository::in_memory().unwrap();
        let categories = repo.list_categories(Some(CategoryKind::Expense)).unwrap();
        let food = categories
            .iter()
            .find(|category| category.name == "Makan & Minum")
            .unwrap()
            .id;
        let other = categories
            .iter()
            .find(|category| category.name == "Transportasi")
            .unwrap()
            .id;
        (repo, food, other)
    }

    fn spend(repo: &Repository, category_id: i64, amount: i64, day: NaiveDate) {
        repo.insert_transaction(&NewTransaction {
            wallet_id: None,
            category_id: Some(category_id),
            kind: Kind::Expense,
            amount,
            to_wallet_id: None,
            note: String::new(),
            occurred_on: day,
            source: Source::Manual,
            recurring_id: None,
        })
        .unwrap();
    }

    fn budget(repo: &Repository, period: Period, start: NaiveDate) -> i64 {
        repo.insert_budget(&NewBudget {
            name: "Uji".into(),
            amount: 1_000_000,
            period,
            start_on: start,
            end_on: None,
        })
        .unwrap()
    }

    #[test]
    fn monthly_range_ends_at_last_day() {
        let january = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let budget = Budget {
            id: 1,
            name: "Uji".into(),
            amount: 1_000_000,
            period: Period::Monthly,
            start_on: january,
            end_on: None,
        };
        assert_eq!(
            budget_range(&budget),
            (january, NaiveDate::from_ymd_opt(2026, 1, 31).unwrap())
        );
        let february = Budget {
            start_on: NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(),
            ..budget
        };
        assert_eq!(
            budget_range(&february).1,
            NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()
        );
    }

    #[test]
    fn other_period_ranges() {
        let start = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        let mut budget = Budget {
            id: 1,
            name: "Uji".into(),
            amount: 100_000,
            period: Period::Daily,
            start_on: start,
            end_on: None,
        };
        assert_eq!(budget_range(&budget), (start, start));
        budget.period = Period::Weekly;
        assert_eq!(
            budget_range(&budget).1,
            NaiveDate::from_ymd_opt(2026, 1, 11).unwrap()
        );
        budget.period = Period::Custom;
        assert_eq!(
            budget_range(&budget).1,
            NaiveDate::from_ymd_opt(9999, 12, 31).unwrap()
        );
        budget.end_on = Some(NaiveDate::from_ymd_opt(2026, 1, 20).unwrap());
        assert_eq!(
            budget_range(&budget).1,
            NaiveDate::from_ymd_opt(2026, 1, 20).unwrap()
        );
    }

    #[test]
    fn spent_only_counts_selected_categories_in_range() {
        let (repo, food, other) = setup();
        let id = budget(
            &repo,
            Period::Monthly,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        repo.add_budget_category(id, food).unwrap();
        spend(
            &repo,
            food,
            300_000,
            NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(),
        );
        spend(
            &repo,
            food,
            200_000,
            NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
        );
        spend(
            &repo,
            other,
            400_000,
            NaiveDate::from_ymd_opt(2026, 1, 20).unwrap(),
        );
        spend(
            &repo,
            food,
            500_000,
            NaiveDate::from_ymd_opt(2026, 2, 5).unwrap(),
        );

        assert_eq!(budget_spent(&repo, id).unwrap(), 500_000);
        let status = budget_status(&repo, id).unwrap();
        assert_eq!(status.remaining, 500_000);
        assert!(!status.exceeded);
    }

    #[test]
    fn empty_category_list_counts_all_expenses_and_reports_exceeded() {
        let (repo, food, _) = setup();
        let id = budget(
            &repo,
            Period::Monthly,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        spend(
            &repo,
            food,
            600_000,
            NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(),
        );
        spend(
            &repo,
            food,
            500_000,
            NaiveDate::from_ymd_opt(2026, 1, 6).unwrap(),
        );
        assert_eq!(budget_spent(&repo, id).unwrap(), 1_100_000);
        let status = budget_status(&repo, id).unwrap();
        assert_eq!(status.remaining, -100_000);
        assert!(status.exceeded);
    }

    #[test]
    fn income_and_transfer_are_not_counted_as_spending() {
        let (repo, food, _) = setup();
        let id = budget(
            &repo,
            Period::Monthly,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        );
        repo.add_budget_category(id, food).unwrap();
        repo.insert_transaction(&NewTransaction {
            wallet_id: None,
            category_id: Some(food),
            kind: Kind::Income,
            amount: 900_000,
            to_wallet_id: None,
            note: String::new(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 1, 5).unwrap(),
            source: Source::Manual,
            recurring_id: None,
        })
        .unwrap();
        assert_eq!(budget_spent(&repo, id).unwrap(), 0);
    }
}
