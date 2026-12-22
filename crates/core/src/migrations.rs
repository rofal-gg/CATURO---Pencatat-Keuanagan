use rusqlite::{Connection, Result, params};

pub const SCHEMA_VERSION: i32 = 3;

pub const DEFAULT_WALLET_NAME: &str = "Dompet Utama";
pub const EXPENSE_CATEGORY_NAMES: [&str; 6] = [
    "Belanja & Hiburan",
    "Lain-lain",
    "Makan & Minum",
    "Sosial & Amal",
    "Tagihan & Cicilan",
    "Transportasi",
];
pub const INCOME_CATEGORY_NAMES: [&str; 5] =
    ["Penjualan", "Gaji", "Bonus", "Investasi", "Lain-lain"];

const MIGRATION_1: &str = "
CREATE TABLE wallets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    icon TEXT NOT NULL DEFAULT '',
    color TEXT NOT NULL DEFAULT '',
    opening_balance INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    is_default INTEGER NOT NULL DEFAULT 0,
    archived INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE categories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('income', 'expense')),
    icon TEXT NOT NULL DEFAULT '',
    color TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE recurring (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    wallet_id INTEGER REFERENCES wallets(id) ON DELETE SET NULL,
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    kind TEXT NOT NULL CHECK (kind IN ('income', 'expense', 'transfer')),
    amount INTEGER NOT NULL CHECK (amount > 0),
    to_wallet_id INTEGER REFERENCES wallets(id) ON DELETE SET NULL,
    note TEXT NOT NULL DEFAULT '',
    every INTEGER NOT NULL CHECK (every > 0),
    unit TEXT NOT NULL CHECK (unit IN ('day', 'week', 'month', 'year')),
    next_on TEXT NOT NULL,
    end_on TEXT,
    mode TEXT NOT NULL CHECK (mode IN ('remind', 'auto')),
    created_at TEXT NOT NULL
);

CREATE TABLE transactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    wallet_id INTEGER REFERENCES wallets(id) ON DELETE SET NULL,
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    kind TEXT NOT NULL CHECK (kind IN ('income', 'expense', 'transfer', 'adjustment')),
    amount INTEGER NOT NULL CHECK (amount > 0 OR kind = 'adjustment'),
    to_wallet_id INTEGER REFERENCES wallets(id) ON DELETE SET NULL,
    note TEXT NOT NULL DEFAULT '',
    occurred_on TEXT NOT NULL,
    created_at TEXT NOT NULL,
    source TEXT NOT NULL CHECK (source IN ('manual', 'voice', 'ocr', 'csv', 'recurring')),
    recurring_id INTEGER
);
CREATE INDEX transactions_occurred_on ON transactions(occurred_on);
CREATE INDEX transactions_recurring ON transactions(recurring_id, occurred_on);

CREATE TABLE budgets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    amount INTEGER NOT NULL CHECK (amount > 0),
    period TEXT NOT NULL CHECK (period IN ('daily', 'weekly', 'monthly', 'custom')),
    start_on TEXT NOT NULL,
    end_on TEXT
);

CREATE TABLE budget_categories (
    budget_id INTEGER NOT NULL REFERENCES budgets(id) ON DELETE CASCADE,
    category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
    PRIMARY KEY (budget_id, category_id)
);

CREATE TABLE savings_goals (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    target INTEGER NOT NULL CHECK (target > 0),
    target_date TEXT NOT NULL,
    color TEXT NOT NULL DEFAULT '',
    note TEXT NOT NULL DEFAULT ''
);

CREATE TABLE savings_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    goal_id INTEGER NOT NULL REFERENCES savings_goals(id) ON DELETE CASCADE,
    amount INTEGER NOT NULL CHECK (amount > 0),
    occurred_on TEXT NOT NULL
);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
";

const MIGRATION_3: &str = "
CREATE TABLE notification_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    package TEXT NOT NULL,
    title TEXT NOT NULL DEFAULT '',
    body TEXT NOT NULL DEFAULT '',
    received_at TEXT NOT NULL
);

