use std::path::Path;

use chrono::{NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, Row, Statement, params};

use crate::error::{Error, Result};
use crate::migrations::{migrate, seed_categories, seed_wallet};
use crate::models::*;
use crate::notification::{NotificationDraft, NotificationEvent, ParsedNotification};

pub struct Repository {
    conn: Connection,
}

impl Repository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let mut conn = Connection::open(path)?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn in_memory() -> Result<Self> {
        let mut conn = Connection::open_in_memory()?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    pub fn clear_all(&mut self) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "DELETE FROM savings_entries;
             DELETE FROM budget_categories;
             DELETE FROM transactions;
             DELETE FROM recurring;
             DELETE FROM budgets;
             DELETE FROM savings_goals;
             DELETE FROM wallets;
             DELETE FROM categories;
             DELETE FROM notification_events;
             DELETE FROM notification_drafts;
             DELETE FROM settings;
             DELETE FROM sqlite_sequence;",
        )?;
        seed_wallet(&tx)?;
        seed_categories(&tx)?;
        tx.commit()?;
        Ok(())
    }

    pub fn notification_enabled(&self) -> Result<bool> {
        Ok(self.get_setting("notif_enabled")?.as_deref() == Some("1"))
    }

    pub fn set_notification_enabled(&self, enabled: bool) -> Result<()> {
        self.set_setting("notif_enabled", if enabled { "1" } else { "0" })
    }

    pub fn notification_packages(&self) -> Result<Vec<String>> {
        let raw = self.get_setting("notif_packages")?.unwrap_or_default();
        Ok(raw
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect())
    }

    pub fn set_notification_packages(&self, packages: &[String]) -> Result<()> {
        let mut cleaned: Vec<&str> = packages
            .iter()
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .collect();
        cleaned.sort_unstable();
        cleaned.dedup();
        self.set_setting("notif_packages", &cleaned.join(","))
    }

    pub fn insert_notification_event(
        &self,
        package: &str,
        title: &str,
        body: &str,
        received_at: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO notification_events (package, title, body, received_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![package, title, body, received_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn drain_notification_events(&self) -> Result<Vec<NotificationEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, package, title, body, received_at FROM notification_events ORDER BY id",
        )?;
        let events = stmt
            .query_map([], |row| {
                Ok(NotificationEvent {
                    id: row.get(0)?,
                    package: row.get(1)?,
                    title: row.get(2)?,
                    body: row.get(3)?,
                    received_at: row.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        self.conn.execute("DELETE FROM notification_events", [])?;
        Ok(events)
    }

    pub fn insert_notification_draft(&self, draft: &ParsedNotification) -> Result<bool> {
        let rows = self.conn.execute(
            "INSERT OR IGNORE INTO notification_drafts
             (package, title, body, amount, kind, note, category, occurred_on, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                draft.package,
                draft.title,
                draft.body,
                draft.amount,
                draft.kind.as_str(),
                draft.note,
                draft.category,
                draft.occurred_on.to_string(),
                draft.created_at,
            ],
        )?;
        Ok(rows > 0)
    }

    pub fn list_notification_drafts(&self) -> Result<Vec<NotificationDraft>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, package, title, body, amount, kind, note, category, occurred_on, created_at
             FROM notification_drafts ORDER BY id DESC",
        )?;
        stmt.query_map([], |row| {
            let kind: String = row.get(5)?;
            let occurred_on: String = row.get(8)?;
            Ok(NotificationDraft {
                id: row.get(0)?,
                package: row.get(1)?,
                title: row.get(2)?,
                body: row.get(3)?,
                amount: row.get(4)?,
                kind: Kind::parse(&kind).unwrap_or(Kind::Expense),
                note: row.get(6)?,
                category: row.get(7)?,
                occurred_on: NaiveDate::parse_from_str(&occurred_on, "%Y-%m-%d")
                    .unwrap_or_else(|_| Utc::now().date_naive()),
                created_at: row.get(9)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Error::from)
    }

    pub fn delete_notification_draft(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM notification_drafts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_notification_drafts(&self) -> Result<()> {
        self.conn.execute("DELETE FROM notification_drafts", [])?;
        Ok(())
    }

    pub fn insert_wallet(&self, wallet: &NewWallet) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO wallets (name, icon, color, opening_balance, sort_order, is_default)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                wallet.name,
                wallet.icon,
                wallet.color,
                wallet.opening_balance,
                wallet.sort_order,
                i64::from(wallet.is_default),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_wallets(&self) -> Result<Vec<Wallet>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, icon, color, opening_balance, sort_order, is_default, archived
             FROM wallets ORDER BY sort_order, id",
        )?;
        map_rows(&mut stmt, [], |row| {
            Ok(Wallet {
                id: row.get(0)?,
                name: row.get(1)?,
                icon: row.get(2)?,
                color: row.get(3)?,
                opening_balance: row.get(4)?,
                sort_order: row.get(5)?,
                is_default: row.get::<_, i64>(6)? != 0,
                archived: row.get::<_, i64>(7)? != 0,
            })
        })
    }

    pub fn update_wallet(&self, id: i64, wallet: &NewWallet) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE wallets SET name = ?2, icon = ?3, color = ?4,
                    opening_balance = ?5, sort_order = ?6, is_default = ?7
             WHERE id = ?1",
            params![
                id,
                wallet.name,
                wallet.icon,
                wallet.color,
                wallet.opening_balance,
                wallet.sort_order,
                i64::from(wallet.is_default),
            ],
        )?;
        ensure_updated(changed)
    }

    pub fn delete_wallet(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM wallets WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn set_default_wallet(&self, id: i64) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("UPDATE wallets SET is_default = 0", [])?;
        tx.execute(
            "UPDATE wallets SET is_default = 1 WHERE id = ?1",
            params![id],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn insert_category(&self, category: &NewCategory) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO categories (name, kind, icon, color, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                category.name,
                category.kind.as_str(),
                category.icon,
                category.color,
                category.sort_order,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_categories(&self, kind: Option<CategoryKind>) -> Result<Vec<Category>> {
        match kind {
            Some(kind) => {
                let mut stmt = self.conn.prepare(
                    "SELECT id, name, kind, icon, color, sort_order FROM categories
                     WHERE kind = ?1 ORDER BY sort_order, id",
                )?;
                map_rows(&mut stmt, params![kind.as_str()], map_category)
            }
            None => {
                let mut stmt = self.conn.prepare(
                    "SELECT id, name, kind, icon, color, sort_order FROM categories
                     ORDER BY kind, sort_order, id",
                )?;
                map_rows(&mut stmt, [], map_category)
            }
        }
    }

    pub fn update_category(&self, id: i64, category: &NewCategory) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE categories SET name = ?2, kind = ?3, icon = ?4, color = ?5, sort_order = ?6
             WHERE id = ?1",
            params![
                id,
                category.name,
                category.kind.as_str(),
                category.icon,
                category.color,
                category.sort_order,
            ],
        )?;
        ensure_updated(changed)
    }

    pub fn delete_category(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM categories WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn find_category(&self, name: &str, kind: CategoryKind) -> Result<Option<Category>> {
        Ok(self
            .list_categories(Some(kind))?
            .into_iter()
            .find(|category| category.name == name))
    }

    pub fn insert_transaction(&self, transaction: &NewTransaction) -> Result<i64> {
        validate_transaction(transaction)?;
        self.conn.execute(
            "INSERT INTO transactions
             (wallet_id, category_id, kind, amount, to_wallet_id, note,
              occurred_on, created_at, source, recurring_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                transaction.wallet_id,
                transaction.category_id,
                transaction.kind.as_str(),
                transaction.amount,
                transaction.to_wallet_id,
                transaction.note,
                transaction.occurred_on.format("%Y-%m-%d").to_string(),
                now_string(),
                transaction.source.as_str(),
                transaction.recurring_id,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_transaction(&self, id: i64, transaction: &NewTransaction) -> Result<()> {
        validate_transaction(transaction)?;
        let changed = self.conn.execute(
            "UPDATE transactions SET wallet_id = ?2, category_id = ?3, kind = ?4,
                    amount = ?5, to_wallet_id = ?6, note = ?7, occurred_on = ?8,
                    source = ?9, recurring_id = ?10
             WHERE id = ?1",
            params![
                id,
                transaction.wallet_id,
                transaction.category_id,
                transaction.kind.as_str(),
                transaction.amount,
                transaction.to_wallet_id,
                transaction.note,
                transaction.occurred_on.format("%Y-%m-%d").to_string(),
                transaction.source.as_str(),
                transaction.recurring_id,
            ],
        )?;
        if changed == 0 {
            return Err(Error::InvalidTransaction("id"));
        }
        Ok(())
    }

    pub fn get_transaction(&self, id: i64) -> Result<Option<Transaction>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, wallet_id, category_id, kind, amount, to_wallet_id, note,
                    occurred_on, created_at, source, recurring_id
             FROM transactions WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id])?;
        match rows.next()? {
            Some(row) => map_transaction(row).map(Some),
            None => Ok(None),
        }
    }

    pub fn list_transactions(&self) -> Result<Vec<Transaction>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, wallet_id, category_id, kind, amount, to_wallet_id, note,
                    occurred_on, created_at, source, recurring_id
             FROM transactions ORDER BY occurred_on, id",
        )?;
        map_rows(&mut stmt, [], map_transaction)
    }

    pub fn delete_transaction(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM transactions WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn insert_budget(&self, budget: &NewBudget) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO budgets (name, amount, period, start_on, end_on)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                budget.name,
                budget.amount,
                budget.period.as_str(),
                budget.start_on.format("%Y-%m-%d").to_string(),
                budget
                    .end_on
                    .map(|date| date.format("%Y-%m-%d").to_string()),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_budget(&self, id: i64, budget: &NewBudget) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE budgets SET name = ?2, amount = ?3, period = ?4, start_on = ?5, end_on = ?6
             WHERE id = ?1",
            params![
                id,
                budget.name,
                budget.amount,
                budget.period.as_str(),
                budget.start_on.format("%Y-%m-%d").to_string(),
                budget
                    .end_on
                    .map(|date| date.format("%Y-%m-%d").to_string()),
            ],
        )?;
        ensure_updated(changed)
    }

    pub fn list_budgets(&self) -> Result<Vec<Budget>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, amount, period, start_on, end_on FROM budgets ORDER BY id",
        )?;
        map_rows(&mut stmt, [], |row| {
            let period = Period::parse(&row.get::<_, String>(3)?)
                .ok_or(Error::InvalidTransaction("period"))?;
            let start_on = parse_date(row.get(4)?)?;
            let end_on = match row.get::<_, Option<String>>(5)? {
                Some(value) => Some(parse_date(value)?),
                None => None,
            };
            Ok(Budget {
                id: row.get(0)?,
                name: row.get(1)?,
                amount: row.get(2)?,
                period,
                start_on,
                end_on,
            })
        })
    }

    pub fn add_budget_category(&self, budget_id: i64, category_id: i64) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO budget_categories (budget_id, category_id) VALUES (?1, ?2)",
            params![budget_id, category_id],
        )?;
        Ok(())
    }

    pub fn clear_budget_categories(&self, budget_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM budget_categories WHERE budget_id = ?1",
            params![budget_id],
        )?;
        Ok(())
    }

    pub fn list_budget_categories(&self, budget_id: i64) -> Result<Vec<i64>> {
        let mut stmt = self.conn.prepare(
            "SELECT category_id FROM budget_categories WHERE budget_id = ?1 ORDER BY category_id",
        )?;
        map_rows(&mut stmt, params![budget_id], |row| Ok(row.get(0)?))
    }

    pub fn delete_budget(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM budgets WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn insert_savings_goal(&self, goal: &NewSavingsGoal) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO savings_goals (name, target, target_date, color, note)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                goal.name,
                goal.target,
                goal.target_date.format("%Y-%m-%d").to_string(),
                goal.color,
                goal.note,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_savings_goal(&self, id: i64, goal: &NewSavingsGoal) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE savings_goals SET name = ?2, target = ?3, target_date = ?4,
                    color = ?5, note = ?6
             WHERE id = ?1",
            params![
                id,
                goal.name,
                goal.target,
                goal.target_date.format("%Y-%m-%d").to_string(),
                goal.color,
                goal.note,
            ],
        )?;
        ensure_updated(changed)
    }

    pub fn delete_savings_goal(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM savings_goals WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_savings_goals(&self) -> Result<Vec<SavingsGoal>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, target, target_date, color, note FROM savings_goals ORDER BY id",
        )?;
        map_rows(&mut stmt, [], |row| {
            Ok(SavingsGoal {
                id: row.get(0)?,
                name: row.get(1)?,
                target: row.get(2)?,
                target_date: parse_date(row.get(3)?)?,
                color: row.get(4)?,
                note: row.get(5)?,
            })
        })
    }

    pub fn insert_savings_entry(
        &self,
        goal_id: i64,
        amount: i64,
        occurred_on: NaiveDate,
    ) -> Result<i64> {
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        self.conn.execute(
            "INSERT INTO savings_entries (goal_id, amount, occurred_on) VALUES (?1, ?2, ?3)",
            params![goal_id, amount, occurred_on.format("%Y-%m-%d").to_string()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_savings_entries(&self, goal_id: i64) -> Result<Vec<SavingsEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, goal_id, amount, occurred_on FROM savings_entries
             WHERE goal_id = ?1 ORDER BY occurred_on, id",
        )?;
        map_rows(&mut stmt, params![goal_id], |row| {
            Ok(SavingsEntry {
                id: row.get(0)?,
                goal_id: row.get(1)?,
                amount: row.get(2)?,
                occurred_on: parse_date(row.get(3)?)?,
            })
        })
    }

    pub fn insert_recurring(&self, recurring: &NewRecurring) -> Result<i64> {
        if recurring.amount <= 0 || recurring.every <= 0 {
            return Err(Error::InvalidAmount);
        }
        self.conn.execute(
            "INSERT INTO recurring
             (name, wallet_id, category_id, kind, amount, to_wallet_id, note,
              every, unit, next_on, end_on, mode, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                recurring.name,
                recurring.wallet_id,
                recurring.category_id,
                recurring.kind.as_str(),
                recurring.amount,
                recurring.to_wallet_id,
                recurring.note,
                recurring.every,
                recurring.unit.as_str(),
                recurring.next_on.format("%Y-%m-%d").to_string(),
                recurring
                    .end_on
                    .map(|date| date.format("%Y-%m-%d").to_string()),
                recurring.mode.as_str(),
                now_string(),
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_recurring(&self, id: i64, recurring: &NewRecurring) -> Result<()> {
        if recurring.amount <= 0 || recurring.every <= 0 {
            return Err(Error::InvalidAmount);
        }
        let changed = self.conn.execute(
            "UPDATE recurring SET name = ?2, wallet_id = ?3, category_id = ?4,
                    kind = ?5, amount = ?6, to_wallet_id = ?7, note = ?8,
                    every = ?9, unit = ?10, next_on = ?11, end_on = ?12, mode = ?13
             WHERE id = ?1",
            params![
                id,
                recurring.name,
                recurring.wallet_id,
                recurring.category_id,
                recurring.kind.as_str(),
                recurring.amount,
                recurring.to_wallet_id,
                recurring.note,
                recurring.every,
                recurring.unit.as_str(),
                recurring.next_on.format("%Y-%m-%d").to_string(),
                recurring
                    .end_on
                    .map(|date| date.format("%Y-%m-%d").to_string()),
                recurring.mode.as_str(),
            ],
        )?;
        ensure_updated(changed)
    }

    pub fn list_recurring(&self) -> Result<Vec<Recurring>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, wallet_id, category_id, kind, amount, to_wallet_id, note,
                    every, unit, next_on, end_on, mode, created_at
             FROM recurring ORDER BY id",
        )?;
        map_rows(&mut stmt, [], |row| {
            let kind =
                Kind::parse(&row.get::<_, String>(4)?).ok_or(Error::InvalidTransaction("kind"))?;
            let unit = RecurringUnit::parse(&row.get::<_, String>(9)?)
                .ok_or(Error::InvalidTransaction("unit"))?;
            let mode = RecurringMode::parse(&row.get::<_, String>(12)?)
                .ok_or(Error::InvalidTransaction("mode"))?;
            let next_on = parse_date(row.get(10)?)?;
            let end_on = match row.get::<_, Option<String>>(11)? {
                Some(value) => Some(parse_date(value)?),
                None => None,
            };
            Ok(Recurring {
                id: row.get(0)?,
                name: row.get(1)?,
                wallet_id: row.get(2)?,
                category_id: row.get(3)?,
                kind,
                amount: row.get(5)?,
                to_wallet_id: row.get(6)?,
                note: row.get(7)?,
                every: row.get(8)?,
                unit,
                next_on,
                end_on,
                mode,
                created_at: row.get(13)?,
            })
        })
    }

    pub fn set_recurring_next_on(&self, id: i64, next_on: NaiveDate) -> Result<()> {
        self.conn.execute(
            "UPDATE recurring SET next_on = ?2 WHERE id = ?1",
            params![id, next_on.format("%Y-%m-%d").to_string()],
        )?;
        Ok(())
    }

    pub fn delete_recurring(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM recurring WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn user_name(&self) -> Result<Option<String>> {
        self.get_setting("user_name")
    }

    pub fn set_user_name(&self, raw: &str) -> Result<String> {
        let name = normalize_user_name(raw)?;
        self.set_setting("user_name", &name)?;
        Ok(name)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(Error::from)
    }
}

pub const MAX_USER_NAME_CHARS: usize = 24;

pub fn normalize_user_name(raw: &str) -> Result<String> {
    let name: String = raw
        .chars()
        .filter(|ch| !ch.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(MAX_USER_NAME_CHARS)
        .collect();
    if name.is_empty() {
        return Err(Error::InvalidTransaction("user_name"));
    }
    Ok(name)
}

fn ensure_updated(changed: usize) -> Result<()> {
    if changed == 0 {
        Err(Error::InvalidTransaction("id"))
    } else {
        Ok(())
    }
}

fn validate_transaction(transaction: &NewTransaction) -> Result<()> {
    match transaction.kind {
        Kind::Adjustment => {
            if transaction.amount == 0 {
                return Err(Error::InvalidAmount);
            }
        }
        _ => {
            if transaction.amount <= 0 {
                return Err(Error::InvalidAmount);
            }
        }
    }
    if transaction.kind == Kind::Transfer && transaction.to_wallet_id.is_none() {
        return Err(Error::InvalidTransaction("to_wallet_id"));
    }
    Ok(())
}

fn map_rows<T>(
    stmt: &mut Statement<'_>,
    params: impl rusqlite::Params,
    map: impl Fn(&Row<'_>) -> Result<T>,
) -> Result<Vec<T>> {
    let mut rows = stmt.query(params)?;
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        result.push(map(row)?);
    }
    Ok(result)
}

fn map_category(row: &Row<'_>) -> Result<Category> {
    let kind = CategoryKind::parse(&row.get::<_, String>(2)?)
        .ok_or(Error::InvalidTransaction("category kind"))?;
    Ok(Category {
        id: row.get(0)?,
        name: row.get(1)?,
        kind,
        icon: row.get(3)?,
        color: row.get(4)?,
        sort_order: row.get(5)?,
    })
}

fn map_transaction(row: &Row<'_>) -> Result<Transaction> {
    let kind = Kind::parse(&row.get::<_, String>(3)?).ok_or(Error::InvalidTransaction("kind"))?;
    let source =
        Source::parse(&row.get::<_, String>(9)?).ok_or(Error::InvalidTransaction("source"))?;
    Ok(Transaction {
        id: row.get(0)?,
        wallet_id: row.get(1)?,
        category_id: row.get(2)?,
        kind,
        amount: row.get(4)?,
        to_wallet_id: row.get(5)?,
        note: row.get(6)?,
        occurred_on: parse_date(row.get(7)?)?,
        created_at: row.get(8)?,
        source,
        recurring_id: row.get(10)?,
    })
}

fn parse_date(value: String) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(&value, "%Y-%m-%d").map_err(|_| Error::InvalidDate)
}

fn now_string() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notification::parse_notification;

    fn repo() -> Repository {
        Repository::in_memory().unwrap()
    }

    #[test]
    fn inserting_amount_validates_direction_by_kind() {
        let repo = repo();
        let base = NewTransaction {
            wallet_id: None,
            category_id: None,
            kind: Kind::Expense,
            amount: 10_000,
            to_wallet_id: None,
            note: String::new(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            source: Source::Manual,
            recurring_id: None,
        };

        assert!(repo.insert_transaction(&base).is_ok());
        let negative = NewTransaction {
            amount: -10_000,
            ..base.clone()
        };
        assert!(matches!(
            repo.insert_transaction(&negative),
            Err(Error::InvalidAmount)
        ));
        let zero = NewTransaction {
            amount: 0,
            kind: Kind::Income,
            ..base.clone()
        };
        assert!(matches!(
            repo.insert_transaction(&zero),
            Err(Error::InvalidAmount)
        ));
        let adjustment = NewTransaction {
            amount: -10_000,
            kind: Kind::Adjustment,
            ..base.clone()
        };
        assert!(repo.insert_transaction(&adjustment).is_ok());
        let transfer = NewTransaction {
            kind: Kind::Transfer,
            ..base
        };
        assert!(matches!(
            repo.insert_transaction(&transfer),
            Err(Error::InvalidTransaction("to_wallet_id"))
        ));
    }

    #[test]
    fn updating_transaction_changes_stored_values() {
        let repo = repo();
        let id = repo
            .insert_transaction(&NewTransaction {
                wallet_id: None,
                category_id: None,
                kind: Kind::Expense,
                amount: 25_000,
                to_wallet_id: None,
                note: "Kopi".into(),
                occurred_on: NaiveDate::from_ymd_opt(2026, 1, 2).unwrap(),
                source: Source::Manual,
                recurring_id: None,
            })
            .unwrap();

        repo.update_transaction(
            id,
            &NewTransaction {
                wallet_id: None,
                category_id: None,
                kind: Kind::Expense,
                amount: 30_000,
                to_wallet_id: None,
                note: "Kopi susu".into(),
                occurred_on: NaiveDate::from_ymd_opt(2026, 1, 3).unwrap(),
                source: Source::Manual,
                recurring_id: None,
            },
        )
        .unwrap();

        let stored = repo.get_transaction(id).unwrap().unwrap();
        assert_eq!(stored.amount, 30_000);
        assert_eq!(stored.note, "Kopi susu");
        assert_eq!(
            stored.occurred_on,
            NaiveDate::from_ymd_opt(2026, 1, 3).unwrap()
        );
        assert_eq!(repo.list_transactions().unwrap().len(), 1);

        let base = NewTransaction {
            wallet_id: None,
            category_id: None,
            kind: Kind::Expense,
            amount: 1_000,
            to_wallet_id: None,
            note: String::new(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 1, 3).unwrap(),
            source: Source::Manual,
            recurring_id: None,
        };
        assert!(matches!(
            repo.update_transaction(
                id,
                &NewTransaction {
                    amount: 0,
                    ..base.clone()
                }
            ),
            Err(Error::InvalidAmount)
        ));
        assert!(matches!(
            repo.update_transaction(id + 99, &base),
            Err(Error::InvalidTransaction("id"))
        ));
    }

    #[test]
    fn deleting_category_or_wallet_keeps_transactions() {
        let repo = repo();
        let wallet_id = repo
            .insert_wallet(&NewWallet {
                name: "Dompet Cadangan".into(),
                icon: String::new(),
                color: String::new(),
                opening_balance: 0,
                sort_order: 1,
                is_default: false,
            })
            .unwrap();
        let category_id = repo
            .insert_category(&NewCategory {
                name: "Kopi".into(),
                kind: CategoryKind::Expense,
                icon: String::new(),
                color: String::new(),
                sort_order: 9,
            })
            .unwrap();
        repo.insert_transaction(&NewTransaction {
            wallet_id: Some(wallet_id),
            category_id: Some(category_id),
            kind: Kind::Expense,
            amount: 25_000,
            to_wallet_id: None,
            note: "Kopi".into(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 1, 2).unwrap(),
            source: Source::Manual,
            recurring_id: None,
        })
        .unwrap();

        repo.delete_category(category_id).unwrap();
        repo.delete_wallet(wallet_id).unwrap();

        let transactions = repo.list_transactions().unwrap();
        assert_eq!(transactions.len(), 1);
        assert_eq!(transactions[0].category_id, None);
        assert_eq!(transactions[0].wallet_id, None);
        assert_eq!(transactions[0].amount, 25_000);
    }

    #[test]
    fn category_and_wallet_seeding_and_settings() {
        let repo = repo();
        assert_eq!(repo.list_wallets().unwrap().len(), 1);
        assert_eq!(repo.list_categories(None).unwrap().len(), 11);
        assert_eq!(
            repo.list_categories(Some(CategoryKind::Expense))
                .unwrap()
                .len(),
            6
        );
        assert_eq!(
            repo.list_categories(Some(CategoryKind::Income))
                .unwrap()
                .len(),
            5
        );

        repo.set_setting("pin", "123456").unwrap();
        assert_eq!(repo.get_setting("pin").unwrap(), Some("123456".into()));
        assert_eq!(repo.get_setting("missing").unwrap(), None);
    }

    #[test]
    fn recurring_and_budget_crud() {
        let repo = repo();
        let budget_id = repo
            .insert_budget(&NewBudget {
                name: "Makan".into(),
                amount: 1_000_000,
                period: Period::Monthly,
                start_on: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
                end_on: None,
            })
            .unwrap();
        let category_id = repo.list_categories(Some(CategoryKind::Expense)).unwrap()[0].id;
        repo.add_budget_category(budget_id, category_id).unwrap();
        repo.add_budget_category(budget_id, category_id).unwrap();
        assert_eq!(
            repo.list_budget_categories(budget_id).unwrap(),
            vec![category_id]
        );
        assert_eq!(repo.list_budgets().unwrap().len(), 1);

        let recurring_id = repo
            .insert_recurring(&NewRecurring {
                name: "Gaji".into(),
                wallet_id: None,
                category_id: None,
                kind: Kind::Income,
                amount: 5_000_000,
                to_wallet_id: None,
                note: String::new(),
                every: 1,
                unit: RecurringUnit::Month,
                next_on: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
                end_on: None,
                mode: RecurringMode::Auto,
            })
            .unwrap();
        repo.set_recurring_next_on(recurring_id, NaiveDate::from_ymd_opt(2026, 2, 28).unwrap())
            .unwrap();
        let recurring = repo.list_recurring().unwrap().remove(0);
        assert_eq!(
            recurring.next_on,
            NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()
        );
        assert_eq!(recurring.amount, 5_000_000);
    }

    #[test]
    fn editing_and_reordering_management_records() {
        let repo = repo();
        let original = repo.list_wallets().unwrap().remove(0);
        repo.insert_wallet(&NewWallet {
            name: "Cadangan".into(),
            icon: "wallet".into(),
            color: "#6c8ebf".into(),
            opening_balance: 50_000,
            sort_order: 1,
            is_default: false,
        })
        .unwrap();
        let cadangan = repo
            .list_wallets()
            .unwrap()
            .into_iter()
            .find(|wallet| wallet.name == "Cadangan")
            .unwrap();
        repo.update_wallet(
            original.id,
            &NewWallet {
                name: "Utama Baru".into(),
                icon: "card".into(),
                color: "#38a3a5".into(),
                opening_balance: 10_000,
                sort_order: 1,
                is_default: false,
            },
        )
        .unwrap();
        let reorder = NewWallet {
            name: "Utama Baru".into(),
            icon: "card".into(),
            color: "#38a3a5".into(),
            opening_balance: 10_000,
            sort_order: 2,
            is_default: true,
        };
        repo.update_wallet(original.id, &reorder).unwrap();
        let wallets = repo.list_wallets().unwrap();
        assert_eq!(wallets[0].id, cadangan.id);
        assert_eq!(wallets[1].name, "Utama Baru");
        assert_eq!(wallets[1].opening_balance, 10_000);

        let category_id = repo
            .list_categories(Some(CategoryKind::Expense))
            .unwrap()
            .remove(0)
            .id;
        repo.update_category(
            category_id,
            &NewCategory {
                name: "Belanja".into(),
                kind: CategoryKind::Expense,
                icon: "card".into(),
                color: "#ff9f68".into(),
                sort_order: 99,
            },
        )
        .unwrap();
        let category = repo
            .list_categories(None)
            .unwrap()
            .into_iter()
            .find(|item| item.id == category_id)
            .unwrap();
        assert_eq!(category.name, "Belanja");
        assert_eq!(category.sort_order, 99);

        let budget_id = repo
            .insert_budget(&NewBudget {
                name: "Awal".into(),
                amount: 100_000,
                period: Period::Monthly,
                start_on: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                end_on: None,
            })
            .unwrap();
        repo.update_budget(
            budget_id,
            &NewBudget {
                name: "Ubah".into(),
                amount: 250_000,
                period: Period::Weekly,
                start_on: NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
                end_on: Some(NaiveDate::from_ymd_opt(2026, 12, 13).unwrap()),
            },
        )
        .unwrap();
        let budget = repo
            .list_budgets()
            .unwrap()
            .into_iter()
            .find(|item| item.id == budget_id)
            .unwrap();
        assert_eq!(budget.name, "Ubah");
        assert_eq!(budget.amount, 250_000);
        assert_eq!(budget.period, Period::Weekly);

        let goal_id = repo
            .insert_savings_goal(&NewSavingsGoal {
                name: "Liburan".into(),
                target: 1_000_000,
                target_date: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
                color: String::new(),
                note: String::new(),
            })
            .unwrap();
        repo.insert_savings_entry(
            goal_id,
            100_000,
            NaiveDate::from_ymd_opt(2026, 12, 2).unwrap(),
        )
        .unwrap();
        repo.update_savings_goal(
            goal_id,
            &NewSavingsGoal {
                name: "Liburan Baru".into(),
                target: 2_000_000,
                target_date: NaiveDate::from_ymd_opt(2027, 1, 31).unwrap(),
                color: "#38a3a5".into(),
                note: "Catatan".into(),
            },
        )
        .unwrap();
        let goal = repo
            .list_savings_goals()
            .unwrap()
            .into_iter()
            .find(|item| item.id == goal_id)
            .unwrap();
        assert_eq!(goal.name, "Liburan Baru");
        assert_eq!(goal.target, 2_000_000);
        assert_eq!(repo.list_savings_entries(goal_id).unwrap().len(), 1);
        repo.delete_savings_goal(goal_id).unwrap();
        assert!(repo.list_savings_entries(goal_id).unwrap().is_empty());

        let recurring_id = repo
            .insert_recurring(&NewRecurring {
                name: "Sewa".into(),
                wallet_id: None,
                category_id: None,
                kind: Kind::Expense,
                amount: 500_000,
                to_wallet_id: None,
                note: String::new(),
                every: 1,
                unit: RecurringUnit::Month,
                next_on: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
                end_on: None,
                mode: RecurringMode::Remind,
            })
            .unwrap();
        let mut edited = NewRecurring {
            name: "Sewa".into(),
            wallet_id: None,
            category_id: None,
            kind: Kind::Expense,
            amount: 500_000,
            to_wallet_id: None,
            note: String::new(),
            every: 1,
            unit: RecurringUnit::Month,
            next_on: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
            end_on: None,
            mode: RecurringMode::Remind,
        };
        edited.name = "Sewa Baru".into();
        edited.amount = 750_000;
        edited.every = 2;
        edited.next_on = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        edited.mode = RecurringMode::Auto;
        repo.update_recurring(recurring_id, &edited).unwrap();
        let recurring = repo
            .list_recurring()
            .unwrap()
            .into_iter()
            .find(|item| item.id == recurring_id)
            .unwrap();
        assert_eq!(recurring.name, "Sewa Baru");
        assert_eq!(recurring.amount, 750_000);
        assert_eq!(recurring.every, 2);
        assert_eq!(recurring.mode, RecurringMode::Auto);
        edited.amount = 0;
        assert!(matches!(
            repo.update_recurring(recurring_id, &edited),
            Err(Error::InvalidAmount)
        ));
    }

    #[test]
    fn savings_goals_and_entries() {
        let repo = repo();
        let goal_id = repo
            .insert_savings_goal(&NewSavingsGoal {
                name: "Liburan".into(),
                target: 10_000_000,
                target_date: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
                color: String::new(),
                note: String::new(),
            })
            .unwrap();
        repo.insert_savings_entry(
            goal_id,
            1_000_000,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        )
        .unwrap();
        assert!(matches!(
            repo.insert_savings_entry(goal_id, -1, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
            Err(Error::InvalidAmount)
        ));
        assert_eq!(repo.list_savings_goals().unwrap().len(), 1);
        assert_eq!(repo.list_savings_entries(goal_id).unwrap().len(), 1);
    }

    #[test]
    fn notification_listener_is_off_by_default_and_drafts_are_deduplicated() {
        let repo = repo();
        assert!(!repo.notification_enabled().unwrap());
        assert!(repo.notification_packages().unwrap().is_empty());

        let packages = vec!["id.bca".to_string(), "id.gopay".to_string()];
        repo.set_notification_packages(&packages).unwrap();
        repo.set_notification_enabled(true).unwrap();
        assert!(repo.notification_enabled().unwrap());
        assert_eq!(repo.notification_packages().unwrap(), packages);

        repo.insert_notification_event("id.bca", "BCA", "Pembayaran Rp 25.000", "2026-12-22")
            .unwrap();
        let events = repo.drain_notification_events().unwrap();
        assert_eq!(events.len(), 1);
        assert!(repo.drain_notification_events().unwrap().is_empty());

        let parsed = parse_notification(
            "id.bca",
            "BCA",
            "Pembayaran Rp 25.000 ke Kopi Kenangan",
            NaiveDate::from_ymd_opt(2026, 12, 22).unwrap(),
            "2026-12-22",
        )
        .unwrap();
        assert!(repo.insert_notification_draft(&parsed).unwrap());
        assert!(!repo.insert_notification_draft(&parsed).unwrap());
        let drafts = repo.list_notification_drafts().unwrap();
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].amount, 25_000);
        assert_eq!(drafts[0].kind, Kind::Expense);

        repo.delete_notification_draft(drafts[0].id).unwrap();
        assert!(repo.list_notification_drafts().unwrap().is_empty());
        repo.set_notification_enabled(false).unwrap();
        assert!(!repo.notification_enabled().unwrap());
    }

    #[test]
    fn user_name_is_trimmed_limited_and_cleared_by_clear_all() {
        let mut repo = repo();
        assert_eq!(repo.user_name().unwrap(), None);
        assert!(matches!(
            repo.set_user_name("   \n  "),
            Err(Error::InvalidTransaction("user_name"))
        ));
        assert_eq!(repo.set_user_name("  Rofal  ").unwrap(), "Rofal");
        assert_eq!(repo.user_name().unwrap(), Some("Rofal".into()));
        assert_eq!(
            repo.set_user_name(&"A".repeat(40)).unwrap().chars().count(),
            24
        );
        repo.clear_all().unwrap();
        assert_eq!(repo.user_name().unwrap(), None);
    }
}
