use chrono::NaiveDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Income,
    Expense,
    Transfer,
    Adjustment,
}

impl Kind {
    pub const ALL: [Kind; 4] = [
        Self::Income,
        Self::Expense,
        Self::Transfer,
        Self::Adjustment,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
            Self::Transfer => "transfer",
            Self::Adjustment => "adjustment",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryKind {
    Income,
    Expense,
}

impl CategoryKind {
    pub const ALL: [CategoryKind; 2] = [Self::Income, Self::Expense];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Manual,
    Voice,
    Ocr,
    Csv,
    Recurring,
}

impl Source {
    pub const ALL: [Source; 5] = [
        Self::Manual,
        Self::Voice,
        Self::Ocr,
        Self::Csv,
        Self::Recurring,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Voice => "voice",
            Self::Ocr => "ocr",
            Self::Csv => "csv",
            Self::Recurring => "recurring",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|source| source.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecurringUnit {
    Day,
    Week,
    Month,
    Year,
}

impl RecurringUnit {
    pub const ALL: [RecurringUnit; 4] = [Self::Day, Self::Week, Self::Month, Self::Year];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecurringMode {
    Remind,
    Auto,
}

impl RecurringMode {
    pub const ALL: [RecurringMode; 2] = [Self::Remind, Self::Auto];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Remind => "remind",
            Self::Auto => "auto",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Daily,
    Weekly,
    Monthly,
    Custom,
}

impl Period {
    pub const ALL: [Period; 4] = [Self::Daily, Self::Weekly, Self::Monthly, Self::Custom];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Custom => "custom",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|period| period.as_str() == value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wallet {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub opening_balance: i64,
    pub sort_order: i64,
    pub is_default: bool,
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewWallet {
    pub name: String,
    pub icon: String,
    pub color: String,
    pub opening_balance: i64,
    pub sort_order: i64,
    pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: CategoryKind,
    pub icon: String,
    pub color: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCategory {
    pub name: String,
    pub kind: CategoryKind,
    pub icon: String,
    pub color: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub id: i64,
    pub wallet_id: Option<i64>,
    pub category_id: Option<i64>,
    pub kind: Kind,
    pub amount: i64,
    pub to_wallet_id: Option<i64>,
    pub note: String,
    pub occurred_on: NaiveDate,
    pub created_at: String,
    pub source: Source,
    pub recurring_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTransaction {
    pub wallet_id: Option<i64>,
    pub category_id: Option<i64>,
    pub kind: Kind,
    pub amount: i64,
    pub to_wallet_id: Option<i64>,
    pub note: String,
    pub occurred_on: NaiveDate,
    pub source: Source,
    pub recurring_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Budget {
    pub id: i64,
    pub name: String,
    pub amount: i64,
    pub period: Period,
    pub start_on: NaiveDate,
    pub end_on: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewBudget {
    pub name: String,
    pub amount: i64,
    pub period: Period,
    pub start_on: NaiveDate,
    pub end_on: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavingsGoal {
    pub id: i64,
    pub name: String,
    pub target: i64,
    pub target_date: NaiveDate,
    pub color: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSavingsGoal {
    pub name: String,
    pub target: i64,
    pub target_date: NaiveDate,
    pub color: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavingsEntry {
    pub id: i64,
    pub goal_id: i64,
    pub amount: i64,
    pub occurred_on: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recurring {
    pub id: i64,
    pub name: String,
    pub wallet_id: Option<i64>,
    pub category_id: Option<i64>,
    pub kind: Kind,
    pub amount: i64,
    pub to_wallet_id: Option<i64>,
    pub note: String,
    pub every: i64,
    pub unit: RecurringUnit,
    pub next_on: NaiveDate,
    pub end_on: Option<NaiveDate>,
    pub mode: RecurringMode,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRecurring {
    pub name: String,
    pub wallet_id: Option<i64>,
    pub category_id: Option<i64>,
    pub kind: Kind,
    pub amount: i64,
    pub to_wallet_id: Option<i64>,
    pub note: String,
    pub every: i64,
    pub unit: RecurringUnit,
    pub next_on: NaiveDate,
    pub end_on: Option<NaiveDate>,
    pub mode: RecurringMode,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_round_trip() {
        for kind in Kind::ALL {
            assert_eq!(Kind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(Kind::parse("unknown"), None);
    }

    #[test]
    fn enum_round_trips() {
        for source in Source::ALL {
            assert_eq!(Source::parse(source.as_str()), Some(source));
        }
        for unit in RecurringUnit::ALL {
            assert_eq!(RecurringUnit::parse(unit.as_str()), Some(unit));
        }
        for mode in RecurringMode::ALL {
            assert_eq!(RecurringMode::parse(mode.as_str()), Some(mode));
        }
        for period in Period::ALL {
            assert_eq!(Period::parse(period.as_str()), Some(period));
        }
        for kind in CategoryKind::ALL {
            assert_eq!(CategoryKind::parse(kind.as_str()), Some(kind));
        }
    }
}
