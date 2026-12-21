slint::include_modules!();

mod data {
    use std::sync::{Arc, Mutex};

    use std::fs;
    use std::path::Path;

    use caturo_core::balance::{cashflow, total_balance, wallet_balance};
    use caturo_core::calculator::{
        AgeInput, CompoundInput, SmokingInput, SubscriptionInput, age, compound, smoking,
        subscriptions,
    };
    use caturo_core::money::{format_rupiah, parse_amount};
    use caturo_core::report::{
        build_report, export_csv, period_label, period_range, shifted_anchor,
    };
    use caturo_core::{
        CategoryKind, Error, Kind, NewTransaction, Period, ReportFilter, Repository, Source,
    };
    use chrono::{Datelike, Local, NaiveDate};
    use slint::{ModelRc, SharedString, VecModel};

    use super::{CalcResult, Choice, IconName, MainWindow, ReportCategory, ReportPoint, TxRow};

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

    #[derive(Clone)]
    pub struct Controller {
        repo: Arc<Mutex<Repository>>,
        files_dir: String,
    }

    impl Controller {
        pub fn new(repo: Repository, files_dir: String) -> Self {
            Self {
                repo: Arc::new(Mutex::new(repo)),
                files_dir,
            }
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
                        format_rupiah(tx.amount.abs())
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

            window.set_balance_text(format_rupiah(balance).into());
            window.set_balance_subtitle(
                format!(
                    "Seluruh dompet • {} {}",
                    MONTHS[(today.month() - 1) as usize],
                    today.year()
                )
                .into(),
            );
            window.set_income_text(format!("+{}", format_rupiah(flow.income)).into());
            window.set_expense_text(format!("-{}", format_rupiah(flow.expense)).into());
            window.set_wallet_name(wallet_name.into());
            window.set_wallet_balance(format_rupiah(wallet_amount).into());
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

        pub fn open_form(&self, window: &MainWindow) {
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

        pub fn edit(&self, window: &MainWindow, id: i32) {
            let Ok(repo) = self.repo.lock() else {
                return;
            };
            let Ok(Some(tx)) = repo.get_transaction(id as i64) else {
                return;
            };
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
                notice(window, "Tanggal tidak valid");
                return;
            };
            if window.get_form_category_id() < 0 {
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
                source: Source::Manual,
                recurring_id: None,
            };
            let result = {
                let Ok(repo) = self.repo.lock() else {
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
                    window.set_form_open(false);
                    self.refresh(window);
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
                Err(error) => notice(window, &format!("Gagal menyimpan: {error}")),
            }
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

    #[cfg(test)]
    mod tests {
        use super::*;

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
        fn calculator_text_input_keeps_empty_and_normalizes_packs() {
            assert_eq!(clean_calc_text(0, ""), "");
            assert_eq!(clean_calc_text(0, "abc12!x"), "12");
            assert_eq!(clean_calc_text(5, "8,5"), "85");
            assert_eq!(clean_calc_text(9, "1,5"), "1.5");
            assert_eq!(clean_calc_text(9, "0"), "0");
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

    fn device_date(app: &slint::android::AndroidApp) -> Option<String> {
        java_static_string(app, "dateText")
    }

    fn files_dir(app: &slint::android::AndroidApp) -> Option<String> {
        java_static_string(app, "filesDir")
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
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onModelSelected(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _value: jni::objects::JString<'_>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onImageSelected(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _path: jni::objects::JString<'_>,
        _files_dir: jni::objects::JString<'_>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onAudioReady(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _path: jni::objects::JString<'_>,
        _files_dir: jni::objects::JString<'_>,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onMicPermission(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _granted: bool,
    ) {
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_id_caturo_tahap1a_MainActivity_onSttStatus(
        _env: jni::JNIEnv<'_>,
        _activity: jni::objects::JObject<'_>,
        _message: jni::objects::JString<'_>,
    ) {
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
        window.set_date_text(device_date(&app).unwrap_or_default().into());

        let exit_app = app.clone();
        window.on_exit_app(move || finish_activity(exit_app.clone()));

        let today = Controller::today();
        Controller::set_report_date(&window, 1, today);
        Controller::set_report_date(&window, 2, today);
        controller.refresh(&window);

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
            move || {
                if let Some(window) = window_weak.upgrade() {
                    let hidden = window.get_balance_hidden();
                    window.set_balance_hidden(!hidden);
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
        window.on_close_form({
            let window_weak = window.as_weak();
            move || {
                if let Some(window) = window_weak.upgrade() {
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
            move || {
                if let Some(window) = window_weak.upgrade() {
                    controller.save(&window, &notice);
                }
            }
        });
        window.on_delete_transaction({
            let window_weak = window.as_weak();
            let controller = controller.clone();
            move |id| {
                if let Some(window) = window_weak.upgrade() {
                    controller.delete(&window, id, &notice);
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

        window.run().unwrap();
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app.clone()).unwrap();
    android_ui::run(app);
}