CREATE TABLE notification_drafts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    package TEXT NOT NULL,
    title TEXT NOT NULL DEFAULT '',
    body TEXT NOT NULL DEFAULT '',
    amount INTEGER NOT NULL CHECK (amount > 0),
    kind TEXT NOT NULL CHECK (kind IN ('income', 'expense')),
    note TEXT NOT NULL DEFAULT '',
    category TEXT NOT NULL DEFAULT '',
    occurred_on TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(package, body)
);
";

pub fn migrate(conn: &mut Connection) -> Result<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    let version: i32 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if version < 1 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_1)?;
        tx.pragma_update(None, "user_version", 1)?;
        tx.commit()?;
    }

    if version < 2 {
        let tx = conn.transaction()?;
        seed_wallet(&tx)?;
        seed_categories(&tx)?;
        tx.pragma_update(None, "user_version", 2)?;
        tx.commit()?;
    }

    if version < 3 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_3)?;
        tx.pragma_update(None, "user_version", 3)?;
        tx.commit()?;
    }

    Ok(())
}

pub fn seed_wallet(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO wallets (name, icon, color, opening_balance, sort_order, is_default)
         VALUES (?1, 'wallet', '#3B82F6', 0, 0, 1)",
        params![DEFAULT_WALLET_NAME],
    )?;
    Ok(())
}

pub fn seed_categories(conn: &Connection) -> Result<()> {
    for (index, name) in EXPENSE_CATEGORY_NAMES.iter().enumerate() {
        conn.execute(
            "INSERT INTO categories (name, kind, icon, color, sort_order)
             VALUES (?1, 'expense', '', '', ?2)",
            params![name, index as i64],
        )?;
    }
    for (index, name) in INCOME_CATEGORY_NAMES.iter().enumerate() {
        conn.execute(
            "INSERT INTO categories (name, kind, icon, color, sort_order)
             VALUES (?1, 'income', '', '', ?2)",
            params![name, index as i64],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn
    }

    #[test]
    fn migration_sets_version_and_foreign_keys() {
        let conn = fresh();
        let version: i32 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let foreign_keys: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();
        assert_eq!(foreign_keys, 1);
    }

    #[test]
    fn migration_is_idempotent() {
        let mut conn = fresh();
        migrate(&mut conn).unwrap();
        let wallets: i64 = conn
            .query_row("SELECT COUNT(*) FROM wallets", [], |row| row.get(0))
            .unwrap();
        assert_eq!(wallets, 1);
        let categories: i64 = conn
            .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
            .unwrap();
        assert_eq!(categories, 11);
    }

    #[test]
    fn seed_data_matches_skill() {
        let conn = fresh();
        let name: String = conn
            .query_row("SELECT name FROM wallets WHERE is_default = 1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(name, DEFAULT_WALLET_NAME);
        let balance: i64 = conn
            .query_row(
                "SELECT opening_balance FROM wallets WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(balance, 0);

        let expense: Vec<String> = conn
            .prepare("SELECT name FROM categories WHERE kind = 'expense' ORDER BY sort_order")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(expense, EXPENSE_CATEGORY_NAMES);

        let income: Vec<String> = conn
            .prepare("SELECT name FROM categories WHERE kind = 'income' ORDER BY sort_order")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(income, INCOME_CATEGORY_NAMES);
    }

    #[test]
    fn amount_and_kind_constraints() {
        let conn = fresh();
        let insert = |kind: &str, amount: i64| {
            conn.execute(
                "INSERT INTO transactions (kind, amount, occurred_on, created_at, source)
                 VALUES (?1, ?2, '2026-01-01', '2026-01-01T00:00:00Z', 'manual')",
                params![kind, amount],
            )
        };
        assert!(insert("expense", -100).is_err());
        assert!(insert("income", 0).is_err());
        assert!(insert("expense", 100).is_ok());
        assert!(insert("adjustment", -500).is_ok());
        assert!(insert("unknown", 100).is_err());
        assert!(insert("income", 100,).is_ok());
    }
}
