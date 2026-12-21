use std::path::Path;

use rusqlite::{Connection, backup::Progress};

use crate::{Error, Repository, Result, SCHEMA_VERSION};

pub fn export_backup(repo: &Repository, path: impl AsRef<Path>) -> Result<()> {
    repo.connection()
        .backup("main", path, None::<fn(Progress)>)
        .map_err(Error::from)
}

pub fn import_backup(repo: &mut Repository, path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();
    if !path.exists() {
        return Err(Error::InvalidTransaction("backup"));
    }
    let source = Connection::open(path)?;
    let version: i32 = source
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(Error::from)?;
    let tables: i64 = source
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table'
             AND name IN ('wallets', 'categories', 'transactions', 'settings')",
            [],
            |row| row.get(0),
        )
        .map_err(Error::from)?;
    drop(source);
    if version < SCHEMA_VERSION || tables < 4 {
        return Err(Error::InvalidTransaction("backup"));
    }
    repo.connection_mut()
        .restore("main", path, None::<fn(Progress)>)
        .map_err(Error::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, NewTransaction, Source};
    use chrono::NaiveDate;
    use std::path::PathBuf;

    fn temp_path(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("caturo-{label}-{}-{nanos}.db", std::process::id()))
    }

    #[test]
    fn backup_round_trip_restores_transactions_and_settings() {
        let path = temp_path("roundtrip");
        let mut repo = Repository::in_memory().unwrap();
        repo.set_setting("caturo_test", "nilai").unwrap();
        repo.insert_transaction(&NewTransaction {
            wallet_id: None,
            category_id: None,
            kind: Kind::Expense,
            amount: 25_000,
            to_wallet_id: None,
            note: "Kopi".into(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(),
            source: Source::Manual,
            recurring_id: None,
        })
        .unwrap();
        export_backup(&repo, &path).unwrap();
        assert!(path.exists());

        repo.clear_all().unwrap();
        assert_eq!(repo.list_transactions().unwrap().len(), 0);
        import_backup(&mut repo, &path).unwrap();
        assert_eq!(repo.list_transactions().unwrap().len(), 1);
        assert_eq!(
            repo.get_setting("caturo_test").unwrap(),
            Some("nilai".into())
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn invalid_backup_is_rejected_without_changing_data() {
        let path = temp_path("invalid");
        std::fs::write(&path, b"bukan database").unwrap();
        let mut repo = Repository::in_memory().unwrap();
        assert!(import_backup(&mut repo, &path).is_err());
        assert_eq!(repo.list_transactions().unwrap().len(), 0);
        std::fs::remove_file(path).unwrap();
    }
}
