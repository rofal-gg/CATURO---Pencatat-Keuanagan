pub mod assistant;
pub mod backup;
pub mod balance;
pub mod budget;
pub mod calculator;
pub mod csv;
pub mod error;
pub mod migrations;
pub mod models;
pub mod money;
pub mod notification;
pub mod pin;
pub mod receipt;
pub mod recurring;
pub mod report;
pub mod repository;
pub mod utterance;
pub mod wallet_ops;

pub use assistant::{build_system_prompt, finance_summary};
pub use balance::{Cashflow, cashflow, total_balance, wallet_balance};
pub use calculator::{
    AgeInput, AgeResult, CompoundInput, CompoundResult, SmokingInput, SmokingResult,
    SubscriptionInput, SubscriptionResult, age, compound, smoking, subscriptions,
};
pub use error::{Error, Result};
pub use migrations::{SCHEMA_VERSION, migrate, seed_categories, seed_wallet};
pub use models::*;
pub use notification::{
    NotificationDraft, NotificationEvent, ParsedNotification, parse_notification,
};
pub use report::{Report, ReportFilter, export_csv, period_label, period_range, shifted_anchor};
pub use repository::Repository;
