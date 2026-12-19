use chrono::{Datelike, Duration, Months, NaiveDate};
use rusqlite::params;

use crate::error::Result;
use crate::models::{NewTransaction, Recurring, RecurringMode, RecurringUnit, Source};
use crate::repository::Repository;

pub fn next_occurrence(date: NaiveDate, every: i64, unit: RecurringUnit) -> Option<NaiveDate> {
    advance_from(date, date, every, unit)
}

fn advance_from(
    anchor: NaiveDate,
    date: NaiveDate,
    every: i64,
    unit: RecurringUnit,
) -> Option<NaiveDate> {
    if every <= 0 {
        return None;
    }
    match unit {
        RecurringUnit::Day => date.checked_add_signed(Duration::days(every)),
        RecurringUnit::Week => date.checked_add_signed(Duration::weeks(every)),
        RecurringUnit::Month => advance_months(anchor, date, every),
        RecurringUnit::Year => advance_months(anchor, date, every * 12),
    }
}

fn advance_months(anchor: NaiveDate, date: NaiveDate, months: i64) -> Option<NaiveDate> {
    let next = date.checked_add_months(Months::new(months as u32))?;
    Some(next.with_day(anchor.day()).unwrap_or(next))
}

pub fn due_dates(recurring: &Recurring, upto: NaiveDate) -> Vec<NaiveDate> {
    let mut cursor = recurring.next_on;
    let mut dates = Vec::new();
    while cursor <= upto && recurring.end_on.is_none_or(|end| cursor <= end) {
        dates.push(cursor);
        let Some(next) = advance_from(recurring.next_on, cursor, recurring.every, recurring.unit)
        else {
            break;
        };
        if next <= cursor {
            break;
        }
        cursor = next;
        if dates.len() >= 10_000 {
            break;
        }
    }
    dates
}

