slint::include_modules!();

mod data {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};

    use std::fs;
    use std::path::Path;

    use ai::{ChatModel, ReceiptOcr, SpeechToText};
    #[cfg(feature = "llm")]
    fn chat_engine() -> ai::LlamaChatModel {
        ai::LlamaChatModel
    }
    #[cfg(not(feature = "llm"))]
    fn chat_engine() -> ai::MockChatModel {
        ai::MockChatModel
    }
    #[cfg(feature = "ocr")]
    fn receipt_engine() -> ai::PpOcrReceiptOcr {
        ai::PpOcrReceiptOcr
    }
    #[cfg(not(feature = "ocr"))]
    fn receipt_engine() -> ai::MockReceiptOcr {
        ai::MockReceiptOcr
    }
    #[cfg(feature = "stt")]
    fn voice_engine() -> ai::WhisperSpeechToText {
        ai::WhisperSpeechToText
    }
    #[cfg(not(feature = "stt"))]
    fn voice_engine() -> ai::MockSpeechToText {
        ai::MockSpeechToText
    }

    use caturo_core::assistant::build_system_prompt;
    use caturo_core::backup::{export_backup, import_backup};
    use caturo_core::balance::{cashflow, total_balance, wallet_balance};
    use caturo_core::budget::{BudgetStatus, budget_status};
    use caturo_core::calculator::{
        AgeInput, CompoundInput, SmokingInput, SubscriptionInput, age, compound, smoking,
        subscriptions,
    };
    use caturo_core::csv::{CsvPreview, import_csv, preview_csv};
    use caturo_core::money::{format_rupiah, format_rupiah_compact, parse_amount};
    use caturo_core::notification::parse_notification;
    use caturo_core::receipt::parse_receipt;
    use caturo_core::report::{
        build_report, export_csv, period_label, period_range, shifted_anchor,
    };
    use caturo_core::utterance::parse_utterance;
    use caturo_core::wallet_ops::{adjust_wallet_balance, transfer_between_wallets};
    use caturo_core::{
        CategoryKind, Error, Kind, NewBudget, NewCategory, NewRecurring, NewSavingsGoal,
        NewTransaction, NewWallet, Period, RecurringMode, RecurringUnit, ReportFilter, Repository,
        Source,
    };
    use chrono::{Datelike, Local, NaiveDate};
    use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

    use super::{
        AssistantMessage, CalcResult, Choice, IconName, MainWindow, ManageItem, NotifAppChoice,
        NotifDraftRow, ReportCategory, ReportPoint, TxRow,
    };

    const MONTHS: [&str; 12] = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];

    enum PendingScan {
        Image {
            generation: u64,
            path: String,
            dir: String,
        },
        Error {
            generation: u64,
            reason: String,
        },
    }

    #[derive(Clone)]
    pub struct Controller {
        repo: Arc<Mutex<Repository>>,
        files_dir: String,
        pending_csv: Arc<Mutex<Option<String>>>,
        biometric_available: Arc<AtomicBool>,
        voice_running: Arc<AtomicBool>,
        voice_pressed: Arc<AtomicBool>,
        voice_discard: Arc<AtomicBool>,
        voice_press_at: Arc<Mutex<Option<std::time::Instant>>>,
        scan_running: Arc<AtomicBool>,
        scan_generation: Arc<AtomicU64>,
        scan_pending: Arc<Mutex<Option<PendingScan>>>,
        draft_source: Arc<Mutex<Source>>,
        llm_running: Arc<AtomicBool>,
        llm_stop: Arc<AtomicBool>,
        pub(crate) voice_chat_target: Arc<AtomicBool>,
        assistant_model_path: Arc<Mutex<Option<String>>>,
        model_download_running: Arc<AtomicBool>,
        notif_labels: Arc<Mutex<Vec<(String, String)>>>,
        notif_packages: Arc<Mutex<Vec<String>>>,
        notif_access_granted: Arc<AtomicBool>,
        active_notif_draft_id: Arc<Mutex<i64>>,
        daily_reminder_granted: Arc<AtomicBool>,
        daily_reminder_last: Arc<Mutex<String>>,
    }

    impl Controller {
        pub fn new(repo: Repository, files_dir: String) -> Self {
            Self {
                repo: Arc::new(Mutex::new(repo)),
                files_dir,
                pending_csv: Arc::new(Mutex::new(None)),
                biometric_available: Arc::new(AtomicBool::new(false)),
                voice_running: Arc::new(AtomicBool::new(false)),
                voice_pressed: Arc::new(AtomicBool::new(false)),
                voice_discard: Arc::new(AtomicBool::new(false)),
                voice_press_at: Arc::new(Mutex::new(None)),
                scan_running: Arc::new(AtomicBool::new(false)),
                scan_generation: Arc::new(AtomicU64::new(0)),
                scan_pending: Arc::new(Mutex::new(None)),
                draft_source: Arc::new(Mutex::new(Source::Manual)),
                llm_running: Arc::new(AtomicBool::new(false)),
                llm_stop: Arc::new(AtomicBool::new(false)),
                voice_chat_target: Arc::new(AtomicBool::new(false)),
                assistant_model_path: Arc::new(Mutex::new(None)),
                model_download_running: Arc::new(AtomicBool::new(false)),
                notif_labels: Arc::new(Mutex::new(Vec::new())),
                notif_packages: Arc::new(Mutex::new(Vec::new())),
                notif_access_granted: Arc::new(AtomicBool::new(false)),
                active_notif_draft_id: Arc::new(Mutex::new(0)),
                daily_reminder_granted: Arc::new(AtomicBool::new(false)),
                daily_reminder_last: Arc::new(Mutex::new(String::new())),
            }
        }

        pub fn set_biometric_available(&self, available: bool) {
            self.biometric_available.store(available, Ordering::Relaxed);
        }

        pub fn today() -> NaiveDate {
            Local::now().date_naive()
        }

        fn when_text(date: NaiveDate, today: NaiveDate) -> String {
            if date == today {
                "Hari ini".into()
            } else if date == today.pred_opt().unwrap_or(today) {
                "Kemarin".into()
            } else {
                format!(
                    "{} {} {}",
                    date.day(),
                    MONTHS[(date.month() - 1) as usize],
                    date.year()
                )
            }
        }

        fn icon_for(kind: Kind, category: &str) -> IconName {
            if kind == Kind::Income {
                return IconName::Chart;
            }
            if category.contains("Transportasi") {
                IconName::Transfer
            } else if category.contains("Tagihan") {
                IconName::File
            } else if category.contains("Lain") {
                IconName::Sliders
            } else {
                IconName::Card
            }
        }

        fn rows(repo: &Repository, today: NaiveDate) -> Result<(Vec<TxRow>, Vec<TxRow>), Error> {
            let mut categories = std::collections::HashMap::new();
            for category in repo.list_categories(None)? {
                categories.insert(category.id, category.name);
            }
            let mut all = Vec::new();
            for tx in repo.list_transactions()? {
                let category = tx
                    .category_id
                    .and_then(|id| categories.get(&id))
                    .cloned()
                    .unwrap_or_default();
                let name = if tx.note.trim().is_empty() {
                    if category.is_empty() {
                        "Transaksi".to_string()
                    } else {
                        category.clone()
                    }
                } else {
                    tx.note.trim().to_string()
                };
                let detail = if category.is_empty() {
                    Self::when_text(tx.occurred_on, today)
                } else {
                    format!("{} · {}", category, Self::when_text(tx.occurred_on, today))
                };
                let income = tx.kind == Kind::Income;
                let sign = if income {
                    "+"
                } else if tx.kind == Kind::Expense {
                    "-"
                } else {
                    ""
                };
                all.push(TxRow {
                    id: tx.id as i32,
                    name: SharedString::from(name),
                    detail: SharedString::from(detail),
                    amount: SharedString::from(format!(
                        "{}{}",
                        sign,
                        format_rupiah_compact(tx.amount.abs())
                    )),
                    income,
                    icon: Self::icon_for(tx.kind, &category),
                });
            }
            all.reverse();
            let recent = all.iter().take(4).cloned().collect();
            Ok((recent, all))
        }

        fn choices(repo: &Repository) -> Result<(Vec<Choice>, Vec<Choice>), Error> {
            let categories = repo
                .list_categories(None)?
                .into_iter()
                .map(|category| Choice {
                    id: category.id as i32,
                    name: SharedString::from(category.name),
                    detail: SharedString::from(if category.kind == CategoryKind::Income {
                        "Pemasukan"
                    } else {
                        "Pengeluaran"
                    }),
                })
                .collect();
            let wallets = repo
                .list_wallets()?
                .into_iter()
                .filter(|wallet| !wallet.archived)
                .map(|wallet| Choice {
                    id: wallet.id as i32,
                    name: SharedString::from(wallet.name),
                    detail: SharedString::from(format_rupiah(
                        wallet_balance(repo, wallet.id).unwrap_or(0),
                    )),
                })
                .collect();
            Ok((categories, wallets))
        }

        fn report_period(index: i32) -> Period {
            match index {
                0 => Period::Daily,
                1 => Period::Weekly,
                2 => Period::Monthly,
                _ => Period::Custom,
            }
        }

        fn report_date(window: &MainWindow, target: i32) -> NaiveDate {
            let (day, month, year) = if target == 1 {
                (
                    window.get_report_from_day(),
                    window.get_report_from_month(),
                    window.get_report_from_year(),
                )
            } else {
                (
                    window.get_report_to_day(),
                    window.get_report_to_month(),
                    window.get_report_to_year(),
                )
            };
            match (
                day.parse::<u32>(),
                month.parse::<u32>(),
                year.parse::<i32>(),
            ) {
                (Ok(day), Ok(month), Ok(year)) => {
                    NaiveDate::from_ymd_opt(year, month, day).unwrap_or_else(Self::today)
                }
                _ => Self::today(),
            }
        }

        pub fn set_report_date(window: &MainWindow, target: i32, date: NaiveDate) {
            let day: SharedString = format!("{:02}", date.day()).into();
            let month: SharedString = format!("{:02}", date.month()).into();
            let year: SharedString = date.year().to_string().into();
            if target == 1 {
                window.set_report_from_day(day);
                window.set_report_from_month(month);
                window.set_report_from_year(year);
            } else {
                window.set_report_to_day(day);
                window.set_report_to_month(month);
                window.set_report_to_year(year);
            }
        }

        fn report_filter(&self, window: &MainWindow) -> ReportFilter {
            let period = Self::report_period(window.get_report_period());
            let anchor = Self::report_date(window, 2);
            let from = Self::report_date(window, 1);
            let (range_from, range_to) = period_range(period, anchor, from, anchor);
            let wallet_id = window.get_report_wallet_id();
            let income_category_id = window.get_report_income_category_id();
            let expense_category_id = window.get_report_expense_category_id();
            let optional_id = |id: i32| if id < 0 { None } else { Some(id as i64) };
            ReportFilter {
                period,
                from: range_from,
                to: range_to,
                wallet_id: optional_id(wallet_id),
                income_category_id: optional_id(income_category_id),
                expense_category_id: optional_id(expense_category_id),
            }
        }

        fn short_amount(value: i64) -> String {
            if value >= 1_000_000 {
                format!("{}jt", value / 1_000_000)
            } else if value >= 1_000 {
                format!("{}rb", value / 1_000)
            } else {
                value.to_string()
            }
        }

        pub fn refresh_report(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let filter = self.report_filter(window);
            let report = build_report(&repo, &filter).unwrap_or_default();
            let mut wallet_choices = vec![Choice {
                id: -1,
                name: SharedString::from("Semua"),
                detail: SharedString::new(),
            }];
            if let Ok(wallets) = repo.list_wallets() {
                for wallet in wallets.into_iter().filter(|wallet| !wallet.archived) {
                    wallet_choices.push(Choice {
                        id: wallet.id as i32,
                        name: SharedString::from(wallet.name),
                        detail: SharedString::new(),
                    });
                }
            }
            let mut income_choices = vec![Choice {
                id: -1,
                name: SharedString::from("Semua"),
                detail: SharedString::new(),
            }];
            let mut expense_choices = vec![Choice {
                id: -1,
                name: SharedString::from("Semua"),
                detail: SharedString::new(),
            }];
            if let Ok(categories) = repo.list_categories(None) {
                for category in categories {
                    let choice = Choice {
                        id: category.id as i32,
                        name: SharedString::from(category.name),
                        detail: SharedString::new(),
                    };
                    if category.kind == CategoryKind::Income {
                        income_choices.push(choice);
                    } else {
                        expense_choices.push(choice);
                    }
                }
            }
            drop(repo);

            Self::set_report_date(window, 1, filter.from);
            Self::set_report_date(window, 2, filter.to);
            window
                .set_report_date_label(period_label(filter.period, filter.from, filter.to).into());
            window.set_report_income_text(format!("+{}", format_rupiah(report.income)).into());
            window.set_report_expense_text(format!("-{}", format_rupiah(report.expense)).into());
            window.set_report_net_text(format_rupiah(report.net).into());
            window.set_report_category_total(format_rupiah(report.expense).into());
            window.set_report_income_category_total(format_rupiah(report.income).into());

            let max_flow = report
                .flow
                .iter()
                .map(|point| point.income.max(point.expense))
                .max()
                .unwrap_or(0)
                .max(1);
            let points: Vec<ReportPoint> = report
                .flow
                .iter()
                .map(|point| ReportPoint {
                    label: SharedString::from(point.label.clone()),
                    income_ratio: point.income as f32 / max_flow as f32,
                    expense_ratio: point.expense as f32 / max_flow as f32,
                })
                .collect();
            window.set_report_flow_top(Self::short_amount(max_flow).into());
            window.set_report_flow_middle(Self::short_amount(max_flow / 2).into());

            let max_category = report
                .categories
                .iter()
                .map(|category| category.amount)
                .max()
                .unwrap_or(0)
                .max(1);
            let categories: Vec<ReportCategory> = report
                .categories
                .iter()
                .map(|category| ReportCategory {
                    name: SharedString::from(category.name.clone()),
                    amount: SharedString::from(format_rupiah(category.amount)),
                    ratio: category.amount as f32 / max_category as f32,
                })
                .collect();

            let max_income_category = report
                .income_categories
                .iter()
                .map(|category| category.amount)
                .max()
                .unwrap_or(0)
                .max(1);
            let income_bars: Vec<ReportCategory> = report
                .income_categories
                .iter()
                .map(|category| ReportCategory {
                    name: SharedString::from(category.name.clone()),
                    amount: SharedString::from(format_rupiah(category.amount)),
                    ratio: category.amount as f32 / max_income_category as f32,
                })
                .collect();

            let selected_wallet = window.get_report_wallet_id();
            let wallet_label = wallet_choices
                .iter()
                .find(|choice| choice.id == selected_wallet)
                .map(|choice| choice.name.clone())
                .unwrap_or_else(|| SharedString::from("Semua"));
            let selected_income_category = window.get_report_income_category_id();
            let income_category_label = income_choices
                .iter()
                .find(|choice| choice.id == selected_income_category)
                .map(|choice| choice.name.clone())
                .unwrap_or_else(|| SharedString::from("Semua"));
            let selected_expense_category = window.get_report_expense_category_id();
            let expense_category_label = expense_choices
                .iter()
                .find(|choice| choice.id == selected_expense_category)
                .map(|choice| choice.name.clone())
                .unwrap_or_else(|| SharedString::from("Semua"));

            window.set_report_wallet_label(wallet_label);
            window.set_report_income_category_label(income_category_label);
            window.set_report_expense_category_label(expense_category_label);
            window.set_report_empty(report.count == 0);
            window.set_report_wallets(ModelRc::new(VecModel::from(wallet_choices)));
            window.set_report_income_categories(ModelRc::new(VecModel::from(income_choices)));
            window.set_report_expense_categories(ModelRc::new(VecModel::from(expense_choices)));
            window.set_report_flow_points(ModelRc::new(VecModel::from(points)));
            window.set_report_categories(ModelRc::new(VecModel::from(categories)));
            window.set_report_income_bars(ModelRc::new(VecModel::from(income_bars)));
        }

        pub fn set_report_period(&self, window: &MainWindow, index: i32) {
            window.set_report_period(index);
            self.refresh_report(window);
        }

        pub fn select_report_wallet(&self, window: &MainWindow, id: i32) {
            window.set_report_wallet_id(id);
            self.refresh_report(window);
        }

        pub fn open_report_filter(&self, window: &MainWindow, kind: i32) {
            let (choices, selected, title, icon) = match kind {
                0 => (
                    window.get_report_wallets(),
                    window.get_report_wallet_id(),
                    "Pilih Dompet",
                    IconName::Wallet,
                ),
                1 => (
                    window.get_report_income_categories(),
                    window.get_report_income_category_id(),
                    "Pilih Kategori Pemasukan",
                    IconName::Chart,
                ),
                _ => (
                    window.get_report_expense_categories(),
                    window.get_report_expense_category_id(),
                    "Pilih Kategori Pengeluaran",
                    IconName::File,
                ),
            };
            window.set_report_filter_kind(kind);
            window.set_report_filter_choices(choices);
            window.set_report_filter_selected(selected);
            window.set_report_filter_title(title.into());
            window.set_report_filter_icon(icon);
            window.set_report_filter_sheet_open(true);
        }

        pub fn select_report_filter(&self, window: &MainWindow, id: i32) {
            match window.get_report_filter_kind() {
                0 => self.select_report_wallet(window, id),
                1 => {
                    window.set_report_income_category_id(id);
                    self.refresh_report(window);
                }
                _ => {
                    window.set_report_expense_category_id(id);
                    self.refresh_report(window);
                }
            }
        }

        pub fn report_shift(&self, window: &MainWindow, delta: i32) {
            let period = Self::report_period(window.get_report_period());
            let anchor = Self::report_date(window, 2);
            let from = Self::report_date(window, 1);
            Self::set_report_date(window, 2, shifted_anchor(period, anchor, delta));
            if period == Period::Custom {
                Self::set_report_date(window, 1, shifted_anchor(period, from, delta));
            }
            self.refresh_report(window);
        }

        pub fn pick_report_date(&self, window: &MainWindow, target: i32) {
            window.set_report_date_target(target);
            let date = Self::report_date(window, target);
            self.render_calendar(window, date.year(), date.month());
            window.set_date_sheet_open(true);
        }

        pub fn export_report_csv(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            let filter = self.report_filter(window);
            let Ok(repo) = self.repo.lock() else {
                notice(window, "Gagal membuka data");
                return;
            };
            let result = export_csv(&repo, &filter);
            drop(repo);
            match result {
                Ok(text) => {
                    let path = Path::new(&self.files_dir).join("laporan.csv");
                    match fs::write(&path, text) {
                        Ok(()) => notice(window, "Laporan CSV tersimpan"),
                        Err(_) => notice(window, "Gagal menyimpan CSV"),
                    }
                }
                Err(error) => notice(window, &format!("Gagal menyimpan CSV: {error}")),
            }
        }

        pub fn share_report_text(&self, window: &MainWindow) -> String {
            let filter = self.report_filter(window);
            let Ok(repo) = self.repo.lock() else {
                return "Laporan Keuangan Caturo".to_string();
            };
            let report = build_report(&repo, &filter).unwrap_or_default();
            drop(repo);
            let mut text = format!(
                "Laporan Keuangan Caturo\n{}\nPemasukan: {}\nPengeluaran: {}\nLaba Bersih: {}\n",
                period_label(filter.period, filter.from, filter.to),
                format_rupiah(report.income),
                format_rupiah(report.expense),
                format_rupiah(report.net),
            );
            if !report.income_categories.is_empty() {
                text.push_str("Pemasukan per kategori:\n");
                for category in report.income_categories {
                    text.push_str(&format!(
                        "{}: {}\n",
                        category.name,
                        format_rupiah(category.amount)
                    ));
                }
            }
            if !report.categories.is_empty() {
                text.push_str("Pengeluaran per kategori:\n");
                for category in report.categories {
                    text.push_str(&format!(
                        "{}: {}\n",
                        category.name,
                        format_rupiah(category.amount)
                    ));
                }
            }
            text
        }

        pub fn refresh(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let today = Self::today();
            let (recent, all) = Self::rows(&repo, today).unwrap_or_default();
            let (categories, wallets) = Self::choices(&repo).unwrap_or_default();
            let balance = total_balance(&repo).unwrap_or(0);
            let flow = cashflow(
                &repo,
                Some(NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today)),
                Some(today),
            )
            .unwrap_or_default();
            let default_wallet = repo.list_wallets().ok().and_then(|list| {
                list.iter()
                    .find(|wallet| wallet.is_default && !wallet.archived)
                    .cloned()
                    .or_else(|| list.into_iter().find(|wallet| !wallet.archived))
            });
            let (wallet_name, wallet_amount) = match &default_wallet {
                Some(wallet) => (
                    wallet.name.clone(),
                    wallet_balance(&repo, wallet.id).unwrap_or(0),
                ),
                None => ("Tanpa dompet".to_string(), 0),
            };

            let balance_text = format_rupiah_compact(balance);
            let income_text = format!("+{}", format_rupiah_compact(flow.income));
            let expense_text = format!("-{}", format_rupiah_compact(flow.expense));
            let wallet_text = format_rupiah_compact(wallet_amount);
            let font_scale = [&balance_text, &income_text, &expense_text, &wallet_text]
                .iter()
                .map(|value| amount_font_scale(value))
                .fold(1.0, f32::min);
            window.set_home_amount_scale(font_scale);
            window.set_balance_text(balance_text.into());
            window.set_balance_subtitle(
                format!(
                    "Seluruh dompet • {} {}",
                    MONTHS[(today.month() - 1) as usize],
                    today.year()
                )
                .into(),
            );
            window.set_income_text(income_text.into());
            window.set_expense_text(expense_text.into());
            window.set_wallet_name(wallet_name.into());
            window.set_wallet_balance(wallet_text.into());
            window.set_has_transactions(!all.is_empty());
            window.set_recent_transactions(ModelRc::new(VecModel::from(recent)));
            window.set_all_transactions(ModelRc::new(VecModel::from(all)));
            window.set_categories(ModelRc::new(VecModel::from(categories)));
            window.set_wallets(ModelRc::new(VecModel::from(wallets)));
            drop(repo);
            self.refresh_report(window);
        }

        pub fn load_categories(&self, window: &MainWindow, income: bool) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let kind = if income {
                CategoryKind::Income
            } else {
                CategoryKind::Expense
            };
            let mut choices = Vec::new();
            if let Ok(list) = repo.list_categories(Some(kind)) {
                for category in list {
                    choices.push(Choice {
                        id: category.id as i32,
                        name: SharedString::from(category.name),
                        detail: SharedString::new(),
                    });
                }
            }
            drop(repo);
            window.set_categories(ModelRc::new(VecModel::from(choices)));
            window.set_form_category_id(-1);
            window.set_form_category_label("Pilih kategori".into());
        }

        fn load_wallets(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut choices = Vec::new();
            if let Ok(list) = repo.list_wallets() {
                for wallet in list.into_iter().filter(|wallet| !wallet.archived) {
                    choices.push(Choice {
                        id: wallet.id as i32,
                        name: SharedString::from(wallet.name),
                        detail: SharedString::from("Utama"),
                    });
                }
            }
            let selected = choices.first().cloned();
            drop(repo);
            if let Some(wallet) = selected {
                window.set_form_wallet_id(wallet.id);
                window.set_form_wallet_label(wallet.name);
                window.set_form_wallet_detail("Utama".into());
            } else {
                window.set_form_wallet_id(-1);
                window.set_form_wallet_label("Tanpa dompet".into());
                window.set_form_wallet_detail("Tanpa dompet".into());
            }
            window.set_wallets(ModelRc::new(VecModel::from(choices)));
        }

        pub fn set_today(window: &MainWindow) {
            let today = Self::today();
            window.set_form_day(format!("{:02}", today.day()).into());
            window.set_form_month(format!("{:02}", today.month()).into());
            window.set_form_year(today.year().to_string().into());
        }

        fn form_year_month(window: &MainWindow) -> (i32, u32) {
            let today = Self::today();
            let year = window
                .get_form_year()
                .parse::<i32>()
                .unwrap_or_else(|_| today.year());
            let month = window
                .get_form_month()
                .parse::<u32>()
                .unwrap_or_else(|_| today.month());
            (year, month)
        }

        fn render_calendar(&self, window: &MainWindow, year: i32, month: u32) {
            let today = Self::today();
            let in_current_month = year == today.year() && month == today.month();
            let target = window.get_report_date_target();
            let selected_day = if target == 1 || target == 2 {
                let date = Self::report_date(window, target);
                if date.year() == year && date.month() == month {
                    date.day() as i32
                } else {
                    0
                }
            } else {
                let (form_year, form_month) = Self::form_year_month(window);
                if year == form_year && month == form_month {
                    window.get_form_day().parse::<i32>().unwrap_or(0)
                } else {
                    0
                }
            };
            window.set_calendar_year(year);
            window.set_calendar_month(month as i32);
            window.set_calendar_title(month_label(year, month).into());
            window.set_calendar_selected_day(selected_day);
            window.set_calendar_today_day(if in_current_month {
                today.day() as i32
            } else {
                0
            });
            window.set_calendar_cells(ModelRc::new(VecModel::from(calendar_cells(year, month))));
        }

        pub fn open_date_picker(&self, window: &MainWindow) {
            window.set_report_date_target(0);
            let (year, month) = Self::form_year_month(window);
            self.render_calendar(window, year, month);
            window.set_date_sheet_open(true);
        }

        pub fn shift_calendar(&self, window: &MainWindow, delta: i32) {
            let total = window.get_calendar_year() * 12 + (window.get_calendar_month() - 1) + delta;
            self.render_calendar(
                window,
                total.div_euclid(12),
                total.rem_euclid(12) as u32 + 1,
            );
        }

        pub fn pick_calendar_day(&self, window: &MainWindow, day: i32) {
            let year = window.get_calendar_year();
            let month = window.get_calendar_month();
            let target = window.get_report_date_target();
            if target == 1 || target == 2 {
                let date = NaiveDate::from_ymd_opt(year, month as u32, day as u32)
                    .unwrap_or_else(Self::today);
                Self::set_report_date(window, target, date);
                window.set_report_date_target(0);
                window.set_date_sheet_open(false);
                self.refresh_report(window);
                return;
            }
            window.set_form_day(format!("{:02}", day).into());
            window.set_form_month(format!("{:02}", month).into());
            window.set_form_year(year.to_string().into());
            window.set_date_sheet_open(false);
        }

        pub fn close_form_modes(&self, window: &MainWindow) {
            self.scan_generation.fetch_add(1, Ordering::SeqCst);
            *self.scan_pending.lock().expect("scan pending lock") = None;
            window.set_scan_active(false);
            window.set_scan_busy(false);
            window.set_scan_done(false);
            window.set_scan_status("".into());
            window.set_scan_failed(false);
            self.voice_reset(window);
        }

        pub fn open_form(&self, window: &MainWindow) {
            *self.draft_source.lock().expect("draft source lock") = Source::Manual;
            self.clear_active_notification_draft();
            self.close_form_modes(window);
            window.set_form_editing(false);
            window.set_form_edit_id(0);
            window.set_today_pressed(false);
            window.set_form_is_income(false);
            set_amount(window, "0");
            window.set_form_note("".into());
            Self::set_today(window);
            self.load_categories(window, false);
            self.load_wallets(window);
            window.set_form_open(true);
        }

        pub fn open_voice(&self, window: &MainWindow) {
            self.open_form(window);
            window.set_voice_stage(0);
            window.set_voice_status("".into());
            window.set_voice_detail("".into());
            window.set_voice_transcript("".into());
            window.set_voice_listening(false);
            window.set_voice_busy(false);
        }

        pub fn should_discard_hold(ms: u128) -> bool {
            ms < 400
        }

        pub fn voice_begin_press(&self) -> bool {
            if self.voice_running.load(Ordering::SeqCst)
                || self.voice_pressed.swap(true, Ordering::SeqCst)
            {
                return false;
            }
            self.voice_discard.store(false, Ordering::SeqCst);
            *self.voice_press_at.lock().expect("press time lock") = Some(std::time::Instant::now());
            true
        }

        pub fn voice_is_pressed(&self) -> bool {
            self.voice_pressed.load(Ordering::SeqCst)
        }

        pub fn voice_hold_ms(&self) -> u128 {
            let started = self.voice_press_at.lock().expect("press time lock").take();
            started.map(|time| time.elapsed().as_millis()).unwrap_or(0)
        }

        pub fn voice_cancel_press(&self) {
            self.voice_end_press(true);
        }

        pub fn voice_end_press(&self, discard: bool) {
            self.voice_pressed.store(false, Ordering::SeqCst);
            self.voice_discard.store(discard, Ordering::SeqCst);
            *self.voice_press_at.lock().expect("press time lock") = None;
        }

        pub fn voice_take_discard(&self) -> bool {
            self.voice_discard.swap(false, Ordering::SeqCst)
        }

        pub fn voice_reset(&self, window: &MainWindow) {
            self.voice_pressed.store(false, Ordering::SeqCst);
            self.voice_discard.store(true, Ordering::SeqCst);
            *self.voice_press_at.lock().expect("press time lock") = None;
            window.set_voice_listening(false);
            window.set_voice_busy(false);
            window.set_voice_stage(0);
            window.set_voice_status("".into());
            window.set_voice_detail("".into());
            window.set_voice_hint_index(0);
        }

        pub fn begin_listening(&self, window: &MainWindow) {
            if self.voice_running.load(Ordering::SeqCst) {
                return;
            }
            window.set_voice_listening(true);
            window.set_voice_busy(false);
            window.set_voice_stage(1);
            window.set_voice_status("Mendengarkan...".into());
            window.set_voice_detail("Lepaskan tombol mikrofon untuk selesai.".into());
        }

        pub fn voice_permission(&self, window: &MainWindow, granted: bool) {
            if granted {
                window.set_voice_stage(0);
                window.set_voice_status("".into());
                window.set_voice_detail("".into());
                return;
            }
            window.set_voice_listening(false);
            window.set_voice_busy(false);
            window.set_voice_stage(3);
            window.set_voice_status("Izin mikrofon ditolak".into());
            window.set_voice_detail(
                "Aktifkan izin mikrofon di Pengaturan Android, lalu coba lagi. Atau isi transaksi secara manual."
                    .into(),
            );
        }

        pub fn voice_failure(&self, window: &MainWindow, status: &str, detail: &str) {
            window.set_voice_listening(false);
            window.set_voice_busy(false);
            window.set_voice_stage(4);
            window.set_voice_status(status.into());
            window.set_voice_detail(safe_model_detail(detail).into());
        }

        pub fn voice_draft_fields(text: &str) -> (bool, String, String, String) {
            let draft = parse_utterance(text);
            let raw = draft
                .amount
                .map(|value| value.to_string())
                .unwrap_or_else(|| "0".to_string());
            (
                draft.kind == Kind::Income,
                format_amount_input(&raw),
                draft.category,
                draft.note,
            )
        }

        pub fn apply_voice_draft(
            &self,
            window: &MainWindow,
            text: &str,
            notice: fn(&MainWindow, &str),
        ) {
            let (income, amount, category, note) = Self::voice_draft_fields(text);
            window.set_form_is_income(income);
            self.load_categories(window, income);
            let mut category_id = -1;
            for choice in window.get_categories().iter() {
                if choice.name == SharedString::from(category.as_str()) {
                    category_id = choice.id;
                    break;
                }
            }
            window.set_form_category_id(category_id);
            window.set_form_category_label(
                if category_id >= 0 {
                    category.as_str()
                } else {
                    "Pilih kategori"
                }
                .into(),
            );
            set_amount(window, &amount);
            window.set_form_note(note.into());
            Self::set_today(window);
            window.set_voice_transcript(text.into());
            window.set_voice_busy(false);
            window.set_voice_listening(false);
            window.set_voice_stage(0);
            window.set_form_open(true);
            if text.trim().is_empty() {
                notice(window, "Ucapan kosong. Isi transaksi secara manual.");
            } else if amount == "0" {
                notice(
                    window,
                    &format!("Ucapan dikenali: {text}. Nominal belum terbaca — lengkapi manual."),
                );
            } else {
                notice(window, &format!("Ucapan dikenali: {text}"));
            }
        }

        pub fn transcribe_voice(
            &self,
            window: &MainWindow,
            wav_path: String,
            files_dir: String,
            notice: fn(&MainWindow, &str),
        ) {
            if self.voice_running.swap(true, Ordering::SeqCst) {
                return;
            }
            let for_chat = self.voice_chat_target.swap(false, Ordering::SeqCst);
            window.set_voice_listening(false);
            window.set_voice_busy(true);
            if for_chat {
                window.set_assistant_voice_holding(false);
                window.set_voice_stage(0);
                window.set_voice_status("".into());
                window.set_voice_detail("".into());
                show_notice(window, "Memproses suara...");
            } else {
                window.set_voice_stage(2);
                window.set_voice_status("Memproses suara...".into());
                window.set_voice_detail("Mohon tunggu, ucapan sedang dikenali.".into());
            }
            let model_dir = format!("{files_dir}/stt/model");
            let controller = self.clone();
            let weak = window.as_weak();
            std::thread::spawn(move || {
                let engine = voice_engine();
                let result = engine.transcribe(&wav_path, &model_dir, "");
                let _ = slint::invoke_from_event_loop(move || {
                    controller.voice_running.store(false, Ordering::SeqCst);
                    if let Some(window) = weak.upgrade() {
                        match result {
                            Ok(transcription) => {
                                if for_chat {
                                    controller.apply_chat_voice(
                                        &window,
                                        &transcription.text,
                                        notice,
                                    );
                                } else {
                                    controller.apply_voice_draft(
                                        &window,
                                        &transcription.text,
                                        notice,
                                    );
                                }
                            }
                            Err(error) => {
                                if for_chat {
                                    window.set_assistant_voice_holding(false);
                                    show_notice(
                                        &window,
                                        "Gagal mengenali suara. Unduh ulang Model Suara atau coba lagi.",
                                    );
                                } else {
                                    controller.voice_failure(
                                        &window,
                                        "Gagal mengenali suara",
                                        &error,
                                    );
                                }
                            }
                        }
                    }
                });
            });
        }

        pub fn is_llm_running(&self) -> bool {
            self.llm_running.load(Ordering::SeqCst)
        }

        fn valid_gguf(path: &str) -> bool {
            let Ok(mut file) = fs::File::open(path) else {
                return false;
            };
            use std::io::Read;
            let mut magic = [0_u8; 4];
            if file.read_exact(&mut magic).is_err() {
                return false;
            }
            &magic == b"GGUF"
        }

        pub fn refresh_assistant_model(&self, window: &MainWindow, available_bytes: i64) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let stored = repo.get_setting("assistant_model_path").ok().flatten();
            drop(repo);

            let mut path = stored.filter(|p| Self::valid_gguf(p));
            if path.is_none() {
                let dir = Path::new(&self.files_dir).join("models");
                let mut found = Vec::new();
                if let Ok(entries) = fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let candidate = entry.path();
                        if candidate.extension().and_then(|e| e.to_str()) == Some("gguf") {
                            if let Some(text) = candidate.to_str() {
                                if Self::valid_gguf(text) {
                                    found.push(text.to_string());
                                }
                            }
                        }
                    }
                }
                found.sort();
                path = found.into_iter().next();
            }

            let ready = path.is_some();
            *self.assistant_model_path.lock().expect("model path lock") = path.clone();
            if let Ok(repo) = self.repo.lock() {
                let _ = repo.set_setting("assistant_model_path", path.as_deref().unwrap_or(""));
            }
            let status = match &path {
                Some(_) => "Tersimpan di perangkat".to_string(),
                None => "Belum ada model".to_string(),
            };
            let size_mb = path
                .as_deref()
                .and_then(|text| fs::metadata(text).ok())
                .map(|meta| meta.len() / (1024 * 1024));
            let detail = match size_mb {
                Some(mb) => format!("Model terverifikasi · {mb} MB · tersimpan di perangkat"),
                None => "Unduh Model Asisten untuk mengaktifkan asisten offline.".to_string(),
            };
            window.set_assistant_model_ready(ready);
            window.set_assistant_model_status(status.into());
            window.set_assistant_model_detail(detail.into());
            window.set_assistant_free_space(
                format!("Ruang kosong: {} MB", available_bytes / (1024 * 1024)).into(),
            );
        }

        pub fn ocr_models_ready(&self) -> bool {
            let dir = Path::new(&self.files_dir).join("ocr");
            ["det.onnx", "rec.onnx", "rec_dict.txt", "libonnxruntime.so"]
                .iter()
                .all(|name| {
                    dir.join(name)
                        .metadata()
                        .map(|meta| meta.is_file() && meta.len() > 0)
                        .unwrap_or(false)
                })
        }

        pub fn stt_model_ready(&self) -> bool {
            let dir = Path::new(&self.files_dir).join("stt/model");
            fs::read_dir(dir)
                .map(|entries| {
                    entries.flatten().any(|entry| {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        name.starts_with("ggml-")
                            && name.ends_with(".bin")
                            && entry
                                .path()
                                .metadata()
                                .map(|meta| meta.is_file() && meta.len() > 0)
                                .unwrap_or(false)
                    })
                })
                .unwrap_or(false)
        }

        pub fn refresh_model_statuses(&self, window: &MainWindow, available_bytes: i64) {
            self.refresh_assistant_model(window, available_bytes);
            window.set_ocr_model_ready(self.ocr_models_ready());
            window.set_stt_model_ready(self.stt_model_ready());
        }

        pub fn begin_model_download(
            &self,
            window: &MainWindow,
            kind: i32,
            notice: fn(&MainWindow, &str),
        ) -> bool {
            if self.model_download_running.swap(true, Ordering::SeqCst) {
                notice(window, "Unduh model sedang berjalan");
                return false;
            }
            window.set_model_download_failed(false);
            match kind {
                0 => {
                    window.set_llm_download_percent(0);
                    window.set_assistant_model_status("Mengunduh Model Asisten… 0%".into());
                }
                1 => window.set_ocr_download_percent(0),
                2 => window.set_stt_download_percent(0),
                _ => {
                    self.model_download_running.store(false, Ordering::SeqCst);
                    return false;
                }
            }
            true
        }

        pub fn model_download_progress(&self, window: &MainWindow, kind: i32, percent: i32) {
            let clamped = percent.clamp(0, 100);
            match kind {
                0 => {
                    window.set_llm_download_percent(clamped);
                    window.set_assistant_model_status(
                        format!("Mengunduh Model Asisten… {clamped}%").into(),
                    );
                }
                1 => window.set_ocr_download_percent(clamped),
                2 => window.set_stt_download_percent(clamped),
                _ => {}
            }
        }

        pub fn model_download_finished(
            &self,
            window: &MainWindow,
            kind: i32,
            ok: bool,
            message: &str,
            available_bytes: i64,
            notice: fn(&MainWindow, &str),
        ) {
            match kind {
                0 => window.set_llm_download_percent(-1),
                1 => window.set_ocr_download_percent(-1),
                2 => window.set_stt_download_percent(-1),
                _ => {}
            }
            self.model_download_running.store(false, Ordering::SeqCst);
            window.set_model_download_failed(!ok);
            self.refresh_model_statuses(window, available_bytes);
            if ok {
                let text = match kind {
                    0 => "Model Asisten siap digunakan",
                    1 => "Model OCR siap digunakan",
                    2 => "Model Suara siap digunakan",
                    _ => "Model siap digunakan",
                };
                notice(window, text);
            } else {
                notice(
                    window,
                    &format!("Gagal mengunduh model: {}", safe_model_detail(message)),
                );
            }
        }

        pub fn apply_chat_voice(
            &self,
            window: &MainWindow,
            text: &str,
            notice: fn(&MainWindow, &str),
        ) {
            window.set_assistant_voice_holding(false);
            let clean = text.trim();
            if clean.is_empty() {
                notice(window, "Ucapan kosong. Coba lagi.");
                return;
            }
            window.set_assistant_input(clean.into());
            notice(window, "Ucapan tersalin ke kolom chat");
        }

        pub fn send_assistant(
            &self,
            window: &MainWindow,
            text: &str,
            notice: fn(&MainWindow, &str),
        ) {
            let question = text.trim().to_string();
            if question.is_empty()
                || window.get_assistant_busy()
                || self.llm_running.load(Ordering::SeqCst)
            {
                return;
            }
            if self.voice_running.load(Ordering::SeqCst) || self.scan_running.load(Ordering::SeqCst)
            {
                notice(window, "Selesaikan proses lain terlebih dahulu");
                return;
            }
            let model_path = self
                .assistant_model_path
                .lock()
                .expect("model path lock")
                .clone();
            let Some(model_path) = model_path.filter(|path| Self::valid_gguf(path)) else {
                window.set_active_tab(1);
                notice(window, "Unduh Model Asisten terlebih dahulu");
                return;
            };
            let system_prompt = {
                let Ok(repo) = self.repo.lock() else {
                    return;
                };
                match build_system_prompt(&repo, Self::today()) {
                    Ok(prompt) => prompt,
                    Err(_) => {
                        notice(window, "Ringkasan keuangan tidak dibaca");
                        return;
                    }
                }
            };
            #[cfg(debug_assertions)]
            eprintln!("CATURO_ASSISTANT_CONTEXT:\n{system_prompt}");

            let model = window.get_assistant_messages();
            let Some(messages) = model.as_any().downcast_ref::<VecModel<AssistantMessage>>() else {
                return;
            };
            messages.push(AssistantMessage {
                sender: 1,
                tone: 0,
                text: question.clone().into(),
            });
            let answer_index = messages.row_count();
            messages.push(AssistantMessage {
                sender: 0,
                tone: 0,
                text: "".into(),
            });
            window.set_assistant_input("".into());
            window.set_assistant_busy(true);
            window.set_assistant_scroll_tick(window.get_assistant_scroll_tick() + 1);

            self.llm_stop.store(false, Ordering::SeqCst);
            if self.llm_running.swap(true, Ordering::SeqCst) {
                window.set_assistant_busy(false);
                return;
            }
            let stop = self.llm_stop.clone();
            let running = self.llm_running.clone();
            let weak = window.as_weak();
            std::thread::spawn(move || {
                let result = chat_engine().answer_once(
                    &model_path,
                    &system_prompt,
                    &question,
                    192,
                    &stop,
                    &|token| {
                        let weak = weak.clone();
                        let owned = token.to_string();
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(window) = weak.upgrade() {
                                append_assistant_token(&window, answer_index, &owned);
                            }
                        });
                    },
                );
                let _ = slint::invoke_from_event_loop(move || {
                    running.store(false, Ordering::SeqCst);
                    if let Some(window) = weak.upgrade() {
                        finish_assistant_answer(&window, answer_index, result.map(|_| ()));
                    }
                });
            });
        }

        pub fn stop_assistant(&self, window: &MainWindow) {
            if window.get_assistant_busy() {
                self.llm_stop.store(true, Ordering::SeqCst);
                window.set_assistant_busy(false);
                show_notice(window, "Jawaban dihentikan");
            }
        }

        pub fn open_scan(&self, window: &MainWindow) {
            window.set_voice_listening(false);
            window.set_voice_busy(false);
            window.set_voice_stage(0);
            window.set_scan_busy(false);
            window.set_scan_done(false);
            window.set_scan_status("".into());
            window.set_scan_failed(false);
            window.set_scan_active(true);
        }

        pub fn scan_manual(&self, window: &MainWindow) {
            self.close_form_modes(window);
        }

        pub fn scan_failure(&self, window: &MainWindow, detail: &str) {
            let message = safe_model_detail(detail);
            window.set_scan_busy(false);
            window.set_scan_done(false);
            window.set_scan_status(format!("Gagal membaca nota: {message}").into());
            window.set_scan_failed(true);
        }

        pub fn receipt_draft_fields(
            text: &str,
        ) -> (bool, String, String, String, Option<NaiveDate>) {
            let draft = parse_receipt(text);
            let raw = draft
                .amount
                .map(|value| value.to_string())
                .unwrap_or_else(|| "0".to_string());
            (
                false,
                format_amount_input(&raw),
                draft.category,
                draft.note,
                draft.occurred_on,
            )
        }

        pub fn apply_receipt_draft(
            &self,
            window: &MainWindow,
            text: &str,
            notice: fn(&MainWindow, &str),
        ) {
            let (income, amount, category, note, date) = Self::receipt_draft_fields(text);
            window.set_form_is_income(income);
            self.load_categories(window, income);
            let mut category_id = -1;
            for choice in window.get_categories().iter() {
                if choice.name == SharedString::from(category.as_str()) {
                    category_id = choice.id;
                    break;
                }
            }
            window.set_form_category_id(category_id);
            window.set_form_category_label(
                if category_id >= 0 {
                    category.as_str()
                } else {
                    "Pilih kategori"
                }
                .into(),
            );
            set_amount(window, &amount);
            window.set_form_note(note.into());
            if let Some(date) = date {
                window.set_form_day(format!("{:02}", date.day()).into());
                window.set_form_month(format!("{:02}", date.month()).into());
                window.set_form_year(date.year().to_string().into());
                window.set_today_pressed(false);
            } else {
                Self::set_today(window);
                window.set_today_pressed(true);
            }
            *self.draft_source.lock().expect("draft source lock") = Source::Ocr;
            window.set_scan_active(false);
            window.set_scan_done(false);
            window.set_scan_status("".into());
            window.set_scan_failed(false);
            window.set_form_open(true);
            if amount == "0" {
                notice(
                    window,
                    "Nota dipindai. Nominal belum terbaca — lengkapi manual.",
                );
            } else {
                notice(
                    window,
                    &format!("Nota terbaca: {amount}. Periksa draf sebelum menyimpan."),
                );
            }
        }

        pub fn scan_receipt(
            &self,
            window: &MainWindow,
            image_path: String,
            files_dir: String,
            notice: fn(&MainWindow, &str),
        ) {
            let generation = self.scan_generation.fetch_add(1, Ordering::SeqCst) + 1;
            let request = match image_path.strip_prefix("ERROR: ") {
                Some(reason) => PendingScan::Error {
                    generation,
                    reason: reason.to_string(),
                },
                None => PendingScan::Image {
                    generation,
                    path: image_path,
                    dir: files_dir,
                },
            };
            *self.scan_pending.lock().expect("scan pending lock") = Some(request);
            window.set_scan_busy(true);
            window.set_scan_done(false);
            window.set_scan_status("Membaca nota…".into());
            window.set_scan_failed(false);
            if self.scan_running.swap(true, Ordering::SeqCst) {
                return;
            }
            let controller = self.clone();
            let weak = window.as_weak();
            std::thread::spawn(move || {
                loop {
                    let request = {
                        let mut pending =
                            controller.scan_pending.lock().expect("scan pending lock");
                        match pending.take() {
                            Some(request) => request,
                            None => {
                                controller.scan_running.store(false, Ordering::SeqCst);
                                return;
                            }
                        }
                    };
                    match request {
                        PendingScan::Error { generation, reason } => {
                            if controller.scan_generation.load(Ordering::SeqCst) != generation {
                                continue;
                            }
                            let current = controller.clone();
                            let weak_result = weak.clone();
                            let _ = slint::invoke_from_event_loop(move || {
                                if current.scan_generation.load(Ordering::SeqCst) != generation {
                                    return;
                                }
                                if let Some(window) = weak_result.upgrade() {
                                    current.scan_failure(&window, &reason);
                                    notice(&window, "Gagal membaca nota");
                                }
                            });
                        }
                        PendingScan::Image {
                            generation,
                            path,
                            dir,
                        } => {
                            let model_dir = format!("{dir}/ocr");
                            let engine = receipt_engine();
                            let result = engine.read_receipt(&path, &model_dir, &|_| {});
                            if controller.scan_generation.load(Ordering::SeqCst) != generation {
                                continue;
                            }
                            match result {
                                Ok(receipt) => {
                                    let text = receipt.lines.join("\n");
                                    let current = controller.clone();
                                    let weak_done = weak.clone();
                                    let _ = slint::invoke_from_event_loop(move || {
                                        if current.scan_generation.load(Ordering::SeqCst)
                                            != generation
                                        {
                                            return;
                                        }
                                        if let Some(window) = weak_done.upgrade() {
                                            window.set_scan_busy(false);
                                            window.set_scan_done(true);
                                            window.set_scan_status("".into());
                                        }
                                    });
                                    std::thread::sleep(std::time::Duration::from_millis(700));
                                    let current = controller.clone();
                                    let weak_result = weak.clone();
                                    let _ = slint::invoke_from_event_loop(move || {
                                        if current.scan_generation.load(Ordering::SeqCst)
                                            != generation
                                        {
                                            return;
                                        }
                                        if let Some(window) = weak_result.upgrade() {
                                            window.set_scan_done(false);
                                            if window.get_form_open() && window.get_scan_active() {
                                                current.apply_receipt_draft(&window, &text, notice);
                                            }
                                        }
                                    });
                                }
                                Err(error) => {
                                    let current = controller.clone();
                                    let weak_result = weak.clone();
                                    let _ = slint::invoke_from_event_loop(move || {
                                        if current.scan_generation.load(Ordering::SeqCst)
                                            != generation
                                        {
                                            return;
                                        }
                                        if let Some(window) = weak_result.upgrade() {
                                            current.scan_failure(&window, &error);
                                            notice(&window, "Gagal membaca nota");
                                        }
                                    });
                                }
                            }
                        }
                    }
                }
            });
        }

        pub fn edit(&self, window: &MainWindow, id: i32) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let Ok(Some(tx)) = repo.get_transaction(id as i64) else {
                return;
            };
            *self.draft_source.lock().expect("draft source lock") = tx.source;
            self.clear_active_notification_draft();
            let income = tx.kind == Kind::Income;
            let category_name = tx
                .category_id
                .and_then(|category_id| {
                    repo.list_categories(None)
                        .ok()?
                        .into_iter()
                        .find(|category| category.id == category_id)
                        .map(|category| category.name)
                })
                .unwrap_or_default();
            let wallet_name = tx
                .wallet_id
                .and_then(|wallet_id| {
                    repo.list_wallets()
                        .ok()?
                        .into_iter()
                        .find(|wallet| wallet.id == wallet_id)
                        .map(|wallet| wallet.name)
                })
                .unwrap_or_else(|| "Tanpa dompet".to_string());
            let wallet_id = tx.wallet_id.unwrap_or(-1);
            let category_id = tx.category_id.unwrap_or(-1);
            drop(repo);

            self.close_form_modes(window);
            window.set_form_editing(true);
            window.set_form_edit_id(id);
            window.set_today_pressed(false);
            window.set_form_is_income(income);
            set_amount(window, &tx.amount.to_string());
            window.set_form_note(tx.note.clone().into());
            window.set_form_day(format!("{:02}", tx.occurred_on.day()).into());
            window.set_form_month(format!("{:02}", tx.occurred_on.month()).into());
            window.set_form_year(tx.occurred_on.year().to_string().into());
            self.load_categories(window, income);
            self.load_wallets(window);
            window.set_form_wallet_id(wallet_id as i32);
            window.set_form_wallet_label(wallet_name.into());
            window.set_form_wallet_detail(
                if wallet_id < 0 {
                    "Tanpa dompet"
                } else {
                    "Utama"
                }
                .into(),
            );
            window.set_form_category_id(category_id as i32);
            window.set_form_category_label(
                if category_name.is_empty() {
                    "Pilih kategori"
                } else {
                    &category_name
                }
                .into(),
            );
            window.set_form_open(true);
        }

        pub fn save(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            let amount = match parse_amount(&window.get_form_amount()) {
                Some(value) if value > 0 => value,
                _ => {
                    window.set_form_saving(false);
                    notice(window, "Nominal transaksi belum diisi");
                    return;
                }
            };
            let day = window.get_form_day().parse::<u32>().ok();
            let month = window.get_form_month().parse::<u32>().ok();
            let year = window.get_form_year().parse::<i32>().ok();
            let occurred_on = day
                .zip(month)
                .zip(year)
                .and_then(|((day, month), year)| NaiveDate::from_ymd_opt(year, month, day));
            let Some(occurred_on) = occurred_on else {
                window.set_form_saving(false);
                notice(window, "Tanggal tidak valid");
                return;
            };
            if window.get_form_category_id() < 0 {
                window.set_form_saving(false);
                notice(window, "Pilih kategori terlebih dahulu");
                return;
            }
            let kind = if window.get_form_is_income() {
                Kind::Income
            } else {
                Kind::Expense
            };
            let wallet_id = if window.get_form_wallet_id() < 0 {
                None
            } else {
                Some(window.get_form_wallet_id() as i64)
            };
            let note = window.get_form_note().to_string();
            let label = if note.trim().is_empty() {
                window.get_form_category_label().to_string()
            } else {
                note.trim().to_string()
            };
            let new_transaction = NewTransaction {
                wallet_id,
                category_id: Some(window.get_form_category_id() as i64),
                kind,
                amount,
                to_wallet_id: None,
                note,
                occurred_on,
                source: self
                    .draft_source
                    .lock()
                    .map(|guard| *guard)
                    .unwrap_or(Source::Manual),
                recurring_id: None,
            };
            let result = {
                let Ok(repo) = self.repo.lock() else {
                    window.set_form_saving(false);
                    notice(window, "Gagal membuka data");
                    return;
                };
                if window.get_form_editing() && window.get_form_edit_id() > 0 {
                    repo.update_transaction(window.get_form_edit_id() as i64, &new_transaction)
                } else {
                    repo.insert_transaction(&new_transaction).map(|_| ())
                }
            };
            match result {
                Ok(()) => {
                    window.set_save_feedback_tick(window.get_save_feedback_tick() + 1);
                    self.close_form_modes(window);
                    self.finish_active_notification_draft();
                    self.refresh(window);
                    self.refresh_notifications(window);
                    notice(
                        window,
                        &format!(
                            "{} {}",
                            label,
                            if window.get_form_editing() {
                                "diperbarui"
                            } else {
                                "tersimpan"
                            }
                        ),
                    );
                }
                Err(error) => {
                    window.set_form_saving(false);
                    notice(window, &format!("Gagal menyimpan: {error}"));
                }
            }
        }

        pub fn confirm_delete_transaction(window: &MainWindow, id: i32) {
            let mut label = String::new();
            for model in [
                window.get_recent_transactions(),
                window.get_all_transactions(),
            ] {
                if let Some(rows) = model.as_any().downcast_ref::<VecModel<TxRow>>() {
                    for index in 0..rows.row_count() {
                        let row = rows.row_data(index).unwrap();
                        if row.id == id {
                            label = row.name.to_string();
                            break;
                        }
                    }
                }
                if !label.is_empty() {
                    break;
                }
            }
            window.set_delete_confirm_id(id);
            window.set_delete_confirm_label(if label.is_empty() {
                "Transaksi ini".into()
            } else {
                label.into()
            });
            window.set_delete_confirm_open(true);
        }

        pub fn delete(&self, window: &MainWindow, id: i32, notice: impl Fn(&MainWindow, &str)) {
            let result = {
                let Ok(repo) = self.repo.lock() else {
                    notice(window, "Gagal membuka data");
                    return;
                };
                repo.delete_transaction(id as i64)
            };
            match result {
                Ok(()) => {
                    if window.get_form_edit_id() == id {
                        window.set_form_open(false);
                    }
                    self.refresh(window);
                    notice(window, "Transaksi dihapus");
                }
                Err(error) => notice(window, &format!("Gagal menghapus: {error}")),
            }
        }

        pub fn select_wallet(&self, window: &MainWindow, id: i32) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let wallet = repo
                .list_wallets()
                .ok()
                .and_then(|list| list.into_iter().find(|wallet| wallet.id as i32 == id));
            drop(repo);
            match wallet {
                Some(wallet) => {
                    window.set_form_wallet_id(wallet.id as i32);
                    window.set_form_wallet_label(wallet.name.into());
                    window.set_form_wallet_detail("Utama".into());
                }
                None => {
                    window.set_form_wallet_id(-1);
                    window.set_form_wallet_label("Tanpa dompet".into());
                    window.set_form_wallet_detail("Tanpa dompet".into());
                }
            }
        }

        pub fn select_category(&self, window: &MainWindow, id: i32) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let category = repo
                .list_categories(None)
                .ok()
                .and_then(|list| list.into_iter().find(|category| category.id as i32 == id));
            drop(repo);
            if let Some(category) = category {
                window.set_form_category_id(category.id as i32);
                window.set_form_category_label(category.name.into());
            }
        }
    }

    impl Controller {
        fn manage_icon_for(name: &str, wallet: bool) -> IconName {
            match name {
                "wallet" => IconName::Wallet,
                "card" => IconName::Card,
                "receipt" => IconName::Receipt,
                "file" => IconName::File,
                "sliders" => IconName::Sliders,
                "repeat" => IconName::Repeat,
                "clock" => IconName::Clock,
                "chart" => IconName::Chart,
                "star" => IconName::Star,
                "transfer" => IconName::Transfer,
                _ => {
                    if wallet {
                        IconName::Wallet
                    } else {
                        IconName::Card
                    }
                }
            }
        }

        fn manage_icon_names(wallet: bool) -> [&'static str; 6] {
            if wallet {
                ["wallet", "card", "receipt", "repeat", "file", "clock"]
            } else {
                ["card", "sliders", "file", "wallet", "repeat", "transfer"]
            }
        }

        fn manage_icon_name(index: i32, wallet: bool) -> String {
            Self::manage_icon_names(wallet)[index.clamp(0, 5) as usize].to_string()
        }

        fn manage_icon_index(name: &str, wallet: bool) -> i32 {
            let lower = name.to_lowercase();
            Self::manage_icon_names(wallet)
                .iter()
                .position(|value| *value == lower)
                .unwrap_or(0) as i32
        }

        fn manage_color(index: i32, category: bool) -> String {
            let colors: [&str; 6] = if category {
                [
                    "#ff9f68", "#38a3a5", "#6c8ebf", "#c0392b", "#1f9d55", "#8a94a3",
                ]
            } else {
                [
                    "#38a3a5", "#ff9f68", "#6c8ebf", "#c0392b", "#1f9d55", "#8a94a3",
                ]
            };
            colors[index.clamp(0, 5) as usize].to_string()
        }

        fn manage_color_index(color: &str, category: bool) -> i32 {
            let colors: [&str; 6] = if category {
                [
                    "#ff9f68", "#38a3a5", "#6c8ebf", "#c0392b", "#1f9d55", "#8a94a3",
                ]
            } else {
                [
                    "#38a3a5", "#ff9f68", "#6c8ebf", "#c0392b", "#1f9d55", "#8a94a3",
                ]
            };
            let lower = color.to_lowercase();
            colors.iter().position(|value| *value == lower).unwrap_or(0) as i32
        }

        fn manage_date(day: &str, month: &str, year: &str) -> NaiveDate {
            let today = Self::today();
            let parsed_year = year.parse::<i32>().unwrap_or(today.year());
            let parsed_month = month.parse::<u32>().unwrap_or(today.month()).clamp(1, 12);
            let day = day
                .parse::<u32>()
                .unwrap_or(1)
                .clamp(1, month_length(parsed_year, parsed_month));
            NaiveDate::from_ymd_opt(parsed_year, parsed_month, day).unwrap_or(today)
        }

        fn set_manage_date(window: &MainWindow, date: NaiveDate) {
            window.set_manage_day(format!("{:02}", date.day()).into());
            window.set_manage_month(format!("{:02}", date.month()).into());
            window.set_manage_year(date.year().to_string().into());
        }

        fn set_manage_end_date(window: &MainWindow, date: NaiveDate) {
            window.set_manage_end_day(format!("{:02}", date.day()).into());
            window.set_manage_end_month(format!("{:02}", date.month()).into());
            window.set_manage_end_year(date.year().to_string().into());
        }

        fn manage_value(text: &str) -> i64 {
            parse_amount(text).unwrap_or(0)
        }

        fn manage_amount_text(value: i64) -> SharedString {
            SharedString::from(value.to_string())
        }

        pub fn greeting_for_name(raw: &str) -> String {
            caturo_core::repository::normalize_user_name(raw)
                .map(|name| format!("Halo, {name}"))
                .unwrap_or_default()
        }

        pub fn load_user_name(&self, window: &MainWindow) {
            let name = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| repo.user_name().ok().flatten());
            match name {
                Some(name) => {
                    window.set_user_greeting(Self::greeting_for_name(&name).into());
                    window.set_user_name(name.into());
                    window.set_onboarding_open(false);
                }
                None => {
                    window.set_user_name("".into());
                    window.set_user_greeting("".into());
                    window.set_onboarding_name("".into());
                    window.set_onboarding_open(true);
                }
            }
        }

        pub fn open_user_name_sheet(&self, window: &MainWindow) {
            let name = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| repo.user_name().ok().flatten())
                .unwrap_or_default();
            window.set_user_name_input(name.into());
            window.set_user_name_sheet_open(true);
        }

        pub fn save_user_name(
            &self,
            window: &MainWindow,
            raw: &str,
            notice: impl Fn(&MainWindow, &str),
        ) {
            let result = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| repo.set_user_name(raw).ok());
            match result {
                Some(name) => {
                    window.set_user_greeting(Self::greeting_for_name(&name).into());
                    window.set_user_name(name.into());
                    window.set_onboarding_open(false);
                    window.set_user_name_sheet_open(false);
                    window.set_user_name_input("".into());
                    notice(window, "Nama tersimpan");
                }
                None => notice(window, "Nama pengguna wajib diisi"),
            }
        }

        pub fn open_settings(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let total = total_balance(&repo).unwrap_or(0);
            drop(repo);
            window.set_settings_balance_label(format!("Saldo: {}", format_rupiah(total)).into());
            window.set_settings_page(1);
            window.set_settings_open(true);
        }

        pub fn close_settings(&self, window: &MainWindow) {
            window.set_manage_picker_open(false);
            window.set_manage_sheet_open(false);
            window.set_user_name_sheet_open(false);
            window.set_settings_open(false);
        }

        pub fn settings_back(&self, window: &MainWindow) {
            let page = window.get_settings_page();
            if page == 2 {
                window.set_manage_savings_filter(0);
                window.set_settings_page(1);
            } else if page == 8 || page == 10 || page == 11 {
                window.set_settings_page(1);
            } else if page == 12 {
                self.close_settings(window);
            } else if page > 2 {
                self.open_manage(window, 2);
            } else {
                self.close_settings(window);
            }
        }

        pub fn open_inbox(&self, window: &MainWindow) {
            self.open_settings(window);
            window.set_settings_page(12);
            self.refresh_daily_reminder(window);
            self.refresh_notifications(window);
        }

        pub fn set_daily_reminder_status(&self, granted: bool, last: String) {
            self.daily_reminder_granted
                .store(granted, Ordering::Relaxed);
            if let Ok(mut slot) = self.daily_reminder_last.lock() {
                *slot = last;
            }
        }

        pub fn refresh_daily_reminder(&self, window: &MainWindow) {
            window.set_daily_reminder_granted(self.daily_reminder_granted.load(Ordering::Relaxed));
            let last = self
                .daily_reminder_last
                .lock()
                .map(|slot| slot.clone())
                .unwrap_or_default();
            window.set_daily_reminder_last(last.into());
        }

        pub fn open_transfer(&self, window: &MainWindow) {
            self.open_settings(window);
            self.open_manage(window, 3);
            self.open_manage_sheet(window, 4, 0);
        }

        pub fn open_display(&self, window: &MainWindow) {
            self.open_settings(window);
            window.set_settings_page(10);
        }

        pub fn open_about(&self, window: &MainWindow) {
            self.open_settings(window);
            window.set_settings_page(11);
        }

        pub fn set_balance_hidden_preference(&self, hidden: bool) {
            if let Ok(repo) = self.repo.lock() {
                let _ = repo.set_setting("balance_hidden_on_start", if hidden { "1" } else { "0" });
            }
        }

        pub fn load_balance_hidden_preference(&self, window: &MainWindow) {
            let hidden = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| repo.get_setting("balance_hidden_on_start").ok().flatten())
                .as_deref()
                == Some("1");
            window.set_balance_hidden(hidden);
        }

        pub fn normalize_pin_input(text: &str) -> String {
            text.chars()
                .filter(|digit| digit.is_ascii_digit())
                .take(caturo_core::pin::PIN_LENGTH)
                .collect()
        }

        pub fn pin_mask(length: usize) -> String {
            std::iter::repeat_n('•', length).collect()
        }

        pub fn csv_summary_text(preview: &CsvPreview) -> String {
            format!(
                "{} baris dibaca · {} baris valid · Pemasukan {} · Pengeluaran {}",
                preview.total_rows,
                preview.valid_rows,
                format_rupiah(preview.income),
                format_rupiah(preview.expense)
            )
        }

        pub fn refresh_security(&self, window: &MainWindow) {
            let state = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| caturo_core::pin::state(&repo).ok());
            window.set_biometric_available(self.biometric_available.load(Ordering::Relaxed));
            let enabled = state.as_ref().is_some_and(|value| value.enabled);
            let biometric = state
                .as_ref()
                .is_some_and(|value| value.biometric && value.enabled);
            window.set_security_pin_label(if enabled { "Aktif" } else { "Nonaktif" }.into());
            window
                .set_security_biometric_label(if biometric { "Aktif" } else { "Nonaktif" }.into());
        }

        pub fn open_security(&self, window: &MainWindow) {
            self.refresh_security(window);
            window.set_settings_page(8);
            window.set_settings_open(true);
        }

        pub fn open_notifications(&self, window: &MainWindow) {
            self.refresh_notifications(window);
            window.set_settings_page(9);
            window.set_settings_open(true);
        }

        pub fn set_notification_context(
            &self,
            window: &MainWindow,
            labels: Vec<(String, String)>,
            access_granted: bool,
        ) {
            *self.notif_labels.lock().expect("notif labels lock") = labels;
            self.notif_access_granted
                .store(access_granted, Ordering::Relaxed);
            self.refresh_notifications(window);
        }

        pub fn notification_package_names(&self) -> Vec<String> {
            let Ok(repo) = self.repo.lock() else {
                return Vec::new();
            };
            let mut packages = repo.notification_packages().unwrap_or_default();
            if let Ok(drafts) = repo.list_notification_drafts() {
                packages.extend(drafts.into_iter().map(|draft| draft.package));
            }
            packages.sort();
            packages.dedup();
            packages
        }

        pub fn refresh_notifications(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let enabled = repo.notification_enabled().unwrap_or(false);
            let selected = repo.notification_packages().unwrap_or_default();
            let drafts = repo.list_notification_drafts().unwrap_or_default();
            drop(repo);

            let labels = self.notif_labels.lock().expect("notif labels lock").clone();
            let label_for = |package: &str| -> String {
                labels
                    .iter()
                    .find(|(_, candidate)| candidate == package)
                    .map(|(name, _)| name.clone())
                    .unwrap_or_else(|| package.to_string())
            };

            let mut all_packages: Vec<String> = labels
                .iter()
                .map(|(_, package)| package.clone())
                .chain(selected.iter().cloned())
                .chain(drafts.iter().map(|draft| draft.package.clone()))
                .collect();
            all_packages.sort();
            all_packages.dedup();
            let choices: Vec<NotifAppChoice> = all_packages
                .iter()
                .enumerate()
                .map(|(index, package)| NotifAppChoice {
                    id: index as i32,
                    name: label_for(package).into(),
                    detail: package.clone().into(),
                    selected: selected.contains(package),
                })
                .collect();
            *self.notif_packages.lock().expect("notif packages lock") = all_packages;

            let selected_choices: Vec<Choice> = selected
                .iter()
                .enumerate()
                .map(|(index, package)| Choice {
                    id: index as i32,
                    name: label_for(package).into(),
                    detail: package.clone().into(),
                })
                .collect();

            let today = Self::today();
            let draft_rows: Vec<NotifDraftRow> = drafts
                .into_iter()
                .map(|draft| {
                    let amount = format_rupiah(draft.amount);
                    let name = label_for(&draft.package);
                    let detail = if draft.note.is_empty() {
                        format!(
                            "{name} • {}",
                            draft.body.chars().take(80).collect::<String>()
                        )
                    } else {
                        format!("{name} • {} • {}", draft.note, draft.category)
                    };
                    let when = if draft.occurred_on == today {
                        "Hari ini".to_string()
                    } else {
                        format!(
                            "{:02}/{:02}/{}",
                            draft.occurred_on.day(),
                            draft.occurred_on.month(),
                            draft.occurred_on.year()
                        )
                    };
                    NotifDraftRow {
                        id: draft.id as i32,
                        label: format!(
                            "{} {}",
                            when,
                            if draft.kind == Kind::Income {
                                "Pemasukan"
                            } else {
                                "Pengeluaran"
                            }
                        )
                        .into(),
                        detail: detail.into(),
                        amount: format!(
                            "{}{amount}",
                            if draft.kind == Kind::Income { "+" } else { "-" }
                        )
                        .into(),
                        income: draft.kind == Kind::Income,
                    }
                })
                .collect();

            window.set_notif_enabled(enabled);
            window.set_notif_access_granted(self.notif_access_granted.load(Ordering::Relaxed));
            window.set_notif_selected_label(format!("{} aplikasi", selected_choices.len()).into());
            window.set_notif_selected_choices(ModelRc::new(VecModel::from(selected_choices)));
            window.set_notif_app_choices(ModelRc::new(VecModel::from(choices)));
            window.set_notif_draft_count_label(format!("{} draf", draft_rows.len()).into());
            window.set_notif_drafts(ModelRc::new(VecModel::from(draft_rows)));
        }

        pub fn process_notification_events(repo: &Repository) -> usize {
            if !repo.notification_enabled().unwrap_or(false) {
                let _ = repo.drain_notification_events();
                return 0;
            }
            let selected = repo.notification_packages().unwrap_or_default();
            let events = repo.drain_notification_events().unwrap_or_default();
            let today = Self::today();
            let mut created = 0;
            for event in events {
                if !selected.contains(&event.package) {
                    continue;
                }
                if let Some(parsed) = parse_notification(
                    &event.package,
                    &event.title,
                    &event.body,
                    today,
                    &event.received_at,
                ) && repo.insert_notification_draft(&parsed).unwrap_or(false)
                {
                    created += 1;
                }
            }
            created
        }

        pub fn drain_notification_events(&self, window: &MainWindow) {
            if let Ok(repo) = self.repo.lock() {
                Self::process_notification_events(&repo);
            }
            self.refresh_notifications(window);
        }

        pub fn toggle_notification_enabled(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let enabled = repo.notification_enabled().unwrap_or(false);
            let result = repo.set_notification_enabled(!enabled);
            drop(repo);
            if result.is_ok() {
                if enabled {
                    self.clear_notification_drafts();
                }
                self.refresh_notifications(window);
            }
        }

        pub fn clear_notification_drafts(&self) {
            if let Ok(repo) = self.repo.lock() {
                let _ = repo.clear_notification_drafts();
            }
        }

        pub fn toggle_notification_package(&self, window: &MainWindow, index: i32) {
            let packages = self
                .notif_packages
                .lock()
                .expect("notif packages lock")
                .clone();
            let Some(package) = packages.get(index as usize) else {
                return;
            };
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut selected = repo.notification_packages().unwrap_or_default();
            if let Some(position) = selected.iter().position(|item| item == package) {
                selected.remove(position);
            } else {
                selected.push(package.clone());
            }
            let result = repo.set_notification_packages(&selected);
            drop(repo);
            if result.is_ok() {
                self.refresh_notifications(window);
            }
        }

        pub fn remove_notification_package(&self, window: &MainWindow, index: i32) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut selected = repo.notification_packages().unwrap_or_default();
            if let Some(position) = usize::try_from(index).ok().and_then(|i| selected.get(i)) {
                let package = position.clone();
                selected.retain(|item| item != &package);
                let result = repo.set_notification_packages(&selected);
                drop(repo);
                if result.is_ok() {
                    self.refresh_notifications(window);
                }
            }
        }

        pub fn apply_notification_draft(
            &self,
            window: &MainWindow,
            id: i32,
            notice: fn(&MainWindow, &str),
        ) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let draft = repo
                .list_notification_drafts()
                .ok()
                .and_then(|list| list.into_iter().find(|item| item.id == id as i64));
            drop(repo);
            let Some(draft) = draft else {
                return;
            };
            let income = draft.kind == Kind::Income;
            window.set_form_is_income(income);
            self.load_categories(window, income);
            let mut category_id = -1;
            for choice in window.get_categories().iter() {
                if choice.name == SharedString::from(draft.category.as_str()) {
                    category_id = choice.id;
                    break;
                }
            }
            window.set_form_category_id(category_id);
            window.set_form_category_label(
                if category_id >= 0 {
                    draft.category.as_str()
                } else {
                    "Pilih kategori"
                }
                .into(),
            );
            let amount = format_amount_input(&draft.amount.to_string());
            set_amount(window, &amount);
            window.set_form_note(draft.note.into());
            window.set_form_day(format!("{:02}", draft.occurred_on.day()).into());
            window.set_form_month(format!("{:02}", draft.occurred_on.month()).into());
            window.set_form_year(draft.occurred_on.year().to_string().into());
            window.set_today_pressed(draft.occurred_on == Self::today());
            *self.draft_source.lock().expect("draft source lock") = Source::Manual;
            *self
                .active_notif_draft_id
                .lock()
                .expect("active draft lock") = draft.id;
            self.close_settings(window);
            self.close_form_modes(window);
            window.set_form_open(true);
            notice(
                window,
                &format!("Draf dari notifikasi: {amount}. Periksa sebelum menyimpan."),
            );
        }

        pub fn discard_notification_draft(&self, window: &MainWindow, id: i32) {
            let result = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| repo.delete_notification_draft(id as i64).ok());
            if result.is_some() {
                let mut active = self
                    .active_notif_draft_id
                    .lock()
                    .expect("active draft lock");
                if *active == id as i64 {
                    *active = 0;
                }
                drop(active);
                self.refresh_notifications(window);
            }
        }

        pub fn finish_active_notification_draft(&self) {
            let draft_id = {
                let mut active = self
                    .active_notif_draft_id
                    .lock()
                    .expect("active draft lock");
                std::mem::take(&mut *active)
            };
            if draft_id > 0
                && let Ok(repo) = self.repo.lock()
            {
                let _ = repo.delete_notification_draft(draft_id);
            }
        }

        pub fn clear_active_notification_draft(&self) {
            *self
                .active_notif_draft_id
                .lock()
                .expect("active draft lock") = 0;
        }

        pub fn open_pin_sheet(&self, window: &MainWindow, mode: i32) {
            let effective = if mode == 0 || mode == 2 { mode } else { 1 };
            window.set_pin_mode(effective);
            window.set_pin_entry("".into());
            window.set_pin_mask("".into());
            window.set_pin_error("".into());
            window.set_pin_sheet_open(true);
        }

        pub fn pin_edited(&self, window: &MainWindow, text: &str) {
            let digits = Self::normalize_pin_input(text);
            window.set_pin_entry(digits.clone().into());
            window.set_pin_mask(Self::pin_mask(digits.len()).into());
            window.set_pin_error("".into());
        }

        pub fn pin_submit(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            let pin = window.get_pin_entry().to_string();
            let mode = window.get_pin_mode();
            let Ok(repo) = self.repo.lock() else {
                notice(window, "Gagal membuka data");
                return;
            };
            let result = if mode == 2 {
                match caturo_core::pin::check(&repo, &pin, caturo_core::pin::now_epoch()) {
                    Ok(caturo_core::pin::PinCheck::NotConfigured)
                    | Ok(caturo_core::pin::PinCheck::Unlocked) => {
                        caturo_core::pin::clear_pin(&repo)
                    }
                    Ok(caturo_core::pin::PinCheck::Wrong { attempts_left }) => {
                        drop(repo);
                        window.set_pin_error(
                            format!("PIN salah. Sisa {attempts_left} percobaan.").into(),
                        );
                        window.set_pin_entry("".into());
                        window.set_pin_mask("".into());
                        return;
                    }
                    Ok(caturo_core::pin::PinCheck::Locked { seconds_left }) => {
                        drop(repo);
                        window.set_pin_error(
                            format!("Dikunci. Coba lagi dalam {seconds_left} detik.").into(),
                        );
                        return;
                    }
                    Err(error) => Err(error),
                }
            } else if caturo_core::pin::is_valid_pin(&pin) {
                caturo_core::pin::set_pin(&repo, &pin)
            } else {
                drop(repo);
                window.set_pin_error("PIN harus 6 digit angka.".into());
                return;
            };
            drop(repo);
            match result {
                Ok(()) => {
                    window.set_pin_sheet_open(false);
                    window.set_pin_entry("".into());
                    window.set_pin_mask("".into());
                    window.set_pin_error("".into());
                    self.refresh_security(window);
                    notice(
                        window,
                        if mode == 2 {
                            "PIN dinonaktifkan"
                        } else if mode == 1 {
                            "PIN diperbarui"
                        } else {
                            "PIN berhasil dibuat"
                        },
                    );
                }
                Err(error) => {
                    window.set_pin_error(format!("Gagal menyimpan PIN: {error}").into());
                }
            }
        }

        pub fn pin_unlock(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            let pin = window.get_pin_entry().to_string();
            let result = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| {
                    caturo_core::pin::check(&repo, &pin, caturo_core::pin::now_epoch()).ok()
                })
                .unwrap_or(caturo_core::pin::PinCheck::NotConfigured);
            window.set_pin_entry("".into());
            window.set_pin_mask("".into());
            match result {
                caturo_core::pin::PinCheck::NotConfigured
                | caturo_core::pin::PinCheck::Unlocked => {
                    window.set_pin_lock_open(false);
                    window.set_pin_error("".into());
                    window.set_pin_lock_seconds(0);
                    if result == caturo_core::pin::PinCheck::Unlocked {
                        notice(window, "Berhasil dibuka");
                    }
                }
                caturo_core::pin::PinCheck::Wrong { attempts_left } => {
                    window.set_pin_error(
                        format!("PIN salah. Sisa {attempts_left} percobaan.").into(),
                    );
                }
                caturo_core::pin::PinCheck::Locked { seconds_left } => {
                    window.set_pin_error("Terlalu banyak percobaan salah.".into());
                    window.set_pin_lock_seconds(seconds_left as i32);
                    window.set_pin_lock_message("PIN dikunci sementara.".into());
                }
            }
        }

        pub fn reset_after_biometric(
            &self,
            window: &MainWindow,
            notice: impl Fn(&MainWindow, &str),
        ) {
            if let Ok(repo) = self.repo.lock() {
                let _ = caturo_core::pin::reset_failures(&repo);
            }
            window.set_pin_lock_open(false);
            window.set_pin_error("".into());
            window.set_pin_lock_seconds(0);
            notice(window, "Berhasil dibuka dengan biometrik");
        }

        pub fn biometric_setup(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            if !self.biometric_available.load(Ordering::Relaxed) {
                notice(window, "Biometrik tidak tersedia di perangkat ini");
                return;
            }
            let result =
                self.repo
                    .lock()
                    .ok()
                    .and_then(|repo| match caturo_core::pin::state(&repo) {
                        Ok(state) if state.enabled => {
                            let next = !state.biometric;
                            caturo_core::pin::set_biometric(&repo, next)
                                .ok()
                                .map(|()| next)
                        }
                        _ => None,
                    });
            match result {
                Some(true) => notice(window, "Biometrik diaktifkan"),
                Some(false) => notice(window, "Biometrik dinonaktifkan"),
                None => notice(window, "Aktifkan PIN terlebih dahulu"),
            }
            self.refresh_security(window);
        }

        pub fn load_csv_preview(
            &self,
            window: &MainWindow,
            text: &str,
            notice: impl Fn(&MainWindow, &str),
        ) {
            let preview = match preview_csv(text) {
                Ok(value) => value,
                Err(error) => {
                    notice(window, &format!("Gagal membaca CSV: {error}"));
                    return;
                }
            };
            let problems: Vec<Choice> = preview
                .problems
                .iter()
                .map(|problem| Choice {
                    id: problem.line as i32,
                    name: format!("Baris {}", problem.line).into(),
                    detail: problem.reason.clone().into(),
                })
                .collect();
            if let Ok(mut pending) = self.pending_csv.lock() {
                *pending = Some(text.to_string());
            }
            window.set_csv_summary(Self::csv_summary_text(&preview).into());
            window.set_csv_problems(ModelRc::new(VecModel::from(problems)));
            window.set_csv_preview_open(true);
        }

        pub fn confirm_csv_import(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            let text = self
                .pending_csv
                .lock()
                .ok()
                .and_then(|mut pending| pending.take());
            let Some(text) = text else {
                notice(window, "Tidak ada CSV untuk disimpan");
                return;
            };
            let result = self
                .repo
                .lock()
                .ok()
                .and_then(|repo| import_csv(&repo, &text).ok());
            match result {
                Some(preview) => {
                    window.set_csv_preview_open(false);
                    self.refresh(window);
                    self.refresh_manage(window);
                    self.refresh_report(window);
                    notice(
                        window,
                        format!("{} transaksi CSV tersimpan", preview.valid_rows).as_str(),
                    );
                }
                None => notice(window, "Gagal menyimpan CSV"),
            }
        }

        pub fn export_backup_file(
            &self,
            window: &MainWindow,
            notice: impl Fn(&MainWindow, &str),
        ) -> Option<String> {
            let result = self.repo.lock().ok().and_then(|repo| {
                let directory = Path::new(&self.files_dir).join("backup");
                fs::create_dir_all(&directory).ok()?;
                export_backup(&repo, directory.join("cadangan.db")).ok()?;
                Some(directory.join("cadangan.db").to_string_lossy().into_owned())
            });
            match &result {
                Some(_) => notice(window, "Pilih lokasi untuk menyimpan cadangan"),
                None => notice(window, "Gagal membuat cadangan"),
            }
            result
        }

        pub fn apply_backup(
            &self,
            window: &MainWindow,
            path: &str,
            notice: impl Fn(&MainWindow, &str),
        ) {
            let result = self.repo.lock().ok().and_then(|mut repo| {
                import_backup(&mut repo, path)
                    .map_err(|error| error.to_string())
                    .ok()
            });
            let _ = std::fs::remove_file(path);
            match result {
                Some(()) => {
                    self.refresh(window);
                    self.refresh_manage(window);
                    self.refresh_report(window);
                    self.refresh_security(window);
                    self.refresh_notifications(window);
                    self.check_pin_lock(window);
                    self.load_user_name(window);
                    notice(window, "Cadangan berhasil dipulihkan");
                }
                None => notice(window, "Cadangan tidak valid atau gagal dipulihkan"),
            }
        }

        pub fn backup_export_notice(
            &self,
            window: &MainWindow,
            message: &str,
            notice: impl Fn(&MainWindow, &str),
        ) {
            if message.is_empty() {
                notice(window, "Cadangan berhasil disimpan");
            } else if let Some(reason) = message.strip_prefix("ERROR: ") {
                notice(window, &format!("Gagal menyimpan cadangan: {reason}"));
            } else {
                notice(window, message);
            }
        }

        pub fn clear_local_data(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            let result = self
                .repo
                .lock()
                .ok()
                .and_then(|mut repo| repo.clear_all().ok());
            if let Ok(mut pending) = self.pending_csv.lock() {
                *pending = None;
            }
            window.set_clear_confirm_open(false);
            window.set_pin_lock_open(false);
            window.set_pin_entry("".into());
            window.set_pin_mask("".into());
            window.set_pin_error("".into());
            window.set_pin_lock_seconds(0);
            self.refresh(window);
            self.refresh_manage(window);
            self.refresh_report(window);
            self.refresh_security(window);
            self.refresh_notifications(window);
            self.load_user_name(window);
            window.set_balance_hidden(false);
            notice(
                window,
                if result.is_some() {
                    "Semua data lokal dihapus"
                } else {
                    "Gagal menghapus data lokal"
                },
            );
        }

        pub fn check_pin_lock(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let enabled = caturo_core::pin::is_enabled(&repo).unwrap_or(false);
            let seconds = caturo_core::pin::seconds_left(&repo, caturo_core::pin::now_epoch())
                .unwrap_or(0) as i32;
            drop(repo);
            window.set_pin_lock_open(enabled);
            window.set_pin_lock_seconds(seconds);
            window.set_pin_lock_message(if seconds > 0 {
                "PIN dikunci sementara.".into()
            } else {
                "".into()
            });
            window.set_pin_entry("".into());
            window.set_pin_mask("".into());
            window.set_pin_error("".into());
        }

        pub fn open_manage(&self, window: &MainWindow, page: i32) {
            window.set_settings_open(true);
            window.set_settings_page(page);
            if page == 4 || page == 7 {
                window.set_manage_kind_index(0);
            }
            self.refresh_manage(window);
        }

        pub fn refresh_manage(&self, window: &MainWindow) {
            match window.get_settings_page() {
                3 => self.render_wallets(window),
                4 => self.render_categories(window),
                5 => self.render_budgets(window),
                6 => self.render_savings(window),
                7 => self.render_recurring(window),
                _ => {}
            }
        }

        fn render_wallets(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut items = Vec::new();
            if let Ok(wallets) = repo.list_wallets() {
                for wallet in wallets.into_iter().filter(|wallet| !wallet.archived) {
                    let balance = wallet_balance(&repo, wallet.id).unwrap_or(0);
                    items.push(ManageItem {
                        id: wallet.id as i32,
                        title: SharedString::from(wallet.name),
                        subtitle: SharedString::from("Saldo tersedia"),
                        badge: if wallet.is_default {
                            SharedString::from("Utama")
                        } else {
                            SharedString::new()
                        },
                        value: SharedString::from(format_rupiah(balance)),
                        meta: SharedString::new(),
                        ratio: 0.0,
                        icon: Self::manage_icon_for(&wallet.icon, true),
                    });
                }
            }
            let total = total_balance(&repo).unwrap_or(0);
            drop(repo);
            window.set_manage_items(ModelRc::new(VecModel::from(items)));
            window.set_settings_balance_label(format!("Saldo: {}", format_rupiah(total)).into());
        }

        fn render_categories(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let kind = if window.get_manage_kind_index() == 0 {
                CategoryKind::Expense
            } else {
                CategoryKind::Income
            };
            let mut items = Vec::new();
            if let Ok(categories) = repo.list_categories(Some(kind)) {
                for category in categories {
                    items.push(ManageItem {
                        id: category.id as i32,
                        title: SharedString::from(category.name),
                        subtitle: SharedString::from("Kategori transaksi"),
                        badge: SharedString::new(),
                        value: SharedString::new(),
                        meta: SharedString::new(),
                        ratio: 0.0,
                        icon: Self::manage_icon_for(&category.icon, false),
                    });
                }
            }
            drop(repo);
            window.set_manage_items(ModelRc::new(VecModel::from(items)));
        }

        fn render_budgets(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut items = Vec::new();
            if let Ok(budgets) = repo.list_budgets() {
                for budget in budgets {
                    let status = budget_status(&repo, budget.id).unwrap_or(BudgetStatus {
                        spent: 0,
                        remaining: budget.amount,
                        exceeded: false,
                    });
                    let period = match budget.period {
                        Period::Daily => "Harian",
                        Period::Weekly => "Mingguan",
                        Period::Monthly => "Bulanan",
                        Period::Custom => "Kustom",
                    };
                    let name = if budget.name.trim().is_empty() {
                        "Anggaran"
                    } else {
                        &budget.name
                    };
                    let ratio = if budget.amount > 0 {
                        (status.spent as f32 / budget.amount as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    items.push(ManageItem {
                        id: budget.id as i32,
                        title: SharedString::from(name),
                        subtitle: SharedString::from(format!(
                            "{} • {}",
                            period,
                            format_rupiah(budget.amount)
                        )),
                        badge: SharedString::new(),
                        value: SharedString::from(format_rupiah(status.spent)),
                        meta: if status.exceeded {
                            SharedString::from("Terlampaui")
                        } else {
                            SharedString::from(format!("Sisa {}", format_rupiah(status.remaining)))
                        },
                        ratio,
                        icon: IconName::Chart,
                    });
                }
            }
            drop(repo);
            window.set_manage_items(ModelRc::new(VecModel::from(items)));
        }

        fn render_savings(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let filter = window.get_manage_savings_filter();
            let mut items = Vec::new();
            let mut total = 0i64;
            let mut active = 0i64;
            if let Ok(goals) = repo.list_savings_goals() {
                for goal in goals {
                    let saved: i64 = repo
                        .list_savings_entries(goal.id)
                        .unwrap_or_default()
                        .iter()
                        .map(|entry| entry.amount)
                        .sum();
                    total += saved;
                    let done = saved >= goal.target;
                    if !done {
                        active += 1;
                    }
                    if filter == 1 && done {
                        continue;
                    }
                    if filter == 2 && !done {
                        continue;
                    }
                    let date = goal.target_date;
                    let detail = if goal.note.trim().is_empty() {
                        format!(
                            "Target {} {}",
                            date.day(),
                            MONTHS[(date.month() - 1) as usize]
                        )
                    } else {
                        goal.note.clone()
                    };
                    let ratio = if goal.target > 0 {
                        (saved as f32 / goal.target as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    items.push(ManageItem {
                        id: goal.id as i32,
                        title: SharedString::from(goal.name),
                        subtitle: SharedString::from(detail),
                        badge: if done {
                            SharedString::from("Selesai")
                        } else {
                            SharedString::new()
                        },
                        value: SharedString::from(format_rupiah(saved)),
                        meta: SharedString::from(format!("dari {}", format_rupiah(goal.target))),
                        ratio,
                        icon: IconName::Star,
                    });
                }
            }
            drop(repo);
            window.set_manage_items(ModelRc::new(VecModel::from(items)));
            window.set_manage_hero_title(SharedString::from("Total Tabungan Terkumpul"));
            window.set_manage_hero_value(SharedString::from(format_rupiah(total)));
            window.set_manage_hero_badge(SharedString::from(format!("{} Target Aktif", active)));
        }

        fn render_recurring(&self, window: &MainWindow) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut items = Vec::new();
            if let Ok(list) = repo.list_recurring() {
                for recurring in list {
                    let unit = match recurring.unit {
                        RecurringUnit::Day => "hari",
                        RecurringUnit::Week => "minggu",
                        RecurringUnit::Month => "bulan",
                        RecurringUnit::Year => "tahun",
                    };
                    let name = if recurring.name.trim().is_empty() {
                        "Transaksi rutin"
                    } else {
                        &recurring.name
                    };
                    items.push(ManageItem {
                        id: recurring.id as i32,
                        title: SharedString::from(name),
                        subtitle: SharedString::from(format!(
                            "Setiap {} {}",
                            recurring.every, unit
                        )),
                        badge: if recurring.mode == RecurringMode::Auto {
                            SharedString::from("Otomatis")
                        } else {
                            SharedString::from("Ingatkan")
                        },
                        value: SharedString::from(format_rupiah(recurring.amount)),
                        meta: SharedString::from(Self::when_text(recurring.next_on, Self::today())),
                        ratio: 0.0,
                        icon: IconName::Repeat,
                    });
                }
            }
            drop(repo);
            window.set_manage_items(ModelRc::new(VecModel::from(items)));
        }

        fn budget_category_choices(&self, window: &MainWindow, selected: &[i64]) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut choices = Vec::new();
            if let Ok(categories) = repo.list_categories(Some(CategoryKind::Expense)) {
                for category in categories {
                    choices.push(Choice {
                        id: category.id as i32,
                        name: SharedString::from(category.name),
                        detail: if selected.contains(&category.id) {
                            SharedString::from("✓")
                        } else {
                            SharedString::new()
                        },
                    });
                }
            }
            drop(repo);
            let selected = choices.iter().filter(|choice| choice.detail == "✓").count() as i32;
            window.set_manage_budget_selected(selected);
            window.set_manage_budget_categories(ModelRc::new(VecModel::from(choices)));
        }

        pub fn open_manage_sheet(&self, window: &MainWindow, kind: i32, id: i32) {
            window.set_manage_kind(kind);
            window.set_manage_id(id);
            window.set_manage_sheet_open(true);
            let repo = self.repo.lock();
            let Ok(repo) = repo else {
                return;
            };
            match kind {
                1 => {
                    window.set_manage_eyebrow(SharedString::from("DOMPET"));
                    window.set_manage_title(if id > 0 {
                        SharedString::from("Edit Dompet")
                    } else {
                        SharedString::from("Tambah Dompet")
                    });
                    let wallet = repo
                        .list_wallets()
                        .ok()
                        .and_then(|list| list.into_iter().find(|wallet| wallet.id as i32 == id));
                    if let Some(wallet) = wallet {
                        window.set_manage_name(SharedString::from(wallet.name));
                        window.set_manage_amount(Self::manage_amount_text(
                            wallet_balance(&repo, wallet.id).unwrap_or(0),
                        ));
                        window.set_manage_icon_index(Self::manage_icon_index(&wallet.icon, true));
                        window
                            .set_manage_color_index(Self::manage_color_index(&wallet.color, false));
                    } else {
                        window.set_manage_name(SharedString::new());
                        window.set_manage_amount(SharedString::from("0"));
                        window.set_manage_icon_index(0);
                        window.set_manage_color_index(0);
                    }
                }
                2 => {
                    window.set_manage_eyebrow(SharedString::from("KONFIRMASI"));
                    window.set_manage_title(SharedString::from("Hapus Dompet?"));
                    let name = repo
                        .list_wallets()
                        .ok()
                        .and_then(|list| {
                            list.into_iter()
                                .find(|wallet| wallet.id as i32 == id)
                                .map(|wallet| wallet.name)
                        })
                        .unwrap_or_else(|| "Dompet ini".into());
                    window.set_manage_note(format!(
                        "{} akan dihapus. Pastikan saldo dan transaksi sudah dipindahkan terlebih dahulu.",
                        name
                    )
                    .into());
                }
                3 => {
                    window.set_manage_eyebrow(SharedString::from("URUTAN"));
                    window.set_manage_title(SharedString::from("Urutan Dompet"));
                    drop(repo);
                    self.render_wallets(window);
                }
                4 => {
                    window.set_manage_eyebrow(SharedString::from("TRANSFER"));
                    window.set_manage_title(SharedString::from("Transfer Antar Dompet"));
                    let default = repo.list_wallets().ok().and_then(|list| {
                        list.iter()
                            .find(|wallet| wallet.is_default && !wallet.archived)
                            .cloned()
                            .or_else(|| list.iter().find(|wallet| !wallet.archived).cloned())
                    });
                    if let Some(wallet) = default {
                        window.set_manage_selected(wallet.id as i32);
                        window.set_manage_selected_label(SharedString::from(wallet.name));
                    } else {
                        window.set_manage_selected(-1);
                        window.set_manage_selected_label(SharedString::from("Pilih dompet"));
                    }
                    window.set_manage_selected_2(-1);
                    window.set_manage_selected_2_label(SharedString::from("Pilih dompet tujuan"));
                    window.set_manage_amount(SharedString::from("0"));
                    window.set_manage_note(SharedString::new());
                }
                5 => {
                    let income = window.get_manage_kind_index() == 1;
                    window.set_manage_eyebrow(if income {
                        SharedString::from("PEMASUKAN")
                    } else {
                        SharedString::from("PENGELUARAN")
                    });
                    window.set_manage_title(if id > 0 {
                        SharedString::from("Edit Kategori")
                    } else {
                        SharedString::from("Tambah Kategori")
                    });
                    let kind = if income {
                        CategoryKind::Income
                    } else {
                        CategoryKind::Expense
                    };
                    let category = repo
                        .list_categories(Some(kind))
                        .ok()
                        .and_then(|list| list.into_iter().find(|item| item.id as i32 == id));
                    if let Some(category) = category {
                        window.set_manage_name(SharedString::from(category.name));
                        window
                            .set_manage_icon_index(Self::manage_icon_index(&category.icon, false));
                        window.set_manage_color_index(Self::manage_color_index(
                            &category.color,
                            true,
                        ));
                    } else {
                        window.set_manage_name(SharedString::new());
                        window.set_manage_icon_index(0);
                        window.set_manage_color_index(0);
                    }
                }
                6 => {
                    window.set_manage_eyebrow(SharedString::from("KONFIRMASI"));
                    window.set_manage_title(SharedString::from("Hapus Kategori?"));
                    let name = repo
                        .list_categories(None)
                        .ok()
                        .and_then(|list| {
                            list.into_iter()
                                .find(|item| item.id as i32 == id)
                                .map(|item| item.name)
                        })
                        .unwrap_or_else(|| "Kategori ini".into());
                    window.set_manage_note(format!(
                        "Kategori “{}” akan dihapus. Transaksi yang sudah tercatat tidak ikut terhapus.",
                        name
                    )
                    .into());
                }
                7 => {
                    let income = window.get_manage_kind_index() == 1;
                    window.set_manage_eyebrow(if income {
                        SharedString::from("PEMASUKAN")
                    } else {
                        SharedString::from("PENGELUARAN")
                    });
                    window.set_manage_title(SharedString::from("Urutan Kategori"));
                    drop(repo);
                    self.render_categories(window);
                }
                8 => {
                    window.set_manage_eyebrow(SharedString::from("ANGGARAN"));
                    window.set_manage_title(if id > 0 {
                        SharedString::from("Edit Anggaran")
                    } else {
                        SharedString::from("Tambah Anggaran")
                    });
                    let budget = repo
                        .list_budgets()
                        .ok()
                        .and_then(|list| list.into_iter().find(|item| item.id as i32 == id));
                    if let Some(budget) = budget {
                        window.set_manage_name(SharedString::from(budget.name));
                        window.set_manage_amount(Self::manage_amount_text(budget.amount));
                        window.set_manage_option(match budget.period {
                            Period::Daily => 0,
                            Period::Weekly => 1,
                            Period::Monthly => 2,
                            Period::Custom => 4,
                        });
                        Self::set_manage_date(window, budget.start_on);
                        if let Some(end) = budget.end_on {
                            Self::set_manage_end_date(window, end);
                        }
                        let selected = repo.list_budget_categories(budget.id).unwrap_or_default();
                        window.set_manage_flag(selected.is_empty());
                        drop(repo);
                        self.budget_category_choices(window, &selected);
                        return;
                    }
                    window.set_manage_name(SharedString::new());
                    window.set_manage_amount(SharedString::from("0"));
                    window.set_manage_option(2);
                    let today = Self::today();
                    Self::set_manage_date(window, today);
                    Self::set_manage_end_date(window, today);
                    window.set_manage_flag(false);
                    drop(repo);
                    self.budget_category_choices(window, &[]);
                    return;
                }
                9 => {
                    window.set_manage_eyebrow(SharedString::from("KONFIRMASI"));
                    window.set_manage_title(SharedString::from("Hapus Anggaran?"));
                    let name = repo
                        .list_budgets()
                        .ok()
                        .and_then(|list| {
                            list.into_iter()
                                .find(|item| item.id as i32 == id)
                                .map(|item| item.name)
                        })
                        .unwrap_or_else(|| "Anggaran ini".into());
                    window.set_manage_note(format!("Anggaran “{}” akan dihapus.", name).into());
                }
                10 => {
                    window.set_manage_eyebrow(SharedString::from("TARGET TABUNGAN"));
                    window.set_manage_title(SharedString::from("Buat Target Tabungan"));
                    window.set_manage_name(SharedString::new());
                    window.set_manage_amount(SharedString::from("0"));
                    window.set_manage_amount_2(SharedString::from("0"));
                    let today = Self::today();
                    Self::set_manage_date(
                        window,
                        NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap_or(today),
                    );
                    window.set_manage_color_index(0);
                    window.set_manage_note(SharedString::new());
                }
                11 => {
                    window.set_manage_eyebrow(SharedString::from("SETORAN"));
                    window.set_manage_title(SharedString::from("Tabung"));
                    window.set_manage_amount(SharedString::from("0"));
                    Self::set_manage_date(window, Self::today());
                }
                12 => {
                    window.set_manage_eyebrow(SharedString::from("KONFIRMASI"));
                    window.set_manage_title(SharedString::from("Hapus Target Tabungan?"));
                    let name = repo
                        .list_savings_goals()
                        .ok()
                        .and_then(|list| {
                            list.into_iter()
                                .find(|item| item.id as i32 == id)
                                .map(|item| item.name)
                        })
                        .unwrap_or_else(|| "Target ini".into());
                    window.set_manage_note(
                        format!("Target “{}” dan seluruh setorannya akan dihapus.", name).into(),
                    );
                }
                13 => {
                    window.set_manage_eyebrow(SharedString::from("TRANSAKSI RUTIN"));
                    window.set_manage_title(if id > 0 {
                        SharedString::from("Edit Transaksi Rutin")
                    } else {
                        SharedString::from("Transaksi rutin baru")
                    });
                    let recurring = repo
                        .list_recurring()
                        .ok()
                        .and_then(|list| list.into_iter().find(|item| item.id as i32 == id));
                    if let Some(item) = recurring {
                        window.set_manage_kind_index(if item.kind == Kind::Income { 1 } else { 0 });
                        window.set_manage_amount(Self::manage_amount_text(item.amount));
                        window.set_manage_name(SharedString::from(item.name));
                        window.set_manage_count(item.every.to_string().into());
                        window.set_manage_option(match item.unit {
                            RecurringUnit::Day => 0,
                            RecurringUnit::Week => 1,
                            RecurringUnit::Month => 2,
                            RecurringUnit::Year => 3,
                        });
                        Self::set_manage_date(window, item.next_on);
                        window.set_manage_flag(item.end_on.is_none());
                        if let Some(end) = item.end_on {
                            Self::set_manage_end_date(window, end);
                        }
                        window.set_manage_mode(if item.mode == RecurringMode::Auto {
                            1
                        } else {
                            0
                        });
                        let category = repo.list_categories(None).ok().and_then(|list| {
                            item.category_id
                                .and_then(|cid| list.into_iter().find(|c| c.id == cid))
                        });
                        if let Some(category) = category {
                            window.set_manage_selected(category.id as i32);
                            window.set_manage_selected_label(SharedString::from(category.name));
                        } else {
                            window.set_manage_selected(-1);
                            window.set_manage_selected_label(SharedString::from("Pilih kategori"));
                        }
                        let wallet = item.wallet_id.and_then(|wid| {
                            repo.list_wallets()
                                .ok()
                                .and_then(|list| list.into_iter().find(|w| w.id == wid))
                        });
                        if let Some(wallet) = wallet {
                            window.set_manage_selected_2(wallet.id as i32);
                            window.set_manage_selected_2_label(SharedString::from(wallet.name));
                        } else {
                            window.set_manage_selected_2(-1);
                            window.set_manage_selected_2_label(SharedString::from("Tanpa dompet"));
                        }
                    } else {
                        window.set_manage_kind_index(0);
                        window.set_manage_amount(SharedString::from("0"));
                        window.set_manage_name(SharedString::new());
                        window.set_manage_count(SharedString::from("1"));
                        window.set_manage_option(2);
                        Self::set_manage_date(window, Self::today());
                        window.set_manage_flag(true);
                        window.set_manage_mode(0);
                        window.set_manage_selected(-1);
                        window.set_manage_selected_label(SharedString::from("Pilih kategori"));
                        window.set_manage_selected_2(-1);
                        window.set_manage_selected_2_label(SharedString::from("Tanpa dompet"));
                    }
                }
                14 => {
                    window.set_manage_eyebrow(SharedString::from("KONFIRMASI"));
                    window.set_manage_title(SharedString::from("Hapus Transaksi Rutin?"));
                    let name = repo
                        .list_recurring()
                        .ok()
                        .and_then(|list| {
                            list.into_iter()
                                .find(|item| item.id as i32 == id)
                                .map(|item| item.name)
                        })
                        .unwrap_or_else(|| "Transaksi rutin ini".into());
                    window.set_manage_note(
                        format!("Transaksi rutin “{}” akan dihapus.", name).into(),
                    );
                }
                15 => {
                    window.set_manage_eyebrow(SharedString::from("PENYESUAIAN"));
                    window.set_manage_title(SharedString::from("Sesuaikan Saldo"));
                    let default = repo.list_wallets().ok().and_then(|list| {
                        list.into_iter()
                            .find(|wallet| wallet.is_default && !wallet.archived)
                    });
                    if let Some(wallet) = default {
                        window.set_manage_selected(wallet.id as i32);
                        window.set_manage_selected_label(SharedString::from(wallet.name));
                        window.set_manage_amount(Self::manage_amount_text(
                            wallet_balance(&repo, wallet.id).unwrap_or(0),
                        ));
                    } else {
                        window.set_manage_selected(-1);
                        window.set_manage_selected_label(SharedString::from("Pilih dompet"));
                        window.set_manage_amount(SharedString::from("0"));
                    }
                    window.set_manage_note(SharedString::new());
                }
                _ => {}
            }
        }

        pub fn manage_open_picker(&self, window: &MainWindow, target: i32) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let mut choices = Vec::new();
            if target == 2 {
                let kind = if window.get_manage_kind_index() == 0 {
                    CategoryKind::Expense
                } else {
                    CategoryKind::Income
                };
                if let Ok(list) = repo.list_categories(Some(kind)) {
                    for category in list {
                        choices.push(Choice {
                            id: category.id as i32,
                            name: SharedString::from(category.name),
                            detail: SharedString::new(),
                        });
                    }
                }
                window.set_manage_picker_title(SharedString::from("Pilih Kategori"));
            } else {
                if target == 0 {
                    choices.push(Choice {
                        id: -1,
                        name: SharedString::from("Tanpa dompet"),
                        detail: SharedString::new(),
                    });
                }
                if let Ok(list) = repo.list_wallets() {
                    for wallet in list.into_iter().filter(|wallet| !wallet.archived) {
                        choices.push(Choice {
                            id: wallet.id as i32,
                            name: SharedString::from(wallet.name),
                            detail: if wallet.is_default {
                                SharedString::from("Utama")
                            } else {
                                SharedString::new()
                            },
                        });
                    }
                }
                window.set_manage_picker_title(if target == 1 {
                    SharedString::from("Dompet Tujuan")
                } else {
                    SharedString::from("Pilih Dompet")
                });
            }
            drop(repo);
            window.set_manage_picker_target(target);
            window.set_manage_picker_choices(ModelRc::new(VecModel::from(choices)));
            window.set_manage_picker_open(true);
        }

        pub fn manage_pick(&self, window: &MainWindow, id: i32, target: i32) {
            let label = window
                .get_manage_picker_choices()
                .iter()
                .find(|choice| choice.id == id)
                .map(|choice| choice.name.clone())
                .unwrap_or_else(|| SharedString::from("Pilih"));
            if target == 1 {
                window.set_manage_selected_2(id);
                window.set_manage_selected_2_label(label);
            } else {
                window.set_manage_selected(id);
                window.set_manage_selected_label(label);
            }
        }

        pub fn manage_toggle(&self, window: &MainWindow, id: i32) {
            let model = window.get_manage_budget_categories();
            let mut choices: Vec<Choice> = model.iter().collect();
            let all_selected =
                !choices.is_empty() && choices.iter().all(|choice| choice.detail == "✓");
            for choice in &mut choices {
                if id == -1 {
                    choice.detail = if all_selected {
                        SharedString::new()
                    } else {
                        SharedString::from("✓")
                    };
                } else if choice.id == id {
                    choice.detail = if choice.detail == "✓" {
                        SharedString::new()
                    } else {
                        SharedString::from("✓")
                    };
                }
            }
            let selected = choices.iter().filter(|choice| choice.detail == "✓").count() as i32;
            window.set_manage_budget_selected(selected);
            window.set_manage_budget_categories(ModelRc::new(VecModel::from(choices)));
        }

        pub fn manage_move(&self, window: &MainWindow, id: i32, direction: i32) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let kind = window.get_manage_kind();
            if kind == 3 {
                let wallets = repo.list_wallets().unwrap_or_default();
                if let Some(index) = wallets.iter().position(|wallet| wallet.id as i32 == id) {
                    let target = (index as i32 + direction)
                        .clamp(0, wallets.len().saturating_sub(1) as i32)
                        as usize;
                    if index != target {
                        let mut first = wallets[index].clone();
                        let mut second = wallets[target].clone();
                        let first_order = first.sort_order;
                        first.sort_order = second.sort_order;
                        second.sort_order = first_order;
                        for wallet in [first, second] {
                            let _ = repo.update_wallet(
                                wallet.id,
                                &NewWallet {
                                    name: wallet.name,
                                    icon: wallet.icon,
                                    color: wallet.color,
                                    opening_balance: wallet.opening_balance,
                                    sort_order: wallet.sort_order,
                                    is_default: wallet.is_default,
                                },
                            );
                        }
                    }
                }
            } else if kind == 7 {
                let kind_filter = if window.get_manage_kind_index() == 0 {
                    Some(CategoryKind::Expense)
                } else {
                    Some(CategoryKind::Income)
                };
                let categories = repo.list_categories(kind_filter).unwrap_or_default();
                if let Some(index) = categories.iter().position(|item| item.id as i32 == id) {
                    let target = (index as i32 + direction)
                        .clamp(0, categories.len().saturating_sub(1) as i32)
                        as usize;
                    if index != target {
                        let mut first = categories[index].clone();
                        let mut second = categories[target].clone();
                        let first_order = first.sort_order;
                        first.sort_order = second.sort_order;
                        second.sort_order = first_order;
                        for category in [first, second] {
                            let _ = repo.update_category(
                                category.id,
                                &NewCategory {
                                    name: category.name,
                                    kind: category.kind,
                                    icon: category.icon,
                                    color: category.color,
                                    sort_order: category.sort_order,
                                },
                            );
                        }
                    }
                }
            }
            drop(repo);
            self.refresh_manage(window);
        }

        pub fn manage_secondary(
            &self,
            window: &MainWindow,
            id: i32,
            notice: impl Fn(&MainWindow, &str),
        ) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let kind = window.get_manage_kind();
            let result = match kind {
                2 => repo.delete_wallet(id as i64),
                6 => repo.delete_category(id as i64),
                9 => repo.delete_budget(id as i64),
                12 => repo.delete_savings_goal(id as i64),
                14 => repo.delete_recurring(id as i64),
                _ => Ok(()),
            };
            drop(repo);
            if result.is_err() {
                show_notice(window, "Gagal menghapus data");
                return;
            }
            window.set_manage_sheet_open(false);
            match kind {
                2 => {
                    self.render_wallets(window);
                    self.refresh(window);
                    notice(window, "Dompet dihapus");
                }
                6 => {
                    self.render_categories(window);
                    self.refresh(window);
                    notice(window, "Kategori dihapus");
                }
                9 => {
                    self.render_budgets(window);
                    notice(window, "Anggaran dihapus");
                }
                12 => {
                    self.render_savings(window);
                    notice(window, "Target tabungan dihapus");
                }
                14 => {
                    self.render_recurring(window);
                    notice(window, "Transaksi rutin dihapus");
                }
                _ => {}
            }
        }

        pub fn manage_save(&self, window: &MainWindow, notice: impl Fn(&MainWindow, &str)) {
            let kind = window.get_manage_kind();
            let id = window.get_manage_id();
            let amount = Self::manage_value(&window.get_manage_amount());
            let name = window.get_manage_name().trim().to_string();
            let note = window.get_manage_note().trim().to_string();
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let result: caturo_core::Result<()> = (|| match kind {
                1 => {
                    if name.is_empty() {
                        Err(Error::InvalidTransaction("name"))
                    } else {
                        let wallet = if id > 0 {
                            repo.list_wallets().ok().and_then(|list| {
                                list.into_iter().find(|wallet| wallet.id as i32 == id)
                            })
                        } else {
                            None
                        };
                        let (opening, sort_order, is_default) = if let Some(wallet) = wallet {
                            let current = wallet_balance(&repo, wallet.id).unwrap_or(0);
                            let delta = current
                                .checked_sub(wallet.opening_balance)
                                .ok_or(Error::InvalidAmount)?;
                            (
                                amount.checked_sub(delta).ok_or(Error::InvalidAmount)?,
                                wallet.sort_order,
                                wallet.is_default,
                            )
                        } else {
                            let count = repo.list_wallets().map(|list| list.len()).unwrap_or(0);
                            (amount, count as i64, count == 0)
                        };
                        let payload = NewWallet {
                            name,
                            icon: Self::manage_icon_name(window.get_manage_icon_index(), true),
                            color: Self::manage_color(window.get_manage_color_index(), false),
                            opening_balance: opening,
                            sort_order,
                            is_default,
                        };
                        if id > 0 {
                            repo.update_wallet(id as i64, &payload)
                        } else {
                            repo.insert_wallet(&payload).map(|_| ())
                        }
                    }
                }
                4 => {
                    let from = window.get_manage_selected();
                    let to = window.get_manage_selected_2();
                    if from < 0 || to < 0 {
                        Err(Error::InvalidTransaction("to_wallet_id"))
                    } else {
                        transfer_between_wallets(
                            &repo,
                            from as i64,
                            to as i64,
                            amount,
                            &note,
                            Self::today(),
                        )
                    }
                }
                5 => {
                    if name.is_empty() {
                        Err(Error::InvalidTransaction("name"))
                    } else {
                        let kind = if window.get_manage_kind_index() == 0 {
                            CategoryKind::Expense
                        } else {
                            CategoryKind::Income
                        };
                        let existing = repo
                            .list_categories(Some(kind))
                            .ok()
                            .and_then(|list| list.into_iter().find(|item| item.id as i32 == id));
                        let sort_order = existing
                            .as_ref()
                            .map(|item| item.sort_order)
                            .unwrap_or_else(|| {
                                repo.list_categories(Some(kind))
                                    .map(|list| list.len() as i64)
                                    .unwrap_or(0)
                            });
                        let payload = NewCategory {
                            name,
                            kind,
                            icon: Self::manage_icon_name(window.get_manage_icon_index(), false),
                            color: Self::manage_color(window.get_manage_color_index(), true),
                            sort_order,
                        };
                        if id > 0 {
                            repo.update_category(id as i64, &payload)
                        } else {
                            repo.insert_category(&payload).map(|_| ())
                        }
                    }
                }
                8 => {
                    if amount <= 0 {
                        Err(Error::InvalidAmount)
                    } else {
                        let option = window.get_manage_option();
                        let start = Self::manage_date(
                            &window.get_manage_day(),
                            &window.get_manage_month(),
                            &window.get_manage_year(),
                        );
                        let end = if option == 3 {
                            Some(start.with_year(start.year() + 1).unwrap_or(start))
                        } else if option == 4 {
                            let custom = Self::manage_date(
                                &window.get_manage_end_day(),
                                &window.get_manage_end_month(),
                                &window.get_manage_end_year(),
                            );
                            Some(if custom < start { start } else { custom })
                        } else {
                            None
                        };
                        let period = match option {
                            0 => Period::Daily,
                            1 => Period::Weekly,
                            2 => Period::Monthly,
                            _ => Period::Custom,
                        };
                        let payload = NewBudget {
                            name: if name.is_empty() {
                                "Anggaran".into()
                            } else {
                                name
                            },
                            amount,
                            period,
                            start_on: start,
                            end_on: end,
                        };
                        let budget_id = if id > 0 {
                            repo.update_budget(id as i64, &payload)?;
                            repo.clear_budget_categories(id as i64)?;
                            id as i64
                        } else {
                            repo.insert_budget(&payload)?
                        };
                        if !window.get_manage_flag() {
                            for choice in window.get_manage_budget_categories().iter() {
                                if choice.detail == "✓" {
                                    repo.add_budget_category(budget_id, choice.id as i64)?;
                                }
                            }
                        }
                        Ok(())
                    }
                }
                10 => {
                    if name.is_empty() || amount <= 0 {
                        Err(Error::InvalidTransaction("target"))
                    } else {
                        let target_date = Self::manage_date(
                            &window.get_manage_day(),
                            &window.get_manage_month(),
                            &window.get_manage_year(),
                        );
                        let goal_id = repo.insert_savings_goal(&NewSavingsGoal {
                            name,
                            target: amount,
                            target_date,
                            color: Self::manage_color(window.get_manage_color_index(), false),
                            note,
                        })?;
                        let initial = Self::manage_value(&window.get_manage_amount_2());
                        if initial > 0 {
                            repo.insert_savings_entry(goal_id, initial, Self::today())?;
                        }
                        Ok(())
                    }
                }
                11 => {
                    if amount <= 0 {
                        Err(Error::InvalidAmount)
                    } else {
                        let date = Self::manage_date(
                            &window.get_manage_day(),
                            &window.get_manage_month(),
                            &window.get_manage_year(),
                        );
                        repo.insert_savings_entry(id as i64, amount, date)
                            .map(|_| ())
                    }
                }
                13 => {
                    let every = Self::manage_value(&window.get_manage_count()).max(1);
                    if amount <= 0 || name.is_empty() {
                        Err(Error::InvalidTransaction("recurring"))
                    } else {
                        let kind = if window.get_manage_kind_index() == 0 {
                            Kind::Expense
                        } else {
                            Kind::Income
                        };
                        let unit = match window.get_manage_option() {
                            0 => RecurringUnit::Day,
                            1 => RecurringUnit::Week,
                            3 => RecurringUnit::Year,
                            _ => RecurringUnit::Month,
                        };
                        let next_on = Self::manage_date(
                            &window.get_manage_day(),
                            &window.get_manage_month(),
                            &window.get_manage_year(),
                        );
                        let end_on = if window.get_manage_flag() {
                            None
                        } else {
                            let end = Self::manage_date(
                                &window.get_manage_end_day(),
                                &window.get_manage_end_month(),
                                &window.get_manage_end_year(),
                            );
                            Some(if end < next_on { next_on } else { end })
                        };
                        let mode = if window.get_manage_mode() == 1 {
                            RecurringMode::Auto
                        } else {
                            RecurringMode::Remind
                        };
                        let category_id = {
                            let selected = window.get_manage_selected();
                            if selected >= 0 {
                                Some(selected as i64)
                            } else {
                                None
                            }
                        };
                        let wallet_id = {
                            let selected = window.get_manage_selected_2();
                            if selected >= 0 {
                                Some(selected as i64)
                            } else {
                                None
                            }
                        };
                        let payload = NewRecurring {
                            name,
                            wallet_id,
                            category_id,
                            kind,
                            amount,
                            to_wallet_id: None,
                            note: String::new(),
                            every,
                            unit,
                            next_on,
                            end_on,
                            mode,
                        };
                        if id > 0 {
                            repo.update_recurring(id as i64, &payload)
                        } else {
                            repo.insert_recurring(&payload).map(|_| ())
                        }
                    }
                }
                15 => {
                    let wallet_id = window.get_manage_selected();
                    if wallet_id < 0 || amount == 0 {
                        Err(Error::InvalidAmount)
                    } else {
                        adjust_wallet_balance(&repo, wallet_id as i64, amount, &note, Self::today())
                            .map(|_| ())
                    }
                }
                _ => Ok(()),
            })();
            drop(repo);
            if let Err(error) = result {
                show_notice(window, &format!("Gagal menyimpan: {error}"));
                return;
            }
            window.set_manage_sheet_open(false);
            match kind {
                1 | 4 | 15 => {
                    self.render_wallets(window);
                    self.refresh(window);
                }
                5 => {
                    self.render_categories(window);
                    self.refresh(window);
                }
                8 => self.render_budgets(window),
                10 | 11 => self.render_savings(window),
                13 => self.render_recurring(window),
                _ => {}
            }
            let message = match kind {
                1 => "Dompet tersimpan".to_string(),
                4 => format!("Transfer {} berhasil", format_rupiah(amount)),
                5 => "Kategori tersimpan".to_string(),
                8 => "Anggaran tersimpan".to_string(),
                10 => "Target tabungan dibuat".to_string(),
                11 => "Setoran tersimpan".to_string(),
                13 => "Transaksi rutin tersimpan".to_string(),
                15 => "Saldo disesuaikan".to_string(),
                _ => "Tersimpan".to_string(),
            };
            notice(window, &message);
        }

        pub fn set_savings_filter(&self, window: &MainWindow, index: i32) {
            window.set_manage_savings_filter(index);
            self.render_savings(window);
        }

        pub fn manage_kind_changed(&self, window: &MainWindow, index: i32) {
            window.set_manage_kind_index(index);
            if window.get_settings_page() == 4 {
                self.render_categories(window);
            } else if window.get_settings_page() == 7 {
                self.render_recurring(window);
            }
        }
    }

    pub fn amount_font_scale(value: &str) -> f32 {
        let length = value.chars().count().max(9) as f32;
        (9.0 / length).clamp(0.4, 1.0)
    }

    pub fn set_amount(window: &MainWindow, value: &str) {
        window.set_form_amount(SharedString::from(value));
        window.set_amount_font_scale(amount_font_scale(value));
        window.set_amount_caret(value.len() as i32);
    }

    pub fn month_length(year: i32, month: u32) -> u32 {
        let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
            return 30;
        };
        let next = first + chrono::Duration::days(32);
        NaiveDate::from_ymd_opt(next.year(), next.month(), 1)
            .unwrap_or(first)
            .signed_duration_since(first)
            .num_days() as u32
    }

    pub fn calendar_cells(year: i32, month: u32) -> Vec<i32> {
        let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
            return vec![0; 42];
        };
        let mut cells = vec![0; first.weekday().num_days_from_monday() as usize];
        for day in 1..=month_length(year, month) {
            cells.push(day as i32);
        }
        while cells.len() % 7 != 0 {
            cells.push(0);
        }
        cells
    }

    pub fn month_label(year: i32, month: u32) -> String {
        format!("{} {}", MONTHS[(month - 1) as usize], year)
    }

    pub fn format_amount_input(value: &str) -> String {
        let digits: String = value
            .chars()
            .filter(|ch| ch.is_ascii_digit())
            .take(19)
            .collect();
        let digits = digits.trim_start_matches('0');
        let digits = if digits.is_empty() { "0" } else { digits };
        let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                grouped.push('.');
            }
            grouped.push(digit);
        }
        grouped
    }

    const CALC_MIN: [f64; 11] = [0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 18.0, 40.0, 0.0, 5_000.0];
    const CALC_MAX: [f64; 11] = [
        2_000_000.0,
        20.0,
        20.0,
        100_000_000.0,
        10_000_000.0,
        20.0,
        40.0,
        80.0,
        100.0,
        5.0,
        100_000.0,
    ];
    const CALC_DEFAULT: [f64; 11] = [
        150_000.0,
        3.0,
        5.0,
        5_000_000.0,
        1_000_000.0,
        8.0,
        10.0,
        30.0,
        75.0,
        1.0,
        30_000.0,
    ];

    fn calc_index(index: i32) -> usize {
        usize::try_from(index)
            .unwrap_or_default()
            .min(CALC_MIN.len() - 1)
    }

    fn bounded_calc_value(index: i32, value: f64) -> f64 {
        let slot = calc_index(index);
        if value.is_finite() {
            value.clamp(CALC_MIN[slot], CALC_MAX[slot])
        } else {
            CALC_DEFAULT[slot]
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn calc_text(index: i32, value: f64) -> String {
        if index == 9 && value.fract() != 0.0 {
            format!("{value:.1}")
        } else {
            format!("{}", value.round() as i64)
        }
    }

    fn read_calc_value(window: &MainWindow, index: i32) -> f64 {
        let text = match index {
            0 => window.get_calc_value_0(),
            1 => window.get_calc_value_1(),
            2 => window.get_calc_value_2(),
            3 => window.get_calc_value_3(),
            4 => window.get_calc_value_4(),
            5 => window.get_calc_value_5(),
            6 => window.get_calc_value_6(),
            7 => window.get_calc_value_7(),
            8 => window.get_calc_value_8(),
            9 => window.get_calc_value_9(),
            10 => window.get_calc_value_10(),
            _ => SharedString::new(),
        };
        text.parse::<f64>()
            .unwrap_or(CALC_DEFAULT[calc_index(index)])
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]
    fn write_calc_field(window: &MainWindow, index: i32, value: f64, update_slider: bool) {
        let value = bounded_calc_value(index, value);
        let text = SharedString::from(calc_text(index, value));
        match index {
            0 => {
                window.set_calc_value_0(text);
                if update_slider {
                    window.set_calc_slider_0(value as f32);
                }
            }
            1 => {
                window.set_calc_value_1(text);
                if update_slider {
                    window.set_calc_slider_1(value as f32);
                }
            }
            2 => {
                window.set_calc_value_2(text);
                if update_slider {
                    window.set_calc_slider_2(value as f32);
                }
            }
            3 => {
                window.set_calc_value_3(text);
                if update_slider {
                    window.set_calc_slider_3(value as f32);
                }
            }
            4 => {
                window.set_calc_value_4(text);
                if update_slider {
                    window.set_calc_slider_4(value as f32);
                }
            }
            5 => {
                window.set_calc_value_5(text);
                if update_slider {
                    window.set_calc_slider_5(value as f32);
                }
            }
            6 => {
                window.set_calc_value_6(text);
                if update_slider {
                    window.set_calc_slider_6(value as f32);
                }
            }
            7 => {
                window.set_calc_value_7(text);
                if update_slider {
                    window.set_calc_slider_7(value as f32);
                }
            }
            8 => {
                window.set_calc_value_8(text);
                if update_slider {
                    window.set_calc_slider_8(value as f32);
                }
            }
            9 => {
                window.set_calc_value_9(text);
                if update_slider {
                    window.set_calc_slider_9(value as f32);
                }
            }
            10 => {
                window.set_calc_value_10(text);
                if update_slider {
                    window.set_calc_slider_10(value as f32);
                }
            }
            _ => {}
        }
    }

    pub fn open_calculator(window: &MainWindow, kind: i32) {
        window.set_calc_kind(kind);
        window.set_calc_calculated(false);
        window.set_calc_sheet_open(true);
    }

    fn clean_calc_text(index: i32, text: &str) -> String {
        if index == 9 {
            text.chars()
                .filter(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == ',')
                .take(12)
                .collect::<String>()
                .replace(',', ".")
        } else {
            text.chars()
                .filter(|ch| ch.is_ascii_digit())
                .take(12)
                .collect()
        }
    }

    pub fn calc_text_edited(window: &MainWindow, index: i32, text: &str) {
        let cleaned = clean_calc_text(index, text);
        window.set_calc_calculated(false);
        if cleaned.is_empty() {
            return;
        }
        let parsed = cleaned
            .parse::<f64>()
            .unwrap_or(CALC_DEFAULT[calc_index(index)]);
        write_calc_field(window, index, parsed, true);
    }

    pub fn calc_slider_changed(window: &MainWindow, index: i32, value: f32) {
        write_calc_field(window, index, f64::from(value), false);
        window.set_calc_calculated(false);
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]
    pub fn run_calculator(window: &MainWindow) {
        let values: Vec<f64> = (0..11)
            .map(|index| read_calc_value(window, index))
            .collect();
        let rows: Vec<CalcResult> = match window.get_calc_kind() {
            0 => {
                let input = SubscriptionInput::new(
                    values[0].round() as i64,
                    values[1].round() as i32,
                    values[2].round() as i32,
                );
                let result = subscriptions(input);
                vec![
                    CalcResult {
                        label: "Biaya per Bulan".into(),
                        value: format_rupiah(result.monthly_total).into(),
                    },
                    CalcResult {
                        label: "Biaya per Tahun".into(),
                        value: format_rupiah(result.annual).into(),
                    },
                    CalcResult {
                        label: format!("Total {} Tahun", input.years).into(),
                        value: format_rupiah(result.lifetime).into(),
                    },
                ]
            }
            1 => {
                let result = compound(CompoundInput::new(
                    values[3].round() as i64,
                    values[4].round() as i64,
                    values[5],
                    values[6].round() as i32,
                ));
                vec![
                    CalcResult {
                        label: "Total Modal".into(),
                        value: format_rupiah(result.capital).into(),
                    },
                    CalcResult {
                        label: "Nilai Akhir".into(),
                        value: format_rupiah(result.future).into(),
                    },
                    CalcResult {
                        label: "Keuntungan Bunga".into(),
                        value: format_rupiah(result.gain).into(),
                    },
                ]
            }
            2 => {
                let result = age(AgeInput::new(
                    values[7].round() as i32,
                    values[8].round() as i32,
                ));
                vec![
                    CalcResult {
                        label: "Usia Saat Ini".into(),
                        value: format!("{} Tahun", result.current).into(),
                    },
                    CalcResult {
                        label: "Sisa Waktu".into(),
                        value: format!("{} Tahun", result.remaining).into(),
                    },
                    CalcResult {
                        label: "Hidup Terpakai".into(),
                        value: format!("{}%", result.used_percent).into(),
                    },
                ]
            }
            3 => {
                let result = smoking(SmokingInput::new(values[9], values[10].round() as i64));
                vec![
                    CalcResult {
                        label: "Biaya per Hari".into(),
                        value: format_rupiah(result.daily).into(),
                    },
                    CalcResult {
                        label: "Biaya per Tahun".into(),
                        value: format_rupiah(result.annual).into(),
                    },
                    CalcResult {
                        label: "Uang Terbakar 10 Tahun".into(),
                        value: format_rupiah(result.ten_years).into(),
                    },
                    CalcResult {
                        label: "Hari Hidup Hilang".into(),
                        value: format!("{} Hari", result.days_lost).into(),
                    },
                ]
            }
            _ => Vec::new(),
        };
        let longest = rows
            .iter()
            .map(|row| row.value.as_str().len())
            .max()
            .unwrap_or(0);
        let font_scale = if longest > 18 {
            0.8
        } else if longest > 16 {
            0.9
        } else {
            1.0
        };
        window.set_calc_result_font_scale(font_scale);
        window.set_calc_results(ModelRc::new(VecModel::from(rows)));
        window.set_calc_calculated(true);
    }

    pub fn show_notice(window: &MainWindow, message: &str) {
        window.invoke_show_notice(SharedString::from(message));
    }

    fn safe_model_detail(detail: &str) -> String {
        let lower = detail.to_ascii_lowercase();
        let markers = [
            "qwen",
            "glm",
            "whisper",
            "ggml",
            "gguf",
            "onnx",
            "paddle",
            "vosk",
            "sherpa",
            "llama",
            "deepseek",
            "gpt",
            "claude",
            "gemini",
            ".bin",
            ".so",
            ".txt",
            "/",
            "os error",
            "no such file",
            "directory",
            "permission denied",
        ];
        if markers.iter().any(|marker| lower.contains(marker)) {
            return "Berkas model belum lengkap. Unduh ulang model pada fitur ini.".to_string();
        }
        detail.chars().take(160).collect()
    }

    fn append_assistant_token(window: &MainWindow, index: usize, token: &str) {
        let model = window.get_assistant_messages();
        if let Some(messages) = model.as_any().downcast_ref::<VecModel<AssistantMessage>>() {
            if index < messages.row_count() {
                let mut row = messages.row_data(index).unwrap_or(AssistantMessage {
                    sender: 0,
                    tone: 0,
                    text: "".into(),
                });
                let mut text = row.text.to_string();
                text.push_str(token);
                row.text = text.into();
                messages.set_row_data(index, row);
            }
            window.set_assistant_scroll_tick(window.get_assistant_scroll_tick() + 1);
        }
    }

    fn finish_assistant_answer(window: &MainWindow, index: usize, result: Result<(), String>) {
        window.set_assistant_busy(false);
        let model = window.get_assistant_messages();
        if let Some(messages) = model.as_any().downcast_ref::<VecModel<AssistantMessage>>() {
            if index < messages.row_count() {
                let mut row = messages.row_data(index).unwrap_or(AssistantMessage {
                    sender: 0,
                    tone: 0,
                    text: "".into(),
                });
                if let Err(error) = result {
                    let detail = safe_model_detail(&error);
                    row.text = format!("Gagal menjawab: {detail}").into();
                } else if row.text.trim().is_empty() {
                    row.text = "Jawaban dihentikan.".into();
                }
                #[cfg(debug_assertions)]
                eprintln!("CATURO_ASSISTANT_ANSWER: {}", row.text);
                messages.set_row_data(index, row);
            }
            window.set_assistant_scroll_tick(window.get_assistant_scroll_tick() + 1);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn model_errors_never_reveal_model_identity() {
            let samples = [
                "File model tidak ada: /data/user/0/id.caturo.tahap1a/files/ocr/det.onnx",
                "Model whisper gagal dimuat: ggml-small-q5_1.bin",
                "Model gagal dimuat: qwen2.5-1.5b-instruct-q4_k_m.gguf",
                "Checksum glm-4-9b.gguf tidak sesuai",
                "Folder model tidak dibaca: No such file or directory (os error 2)",
            ];
            for sample in samples {
                let safe = safe_model_detail(sample).to_ascii_lowercase();
                for leaked in [
                    "qwen",
                    "glm",
                    "whisper",
                    "ggml",
                    "gguf",
                    "onnx",
                    "det.",
                    "rec.",
                    "/",
                    "os error",
                    "no such file",
                ] {
                    assert!(!safe.contains(leaked), "bocor '{leaked}' pada: {safe}");
                }
            }
            assert_eq!(
                safe_model_detail("Ruang penyimpanan tidak cukup"),
                "Ruang penyimpanan tidak cukup"
            );
        }

        #[test]
        fn amount_input_groups_thousands_and_keeps_digits_only() {
            assert_eq!(format_amount_input("1500000"), "1.500.000");
            assert_eq!(format_amount_input("25000"), "25.000");
            assert_eq!(format_amount_input("abc12!x"), "12");
            assert_eq!(format_amount_input(""), "0");
            assert_eq!(format_amount_input("000"), "0");
            assert_eq!(
                format_amount_input("123456789012345678901234567890"),
                "1.234.567.890.123.456.789"
            );
        }

        #[test]
        fn amount_font_shrinks_for_long_numbers() {
            assert_eq!(amount_font_scale("0"), 1.0);
            assert_eq!(amount_font_scale("1.500.000"), 1.0);
            assert!(amount_font_scale("12.345.678.900.000") < 1.0);
            assert!(amount_font_scale("123456789012345678901234567890") >= 0.4);
        }

        #[test]
        fn calendar_cells_align_to_week_rows() {
            let cells = calendar_cells(2026, 12);
            assert_eq!(cells.len() % 7, 0);
            assert_eq!(cells.iter().position(|&day| day == 1), Some(1));
            assert_eq!(cells.iter().filter(|&&day| day > 0).count(), 31);
            assert_eq!(month_length(2026, 12), 31);
        }

        #[test]
        fn calendar_cells_cover_short_february() {
            let cells = calendar_cells(2026, 2);
            assert_eq!(cells.iter().filter(|&&day| day > 0).count(), 28);
            assert_eq!(month_label(2026, 12), "Desember 2026");
        }

        #[test]
        fn calculator_inputs_are_clamped_before_reaching_core() {
            assert_eq!(bounded_calc_value(0, -5.0), 0.0);
            assert_eq!(bounded_calc_value(0, 9_000_000.0), 2_000_000.0);
            assert_eq!(bounded_calc_value(5, -2.0), 0.0);
            assert_eq!(bounded_calc_value(5, 99.0), 20.0);
            assert_eq!(bounded_calc_value(9, f64::NAN), 1.0);
            assert_eq!(calc_text(0, 150_000.0), "150000");
            assert_eq!(calc_text(9, 0.5), "0.5");
        }

        #[test]
        fn manage_date_clamps_invalid_values() {
            assert_eq!(
                Controller::manage_date("31", "2", "2026"),
                NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()
            );
            assert_eq!(
                Controller::manage_date("99", "13", "bukan"),
                NaiveDate::from_ymd_opt(Local::now().year(), 12, 31).unwrap()
            );
        }

        #[test]
        fn manage_money_and_style_helpers() {
            assert_eq!(Controller::manage_value("Rp 1.500.000"), 1_500_000);
            assert_eq!(Controller::manage_value("abc"), 0);
            assert_eq!(
                Controller::manage_amount_text(25_000),
                SharedString::from("25000")
            );
            assert_eq!(Controller::manage_icon_name(5, true), "clock");
            assert_eq!(Controller::manage_icon_name(0, false), "card");
            assert_eq!(Controller::manage_color(0, false), "#38a3a5");
            for wallet in [true, false] {
                for index in 0..6 {
                    assert_eq!(
                        Controller::manage_icon_index(
                            &Controller::manage_icon_name(index, wallet),
                            wallet
                        ),
                        index
                    );
                }
            }
            assert_eq!(Controller::manage_icon_index("card", true), 1);
            assert_eq!(Controller::manage_icon_index("sliders", false), 1);
            assert_eq!(Controller::manage_icon_index("transfer", false), 5);
            assert_eq!(Controller::manage_icon_index("tidak-ada", true), 0);
            assert_eq!(Controller::manage_color(0, true), "#ff9f68");
            assert_eq!(Controller::manage_color_index("#FF9F68", true), 0);
            assert_eq!(Controller::manage_color_index("#38a3a5", false), 0);
        }

        #[test]
        fn calculator_text_input_keeps_empty_and_normalizes_packs() {
            assert_eq!(clean_calc_text(0, ""), "");
            assert_eq!(clean_calc_text(0, "abc12!x"), "12");
            assert_eq!(clean_calc_text(5, "8,5"), "85");
            assert_eq!(clean_calc_text(9, "1,5"), "1.5");
            assert_eq!(clean_calc_text(9, "0"), "0");
        }

        #[test]
        fn pin_input_accepts_six_digits_and_masks_them() {
            assert_eq!(Controller::normalize_pin_input("ab1c2!3456789"), "123456");
            assert_eq!(Controller::normalize_pin_input("12"), "12");
            assert_eq!(Controller::pin_mask(0), "");
            assert_eq!(Controller::pin_mask(3), "•••");
            assert_eq!(Controller::pin_mask(6).chars().count(), 6);
        }

        #[test]
        fn csv_preview_summary_uses_rupiah_totals() {
            let preview = CsvPreview {
                total_rows: 4,
                valid_rows: 3,
                problems: Vec::new(),
                income: 500_000,
                expense: 25_000,
            };
            assert_eq!(
                Controller::csv_summary_text(&preview),
                "4 baris dibaca · 3 baris valid · Pemasukan Rp 500.000 · Pengeluaran Rp 25.000"
            );
        }

        #[test]
        fn voice_draft_prefills_manual_form() {
            let (income, amount, category, note) =
                Controller::voice_draft_fields("jual nasi bungkus lima belas ribu");
            assert!(income);
            assert_eq!(amount, "15.000");
            assert_eq!(category, "Penjualan");
            assert_eq!(note, "Jual nasi bungkus");

            let (income, amount, _, note) = Controller::voice_draft_fields("beli bensin 25rb");
            assert!(!income);
            assert_eq!(amount, "25.000");
            assert_eq!(note, "Beli bensin");

            let (_, amount, _, _) = Controller::voice_draft_fields("beli kopi");
            assert_eq!(amount, "0");
        }

        #[test]
        fn receipt_draft_prefills_manual_form() {
            let (income, amount, category, note, date) = Controller::receipt_draft_fields(
                "INDOMARET\n20/12/2026\nTOTAL 45.000\nTUNAI 50.000\nKEMBALI 5.000",
            );
            assert!(!income);
            assert_eq!(amount, "45.000");
            assert_eq!(category, "Belanja & Hiburan");
            assert_eq!(note, "INDOMARET");
            assert_eq!(date, NaiveDate::from_ymd_opt(2026, 12, 20));

            let (_, amount, _, _, date) = Controller::receipt_draft_fields("TOKO\nSUBTOTAL 90.000");
            assert_eq!(amount, "0");
            assert_eq!(date, None);
        }

        #[test]
        fn user_name_greeting_uses_normalized_name() {
            assert_eq!(Controller::greeting_for_name("  Rofal  "), "Halo, Rofal");
            assert_eq!(Controller::greeting_for_name(""), "");
            assert_eq!(Controller::greeting_for_name("  \n "), "");
            assert_eq!(
                Controller::greeting_for_name(&"A".repeat(40)),
                format!("Halo, {}", "A".repeat(24))
            );
        }

        #[test]
        fn daily_reminder_status_and_balance_preference_persist() {
            let repo = Repository::in_memory().unwrap();
            let controller = Controller::new(repo, String::new());
            controller.set_daily_reminder_status(true, "25 Desember 2026".into());
            assert!(controller.daily_reminder_granted.load(Ordering::Relaxed));
            assert_eq!(
                controller.daily_reminder_last.lock().unwrap().as_str(),
                "25 Desember 2026"
            );
            controller.set_balance_hidden_preference(true);
            assert_eq!(
                controller
                    .repo
                    .lock()
                    .unwrap()
                    .get_setting("balance_hidden_on_start")
                    .unwrap()
                    .as_deref(),
                Some("1")
            );
            controller.set_balance_hidden_preference(false);
            assert_eq!(
                controller
                    .repo
                    .lock()
                    .unwrap()
                    .get_setting("balance_hidden_on_start")
                    .unwrap()
                    .as_deref(),
                Some("0")
            );
        }

        #[test]
        fn short_hold_is_discarded() {
            assert!(Controller::should_discard_hold(0));
            assert!(Controller::should_discard_hold(399));
            assert!(!Controller::should_discard_hold(400));
            assert!(!Controller::should_discard_hold(1_200));
        }

        #[test]
        fn notification_events_become_drafts_only_for_selected_packages() {
            let repo = Repository::in_memory().unwrap();
            let controller = Controller::new(repo, String::new());
            {
                let repo = controller.repo.lock().unwrap();
                repo.set_notification_packages(&["id.bca".to_string()])
                    .unwrap();
                repo.insert_notification_event(
                    "id.bca",
                    "BCA",
                    "Pembayaran QRIS Rp 25.000 ke Kopi Kenangan",
                    "2026-12-22 10:00:00",
                )
                .unwrap();
                repo.insert_notification_event(
                    "id.promo",
                    "Promo",
                    "Pembayaran Rp 99.000 ke Toko",
                    "2026-12-22 10:01:00",
                )
                .unwrap();
            }
            // Nonaktif secara default: peristiwa dibuang tanpa membuat draf.
            {
                let repo = controller.repo.lock().unwrap();
                assert!(!repo.notification_enabled().unwrap());
                assert_eq!(Controller::process_notification_events(&repo), 0);
                assert!(repo.list_notification_drafts().unwrap().is_empty());
                repo.set_notification_enabled(true).unwrap();
                repo.insert_notification_event(
                    "id.bca",
                    "BCA",
                    "Pembayaran QRIS Rp 25.000 ke Kopi Kenangan",
                    "2026-12-22 10:02:00",
                )
                .unwrap();
                repo.insert_notification_event(
                    "id.promo",
                    "Promo",
                    "Pembayaran Rp 99.000 ke Toko",
                    "2026-12-22 10:03:00",
                )
                .unwrap();
                assert_eq!(Controller::process_notification_events(&repo), 1);
                let drafts = repo.list_notification_drafts().unwrap();
                assert_eq!(drafts.len(), 1);
                assert_eq!(drafts[0].package, "id.bca");
                assert_eq!(drafts[0].amount, 25_000);
                assert_eq!(drafts[0].kind, Kind::Expense);
                assert_eq!(drafts[0].category, "Makan & Minum");
            }
        }
    }
}

#[cfg(target_os = "android")]
mod android_ui {
    use super::*;
    use crate::data::{
        Controller, calc_slider_changed, calc_text_edited, open_calculator, run_calculator,
        show_notice,
    };
    use caturo_core::Repository;
    use slint::{ModelRc, VecModel};
    use std::sync::atomic::Ordering;
    use std::sync::{Mutex, OnceLock};

    static WINDOW: OnceLock<Mutex<Option<slint::Weak<MainWindow>>>> = OnceLock::new();
    static CONTROLLER: OnceLock<Mutex<Option<Controller>>> = OnceLock::new();
    static APP: OnceLock<slint::android::AndroidApp> = OnceLock::new();

    fn voice_press_start(
        window: &MainWindow,
        controller: &Controller,
        app: &slint::android::AndroidApp,
        for_chat: bool,
    ) {
        if window.get_voice_busy() || window.get_voice_listening() {
            return;
        }
        if controller.is_llm_running() {
            show_notice(window, "Tunggu jawaban asisten selesai");
            return;
        }
        if !for_chat {
            if !window.get_form_open() {
                controller.open_form(window);
            } else {
                controller.close_form_modes(window);
            }
        }
        controller
            .voice_chat_target
            .store(for_chat, Ordering::SeqCst);
        let granted = java_static_bool(app, "micPermissionGranted").unwrap_or(false);
        if granted {
            if controller.voice_begin_press() {
                controller.begin_listening(window);
                if for_chat {
                    window.set_assistant_voice_holding(true);
                }
                java_static_void(app, "startRecord");
            }
        } else {
            java_static_void(app, "requestMic");
            show_notice(window, "Meminta izin mikrofon…");
        }
    }

    fn voice_press_end(
        window: &MainWindow,
        controller: &Controller,
        app: &slint::android::AndroidApp,
    ) {
        if !controller.voice_is_pressed() {
            return;
        }
        let for_chat = controller.voice_chat_target.load(Ordering::SeqCst);
        let held = controller.voice_hold_ms();
        let discard = Controller::should_discard_hold(held);
        controller.voice_end_press(discard);
        if for_chat {
            window.set_assistant_voice_holding(false);
        }
        java_static_void(app, "stopRecord");
        if discard {
            controller.voice_reset(window);
            show_notice(window, "Tahan sedikit lebih lama");
        }
    }

    fn voice_press_abort(
        window: &MainWindow,
        controller: &Controller,
        app: &slint::android::AndroidApp,
    ) {
        if !controller.voice_is_pressed() {
            return;
        }
        let for_chat = controller.voice_chat_target.swap(false, Ordering::SeqCst);
        controller.voice_cancel_press();
        if for_chat {
            window.set_assistant_voice_holding(false);
        }
        java_static_void(app, "stopRecord");
        controller.voice_reset(window);
    }

    fn dispatch(action: impl FnOnce(&MainWindow, &Controller) + Send + 'static) {
        let (Some(weak), Some(controller)) = (
            WINDOW
                .get()
                .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone())),
            CONTROLLER
                .get()
                .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone())),
        ) else {
            return;
        };
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(window) = weak.upgrade() {
                action(&window, &controller);
            }
        });
    }

    fn java_static_string(app: &slint::android::AndroidApp, method: &str) -> Option<String> {
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let value = env.call_static_method(class, method, "()Ljava/lang/String;", &[])?;
            let object = value.l()?;
            let text = unsafe { jni::objects::JString::from_raw(object.as_raw()) };
            let value = env.get_string(&text)?;
            Ok::<String, jni::errors::Error>(value.to_string_lossy().into_owned())
        })();
        std::mem::forget(activity);
        result.ok()
    }

    fn java_static_string_array(app: &slint::android::AndroidApp, method: &str) -> Vec<String> {
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok();
        let Some(vm) = vm else {
            return Vec::new();
        };
        let Ok(mut env) = vm.attach_current_thread() else {
            return Vec::new();
        };
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let value = env.call_static_method(class, method, "()[Ljava/lang/String;", &[])?;
            let array = unsafe { jni::objects::JObjectArray::from_raw(value.l()?.as_raw()) };
            let mut items = Vec::new();
            for index in 0..env.get_array_length(&array)? {
                let item = env.get_object_array_element(&array, index)?;
                let text = unsafe { jni::objects::JString::from_raw(item.as_raw()) };
                items.push(env.get_string(&text)?.to_string_lossy().into_owned());
            }
            Ok::<Vec<String>, jni::errors::Error>(items)
        })();
        std::mem::forget(activity);
        result.unwrap_or_default()
    }

    fn java_static_string_arg(
        app: &slint::android::AndroidApp,
        method: &str,
        argument: &str,
    ) -> Option<String> {
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let text = env.new_string(argument)?;
            let value = env.call_static_method(
                class,
                method,
                "(Ljava/lang/String;)Ljava/lang/String;",
                &[jni::objects::JValue::Object(&text)],
            )?;
            let object = value.l()?;
            let text = unsafe { jni::objects::JString::from_raw(object.as_raw()) };
            Ok::<String, jni::errors::Error>(env.get_string(&text)?.to_string_lossy().into_owned())
        })();
        std::mem::forget(activity);
        result.ok()
    }

    fn device_date(app: &slint::android::AndroidApp) -> Option<String> {
        java_static_string(app, "dateText")
    }

    fn files_dir(app: &slint::android::AndroidApp) -> Option<String> {
        java_static_string(app, "filesDir")
    }

    fn java_static_void(app: &slint::android::AndroidApp, method: &str) {
        let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else {
            return;
        };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            env.call_static_method(class, method, "()V", &[])
        })();
        std::mem::forget(activity);
        if let Err(error) = result {
            eprintln!("Gagal memanggil {method}: {error}");
        }
    }

    fn java_static_int_arg(app: &slint::android::AndroidApp, method: &str, value: i32) {
        let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else {
            return;
        };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            env.call_static_method(class, method, "(I)V", &[jni::objects::JValue::Int(value)])
        })();
        std::mem::forget(activity);
        if let Err(error) = result {
            eprintln!("Gagal memanggil {method}: {error}");
        }
    }

    fn java_static_bool(app: &slint::android::AndroidApp, method: &str) -> Option<bool> {
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let value = env.call_static_method(class, method, "()Z", &[])?;
            value.z()
        })();
        std::mem::forget(activity);
        result.ok()
    }

    fn create_backup_document(app: &slint::android::AndroidApp, source: &str) {
        let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else {
            return;
        };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let value = env.new_string(source)?;
            env.call_static_method(
                class,
                "createBackup",
                "(Ljava/lang/String;)V",
                &[jni::objects::JValue::Object(&value)],
            )
        })();
        std::mem::forget(activity);
        if let Err(error) = result {
            eprintln!("Gagal membuat dokumen cadangan: {error}");
        }
    }

    fn share_text(app: &slint::android::AndroidApp, subject: &str, text: &str) {
        let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else {
            return;
        };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let subject_value = env.new_string(subject)?;
            let text_value = env.new_string(text)?;
            let subject_object: &jni::objects::JObject<'_> = &subject_value;
            let text_object: &jni::objects::JObject<'_> = &text_value;
            env.call_static_method(
                class,
                "shareReport",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                &[
                    jni::objects::JValue::Object(subject_object),
                    jni::objects::JValue::Object(text_object),
                ],
            )
        })();
        std::mem::forget(activity);
        if let Err(error) = result {
            eprintln!("Gagal membagikan laporan: {error}");
        }
    }

    fn finish_activity(app: slint::android::AndroidApp) {
        app.clone().run_on_java_main_thread(Box::new(move || {
            let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else {
                return;
            };
            let Ok(mut env) = vm.attach_current_thread() else {
                return;
            };
            let raw = app.activity_as_ptr() as jni::sys::jobject;
            let activity = unsafe { jni::objects::JObject::from_raw(raw) };
            let _ = env.call_method(&activity, "finish", "()V", &[]);
            std::mem::forget(activity);
        }));
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onImageSelected(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        path: jni::objects::JString<'_>,
        files_dir: jni::objects::JString<'_>,
    ) {
        let image_path = env
            .get_string(&path)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        let directory = env
            .get_string(&files_dir)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            if !window.get_form_open() || image_path.is_empty() {
                return;
            }
            controller.scan_receipt(window, image_path, directory, show_notice);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onAudioReady(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        path: jni::objects::JString<'_>,
        files_dir: jni::objects::JString<'_>,
    ) {
        let wav_path = env
            .get_string(&path)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        let directory = env
            .get_string(&files_dir)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            if controller.voice_take_discard() {
                controller.voice_chat_target.store(false, Ordering::SeqCst);
                window.set_assistant_voice_holding(false);
                return;
            }
            if (window.get_form_open() || controller.voice_chat_target.load(Ordering::SeqCst))
                && !wav_path.is_empty()
            {
                controller.transcribe_voice(window, wav_path, directory, show_notice);
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onMicPermission(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        granted: bool,
    ) {
        dispatch(move |window, controller| {
            controller.voice_permission(window, granted);
            if granted {
                show_notice(window, "Izin diberikan. Tahan mikrofon untuk bicara.");
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onSttStatus(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        message: jni::objects::JString<'_>,
    ) {
        let value = env
            .get_string(&message)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            if let Some(reason) = value.strip_prefix("ERROR: ") {
                controller.voice_end_press(true);
                if controller.voice_chat_target.swap(false, Ordering::SeqCst) {
                    window.set_assistant_voice_holding(false);
                    show_notice(window, "Gagal merekam");
                } else {
                    controller.voice_failure(window, "Gagal merekam", reason);
                }
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onVoiceUtterance(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        text: jni::objects::JString<'_>,
    ) {
        let value = env
            .get_string(&text)
            .map(|string| string.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            controller.open_voice(window);
            controller.apply_voice_draft(window, &value, show_notice);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onVoiceAudio(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        path: jni::objects::JString<'_>,
        files_dir: jni::objects::JString<'_>,
    ) {
        let wav_path = env
            .get_string(&path)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        let directory = env
            .get_string(&files_dir)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            if wav_path.is_empty() {
                return;
            }
            controller.open_voice(window);
            controller.transcribe_voice(window, wav_path, directory, show_notice);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onCsvSelected(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        value: jni::objects::JString<'_>,
    ) {
        let path = env
            .get_string(&value)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            if let Some(reason) = path.strip_prefix("ERROR: ") {
                show_notice(window, &format!("Gagal memilih CSV: {reason}"));
                return;
            }
            match std::fs::read_to_string(&path) {
                Ok(text) => controller.load_csv_preview(window, &text, show_notice),
                Err(_) => show_notice(window, "Gagal membaca file CSV"),
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onBackupSelected(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        value: jni::objects::JString<'_>,
    ) {
        let path = env
            .get_string(&value)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            if let Some(reason) = path.strip_prefix("ERROR: ") {
                show_notice(window, &format!("Gagal memilih cadangan: {reason}"));
                return;
            }
            controller.apply_backup(window, &path, show_notice);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onBackupExported(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        value: jni::objects::JString<'_>,
    ) {
        let message = env
            .get_string(&value)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            controller.backup_export_notice(window, &message, show_notice);
        });
    }

    fn java_static_long(app: &slint::android::AndroidApp, method: &str) -> i64 {
        let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else {
            return 0;
        };
        let mut env = match vm.attach_current_thread() {
            Ok(env) => env,
            Err(_) => return 0,
        };
        let raw = app.activity_as_ptr() as jni::sys::jobject;
        let activity = unsafe { jni::objects::JObject::from_raw(raw) };
        let result = (|| {
            let class = env.get_object_class(&activity)?;
            let value = env.call_static_method(class, method, "()J", &[])?;
            value.j()
        })();
        std::mem::forget(activity);
        result.unwrap_or(0)
    }

    fn load_notification_context(
        app: &slint::android::AndroidApp,
        controller: &data::Controller,
        window: &MainWindow,
    ) {
        let mut labels: Vec<(String, String)> = java_static_string_array(app, "installedPackages")
            .into_iter()
            .filter_map(|entry| {
                let (name, package) = entry.split_once('|')?;
                Some((name.trim().to_string(), package.trim().to_string()))
            })
            .collect();
        let known: Vec<String> = labels.iter().map(|(_, package)| package.clone()).collect();
        for package in controller.notification_package_names() {
            if !known.contains(&package) {
                let name = java_static_string_arg(app, "appLabel", &package)
                    .unwrap_or_else(|| package.clone());
                labels.push((name, package));
            }
        }
        let granted = java_static_bool(app, "notificationAccessGranted").unwrap_or(false);
        controller.set_notification_context(window, labels, granted);
    }

    fn available_bytes(app: &slint::android::AndroidApp) -> i64 {
        java_static_long(app, "availableBytes")
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onAssistantAsk(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        question: jni::objects::JString<'_>,
    ) {
        let value = env
            .get_string(&question)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            window.set_active_tab(1);
            controller.send_assistant(window, &value, show_notice);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onNotificationDraftReady(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
    ) {
        dispatch(move |window, controller| {
            controller.drain_notification_events(window);
            if let Some(app) = APP.get() {
                load_notification_context(app, controller, window);
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onDailyReminderShown(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
    ) {
        dispatch(move |window, controller| {
            let granted = APP
                .get()
                .and_then(|app| java_static_bool(app, "dailyReminderGranted"))
                .unwrap_or(false);
            let last = APP
                .get()
                .and_then(|app| java_static_string(app, "dailyReminderLastShown"))
                .unwrap_or_default();
            controller.set_daily_reminder_status(granted, last);
            controller.refresh_daily_reminder(window);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onDailyReminderPermission(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        granted: bool,
    ) {
        dispatch(move |window, controller| {
            let last = APP
                .get()
                .and_then(|app| java_static_string(app, "dailyReminderLastShown"))
                .unwrap_or_default();
            controller.set_daily_reminder_status(granted, last);
            controller.refresh_daily_reminder(window);
            if window.get_settings_page() == 12 {
                show_notice(
                    window,
                    if granted {
                        "Notifikasi harian diaktifkan"
                    } else {
                        "Izin notifikasi tidak diberikan"
                    },
                );
            }
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onMotionPreferenceChanged(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
    ) {
        let reduced = APP
            .get()
            .and_then(|app| java_static_bool(app, "reducedMotion"))
            .unwrap_or(false);
        dispatch(move |window, _controller| {
            window.global::<Motion>().set_reduced_motion(reduced);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onModelDownloadProgress(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        kind: jni::sys::jint,
        percent: jni::sys::jint,
    ) {
        dispatch(move |window, controller| {
            controller.model_download_progress(window, kind, percent);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onModelDownloadDone(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        kind: jni::sys::jint,
        ok: bool,
        message: jni::objects::JString<'_>,
    ) {
        let value = env
            .get_string(&message)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        let free = APP.get().map(|app| available_bytes(app)).unwrap_or(0);
        dispatch(move |window, controller| {
            controller.model_download_finished(window, kind, ok, &value, free, show_notice);
        });
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onBiometricResult(
        mut env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        success: bool,
        value: jni::objects::JString<'_>,
    ) {
        let message = env
            .get_string(&value)
            .map(|text| text.to_string_lossy().into_owned())
            .unwrap_or_default();
        dispatch(move |window, controller| {
            if success {
                controller.reset_after_biometric(window, show_notice);
            } else if message != "Batal" && !message.is_empty() {
                window.set_pin_error(message.clone().into());
            }
        });
    }

    pub fn run(app: slint::android::AndroidApp) {
        let directory = files_dir(&app).unwrap_or_default();
        let database = if directory.is_empty() {
            "caturo.sqlite3".to_string()
        } else {
            format!("{directory}/caturo.sqlite3")
        };
        let repo = Repository::open(&database).expect("cannot open caturo database");
        let controller = Controller::new(repo, directory);

        let window = MainWindow::new().unwrap();
        let _ = APP.set(app.clone());
        window
            .global::<Motion>()
            .set_reduced_motion(java_static_bool(&app, "reducedMotion").unwrap_or(false));
        window.set_date_text(device_date(&app).unwrap_or_default().into());
        controller
            .set_biometric_available(java_static_bool(&app, "biometricAvailable").unwrap_or(false));
        let _ = WINDOW.set(Mutex::new(Some(window.as_weak())));
        let _ = CONTROLLER.set(Mutex::new(Some(controller.clone())));

        let exit_app = app.clone();
        window.on_exit_app(move || finish_activity(exit_app.clone()));

        let today = Controller::today();
        Controller::set_report_date(&window, 1, today);
        Controller::set_report_date(&window, 2, today);
        controller.refresh(&window);
        controller.drain_notification_events(&window);
        load_notification_context(&app, &controller, &window);
        controller.refresh_model_statuses(&window, available_bytes(&app));
        window.set_assistant_messages(ModelRc::new(VecModel::from(vec![
            AssistantMessage {
                sender: 0,
                tone: 0,
                text: "Halo! Aku asisten caturo. Cerita soal keuangan usahamu, nanti aku bantu lihat polanya. 😊".into(),
            },
        ])));
        controller.check_pin_lock(&window);
        controller.load_user_name(&window);
        controller.load_balance_hidden_preference(&window);
        controller.set_daily_reminder_status(
            java_static_bool(&app, "dailyReminderGranted").unwrap_or(false),
            java_static_string(&app, "dailyReminderLastShown").unwrap_or_default(),
        );
        controller.refresh_daily_reminder(&window);

        let notice = |window: &MainWindow, message: &str| show_notice(window, message);

        window.on_request_refresh({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.refresh(&window);
                }
            }
        });
        window.on_toggle_balance({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    let hidden = !window.get_balance_hidden();
                    window.set_balance_hidden(hidden);
                    controller.set_balance_hidden_preference(hidden);
                }
            }
        });
        window.on_open_form({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_form(&window);
                }
            }
        });
        window.on_open_voice({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_voice(&window);
                }
            }
        });
        window.on_voice_press({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    voice_press_start(&window, &controller, &app, false);
                }
            }
        });
        window.on_voice_release({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    voice_press_end(&window, &controller, &app);
                }
            }
        });
        window.on_voice_cancel({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    voice_press_abort(&window, &controller, &app);
                }
            }
        });
        window.on_voice_manual({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.close_form_modes(&window);
                }
            }
        });
        window.on_voice_retry({
            let app = app.clone();
            move || java_static_void(&app, "requestMic")
        });
        window.on_voice_app_settings({
            let app = app.clone();
            move || java_static_void(&app, "openAppSettings")
        });
        window.on_assistant_voice_press({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    voice_press_start(&window, &controller, &app, true);
                }
            }
        });
        window.on_assistant_voice_release({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    voice_press_end(&window, &controller, &app);
                }
            }
        });
        window.on_assistant_voice_cancel({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    voice_press_abort(&window, &controller, &app);
                }
            }
        });
        window.on_open_scan({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_scan(&window);
                }
            }
        });
        window.on_scan_manual({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.scan_manual(&window);
                }
            }
        });
        window.on_scan_retry({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_scan(&window);
                }
            }
        });
        window.on_scan_camera({
            let app = app.clone();
            move || java_static_void(&app, "takePhoto")
        });
        window.on_scan_gallery({
            let app = app.clone();
            move || java_static_void(&app, "pickPhoto")
        });
        window.on_close_form({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    if window.get_voice_listening() {
                        controller.voice_cancel_press();
                        java_static_void(&app, "stopRecord");
                    }
                    controller.close_form_modes(&window);
                    window.set_form_open(false);
                }
            }
        });
        window.on_form_kind_changed({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |income| {
                if let Some(window) = window_weak.upgrade() {
                    controller.load_categories(&window, income);
                }
            }
        });
        window.on_pick_category({
            let window_weak = window.as_weak();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    window.set_category_sheet_open(true);
                }
            }
        });
        window.on_select_category({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.select_category(&window, id);
                }
            }
        });
        window.on_pick_wallet({
            let window_weak = window.as_weak();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    window.set_wallet_sheet_open(true);
                }
            }
        });
        window.on_select_wallet({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.select_wallet(&window, id);
                }
            }
        });
        window.on_set_today({
            let window_weak = window.as_weak();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    Controller::set_today(&window);
                }
            }
        });
        window.on_pick_date({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_date_picker(&window);
                }
            }
        });
        window.on_calendar_shift({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |delta| {
                if let Some(window) = window_weak.upgrade() {
                    controller.shift_calendar(&window, delta);
                }
            }
        });
        window.on_calendar_pick({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |day| {
                if let Some(window) = window_weak.upgrade() {
                    controller.pick_calendar_day(&window, day);
                }
            }
        });
        window.on_amount_edited({
            let window_weak = window.as_weak();
            move |text| {
                if let Some(window) = window_weak.upgrade() {
                    let formatted = data::format_amount_input(&text);
                    data::set_amount(&window, &formatted);
                }
            }
        });
        window.on_save_transaction({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let widget_app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.save(&window, &notice);
                    java_static_void(&widget_app, "refreshWidget");
                }
            }
        });
        window.on_delete_transaction({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let widget_app = app.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.delete(&window, id, &notice);
                    java_static_void(&widget_app, "refreshWidget");
                }
            }
        });
        window.on_confirm_delete_transaction({
            let window_weak = window.as_weak();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    Controller::confirm_delete_transaction(&window, id);
                }
            }
        });
        window.on_edit_transaction({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.edit(&window, id);
                }
            }
        });
        window.on_open_all({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.refresh(&window);
                    window.set_all_sheet_open(true);
                }
            }
        });
        window.on_refresh_report({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.refresh_report(&window);
                }
            }
        });
        window.on_set_report_period({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |index| {
                if let Some(window) = window_weak.upgrade() {
                    controller.set_report_period(&window, index);
                }
            }
        });
        window.on_report_shift({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |delta| {
                if let Some(window) = window_weak.upgrade() {
                    controller.report_shift(&window, delta);
                }
            }
        });
        window.on_select_report_wallet({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.select_report_wallet(&window, id);
                }
            }
        });
        window.on_pick_report_date({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |target| {
                if let Some(window) = window_weak.upgrade() {
                    controller.pick_report_date(&window, target);
                }
            }
        });
        window.on_open_report_filter({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |kind| {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_report_filter(&window, kind);
                }
            }
        });
        window.on_select_report_filter({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.select_report_filter(&window, id);
                }
            }
        });
        window.on_export_report_csv({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.export_report_csv(&window, &notice);
                }
            }
        });
        window.on_share_report({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let share_app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    let text = controller.share_report_text(&window);
                    share_text(&share_app, "Laporan Keuangan Caturo", &text);
                    show_notice(&window, "Laporan siap dibagikan");
                }
            }
        });

        window.on_open_calculator({
            let window_weak = window.as_weak();
            move |kind| {
                if let Some(window) = window_weak.upgrade() {
                    open_calculator(&window, kind);
                }
            }
        });
        window.on_calc_text_edited({
            let window_weak = window.as_weak();
            move |index, text| {
                if let Some(window) = window_weak.upgrade() {
                    calc_text_edited(&window, index, &text);
                }
            }
        });
        window.on_calc_slider_changed({
            let window_weak = window.as_weak();
            move |index, value| {
                if let Some(window) = window_weak.upgrade() {
                    calc_slider_changed(&window, index, value);
                }
            }
        });
        window.on_run_calculator({
            let window_weak = window.as_weak();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    run_calculator(&window);
                }
            }
        });

        window.on_open_settings({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_settings(&window);
                }
            }
        });
        window.on_settings_back({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.settings_back(&window);
                }
            }
        });
        window.on_close_settings({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.close_settings(&window);
                }
            }
        });
        window.on_open_manage({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |page| {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_manage(&window, page);
                }
            }
        });
        window.on_open_manage_sheet({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |kind, id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_manage_sheet(&window, kind, id);
                }
            }
        });
        window.on_manage_open_picker({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |target| {
                if let Some(window) = window_weak.upgrade() {
                    controller.manage_open_picker(&window, target);
                }
            }
        });
        window.on_manage_pick({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id, target| {
                if let Some(window) = window_weak.upgrade() {
                    controller.manage_pick(&window, id, target);
                }
            }
        });
        window.on_manage_toggle({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.manage_toggle(&window, id);
                }
            }
        });
        window.on_manage_move({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id, direction| {
                if let Some(window) = window_weak.upgrade() {
                    controller.manage_move(&window, id, direction);
                }
            }
        });
        window.on_manage_secondary({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.manage_secondary(&window, id, &notice);
                }
            }
        });
        window.on_manage_save({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.manage_save(&window, &notice);
                }
            }
        });
        window.on_set_savings_filter({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |index| {
                if let Some(window) = window_weak.upgrade() {
                    controller.set_savings_filter(&window, index);
                }
            }
        });
        window.on_manage_kind_changed({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |index| {
                if let Some(window) = window_weak.upgrade() {
                    controller.manage_kind_changed(&window, index);
                }
            }
        });

        window.on_open_security({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_security(&window);
                }
            }
        });
        window.on_open_pin_sheet({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |mode| {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_pin_sheet(&window, mode);
                }
            }
        });
        window.on_pin_edited({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |text| {
                if let Some(window) = window_weak.upgrade() {
                    controller.pin_edited(&window, &text);
                }
            }
        });
        window.on_pin_submit({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.pin_submit(&window, &notice);
                }
            }
        });
        window.on_import_csv({
            let app = app.clone();
            move || java_static_void(&app, "pickCsv")
        });
        window.on_confirm_csv_import({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.confirm_csv_import(&window, &notice);
                }
            }
        });
        window.on_export_backup({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            let app = app.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    if let Some(source) = controller.export_backup_file(&window, &notice) {
                        create_backup_document(&app, &source);
                    }
                }
            }
        });
        window.on_restore_backup({
            let app = app.clone();
            move || java_static_void(&app, "pickBackup")
        });
        window.on_clear_data({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.clear_local_data(&window, &notice);
                }
            }
        });
        window.on_biometric_setup({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.biometric_setup(&window, &notice);
                }
            }
        });
        window.on_unlock_pin({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            let notice = notice.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.pin_unlock(&window, &notice);
                }
            }
        });
        window.on_unlock_biometric({
            let app = app.clone();
            move || java_static_void(&app, "authenticateBiometric")
        });

        window.on_assistant_send({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |text| {
                if let Some(window) = window_weak.upgrade() {
                    controller.send_assistant(&window, &text, show_notice);
                }
            }
        });
        window.on_assistant_stop({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.stop_assistant(&window);
                }
            }
        });
        window.on_download_model({
            let app = app.clone();
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |kind| {
                if let Some(window) = window_weak.upgrade() {
                    if controller.begin_model_download(&window, kind, show_notice) {
                        java_static_int_arg(&app, "downloadModel", kind);
                    }
                }
            }
        });

        window.on_open_notifications({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_notifications(&window);
                }
            }
        });
        window.on_notif_toggle({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.toggle_notification_enabled(&window);
                }
            }
        });
        window.on_notif_open_settings({
            let app = app.clone();
            move || java_static_void(&app, "openNotificationSettings")
        });
        window.on_notif_open_app_picker({
            let window_weak = window.as_weak();
            let app = app.clone();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    load_notification_context(&app, &controller, &window);
                    window.set_notif_app_sheet_open(true);
                }
            }
        });
        window.on_notif_toggle_app({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |index| {
                if let Some(window) = window_weak.upgrade() {
                    controller.toggle_notification_package(&window, index);
                }
            }
        });
        window.on_notif_remove_app({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |index| {
                if let Some(window) = window_weak.upgrade() {
                    controller.remove_notification_package(&window, index);
                }
            }
        });
        window.on_notif_use_draft({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.apply_notification_draft(&window, id, show_notice);
                }
            }
        });
        window.on_notif_discard_draft({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.discard_notification_draft(&window, id);
                }
            }
        });
        window.on_notif_close_app_picker({
            let window_weak = window.as_weak();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    window.set_notif_app_sheet_open(false);
                }
            }
        });
        window.on_save_user_name({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |name| {
                if let Some(window) = window_weak.upgrade() {
                    controller.save_user_name(&window, &name, show_notice);
                }
            }
        });
        window.on_open_user_name_sheet({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_user_name_sheet(&window);
                }
            }
        });
        window.on_open_inbox({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_inbox(&window);
                }
            }
        });
        window.on_request_daily_reminder({
            let app = app.clone();
            move || java_static_void(&app, "requestDailyReminder")
        });
        window.on_open_notification_permission_settings({
            let app = app.clone();
            move || java_static_void(&app, "openNotificationPermissionSettings")
        });
        window.on_open_transfer({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_transfer(&window);
                }
            }
        });
        window.on_open_display({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_display(&window);
                }
            }
        });
        window.on_open_about({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.open_about(&window);
                }
            }
        });

        window.run().unwrap();
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app.clone()).unwrap();
    android_ui::run(app);
}