pub fn materialize(repo: &Repository, on: NaiveDate) -> Result<usize> {
    let recurrings = repo.list_recurring()?;
    let tx = repo.connection().unchecked_transaction()?;
    let mut inserted = 0;

    for recurring in recurrings {
        if recurring.mode != RecurringMode::Auto {
            continue;
        }
        let mut cursor = recurring.next_on;
        while cursor <= on && recurring.end_on.is_none_or(|end| cursor <= end) {
            let existing: i64 = tx.query_row(
                "SELECT COUNT(*) FROM transactions
                 WHERE recurring_id = ?1 AND occurred_on = ?2",
                params![recurring.id, cursor.format("%Y-%m-%d").to_string()],
                |row| row.get(0),
            )?;
            if existing == 0 {
                repo.insert_transaction(&NewTransaction {
                    wallet_id: recurring.wallet_id,
                    category_id: recurring.category_id,
                    kind: recurring.kind,
                    amount: recurring.amount,
                    to_wallet_id: recurring.to_wallet_id,
                    note: recurring.note.clone(),
                    occurred_on: cursor,
                    source: Source::Recurring,
                    recurring_id: Some(recurring.id),
                })?;
                inserted += 1;
            }
            let Some(next) =
                advance_from(recurring.next_on, cursor, recurring.every, recurring.unit)
            else {
                break;
            };
            if next <= cursor {
                break;
            }
            cursor = next;
        }
        if cursor != recurring.next_on {
            repo.set_recurring_next_on(recurring.id, cursor)?;
        }
    }

    tx.commit()?;
    Ok(inserted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CategoryKind, Kind, NewRecurring};
    use crate::repository::Repository;

    fn repo() -> Repository {
        Repository::in_memory().unwrap()
    }

    fn add(
        repo: &Repository,
        mode: RecurringMode,
        unit: RecurringUnit,
        every: i64,
        next_on: NaiveDate,
        end_on: Option<NaiveDate>,
    ) -> i64 {
        repo.insert_recurring(&NewRecurring {
            name: "Rutin".into(),
            wallet_id: None,
            category_id: None,
            kind: Kind::Expense,
            amount: 100_000,
            to_wallet_id: None,
            note: "Rutin".into(),
            every,
            unit,
            next_on,
            end_on,
            mode,
        })
        .unwrap()
    }

    #[test]
    fn monthly_31_falls_on_last_day_of_short_month() {
        let january = NaiveDate::from_ymd_opt(2023, 1, 31).unwrap();
        assert_eq!(
            next_occurrence(january, 1, RecurringUnit::Month),
            Some(NaiveDate::from_ymd_opt(2023, 2, 28).unwrap())
        );
        let january_leap = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        assert_eq!(
            next_occurrence(january_leap, 1, RecurringUnit::Month),
            Some(NaiveDate::from_ymd_opt(2024, 2, 29).unwrap())
        );
        assert_eq!(
            next_occurrence(
                NaiveDate::from_ymd_opt(2023, 1, 31).unwrap(),
                2,
                RecurringUnit::Month
            ),
            Some(NaiveDate::from_ymd_opt(2023, 3, 31).unwrap())
        );
    }

    #[test]
    fn day_week_and_year_intervals() {
        let date = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        assert_eq!(
            next_occurrence(date, 3, RecurringUnit::Day),
            Some(NaiveDate::from_ymd_opt(2026, 1, 4).unwrap())
        );
        assert_eq!(
            next_occurrence(date, 2, RecurringUnit::Week),
            Some(NaiveDate::from_ymd_opt(2026, 1, 15).unwrap())
        );
        assert_eq!(
            next_occurrence(date, 1, RecurringUnit::Year),
            Some(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap())
        );
        assert_eq!(next_occurrence(date, 0, RecurringUnit::Day), None);
    }

    #[test]
    fn due_dates_stop_at_end_on() {
        let repo = repo();
        let id = add(
            &repo,
            RecurringMode::Auto,
            RecurringUnit::Month,
            1,
            NaiveDate::from_ymd_opt(2023, 1, 31).unwrap(),
            Some(NaiveDate::from_ymd_opt(2023, 3, 31).unwrap()),
        );
        let recurring = repo.list_recurring().unwrap().remove(0);
        assert_eq!(recurring.id, id);
        assert_eq!(
            due_dates(&recurring, NaiveDate::from_ymd_opt(2023, 12, 31).unwrap()),
            vec![
                NaiveDate::from_ymd_opt(2023, 1, 31).unwrap(),
                NaiveDate::from_ymd_opt(2023, 2, 28).unwrap(),
                NaiveDate::from_ymd_opt(2023, 3, 31).unwrap(),
            ]
        );
    }

    #[test]
    fn materialize_never_records_twice() {
        let repo = repo();
        add(
            &repo,
            RecurringMode::Auto,
            RecurringUnit::Month,
            1,
            NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
            None,
        );
        assert_eq!(
            materialize(&repo, NaiveDate::from_ymd_opt(2026, 3, 31).unwrap()).unwrap(),
            3
        );
        assert_eq!(repo.list_transactions().unwrap().len(), 3);
        assert_eq!(
            materialize(&repo, NaiveDate::from_ymd_opt(2026, 3, 31).unwrap()).unwrap(),
            0
        );
        assert_eq!(repo.list_transactions().unwrap().len(), 3);
        let recurring = repo.list_recurring().unwrap().remove(0);
        assert_eq!(
            recurring.next_on,
            NaiveDate::from_ymd_opt(2026, 4, 30).unwrap()
        );
        for transaction in repo.list_transactions().unwrap() {
            assert_eq!(transaction.source, Source::Recurring);
            assert_eq!(transaction.amount, 100_000);
        }
    }

    #[test]
    fn remind_mode_does_not_create_transactions() {
        let repo = repo();
        add(
            &repo,
            RecurringMode::Remind,
            RecurringUnit::Month,
            1,
            NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
            None,
        );
        assert_eq!(
            materialize(&repo, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()).unwrap(),
            0
        );
        assert!(repo.list_transactions().unwrap().is_empty());
    }

    #[test]
    fn materialize_respects_end_on_and_category() {
        let repo = repo();
        let category_id = repo
            .list_categories(Some(CategoryKind::Expense))
            .unwrap()
            .remove(0)
            .id;
        let id = repo
            .insert_recurring(&NewRecurring {
                name: "Sewa".into(),
                wallet_id: None,
                category_id: Some(category_id),
                kind: Kind::Expense,
                amount: 250_000,
                to_wallet_id: None,
                note: "Sewa".into(),
                every: 1,
                unit: RecurringUnit::Month,
                next_on: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
                end_on: Some(NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()),
                mode: RecurringMode::Auto,
            })
            .unwrap();
        assert_eq!(
            materialize(&repo, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()).unwrap(),
            2
        );
        let transactions = repo.list_transactions().unwrap();
        assert_eq!(transactions.len(), 2);
        assert_eq!(
            transactions[0].occurred_on,
            NaiveDate::from_ymd_opt(2026, 1, 31).unwrap()
        );
        assert_eq!(
            transactions[1].occurred_on,
            NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()
        );
        assert_eq!(transactions[0].category_id, Some(category_id));
        assert_eq!(transactions[1].recurring_id, Some(id));
    }
}
