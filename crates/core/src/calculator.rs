//! Rumus kalkulator Realita. Murni, tanpa database, tanpa UI, tanpa state.
//! Uang selalu i64 Rupiah; f64 hanya dipakai untuk persentase dan perpangkatan.

pub const SUBSCRIPTION_MONTHLY_RANGE: (i64, i64) = (0, 2_000_000);
pub const SUBSCRIPTION_COUNT_RANGE: (i32, i32) = (1, 20);
pub const SUBSCRIPTION_YEARS_RANGE: (i32, i32) = (1, 20);
pub const COMPOUND_INITIAL_RANGE: (i64, i64) = (0, 100_000_000);
pub const COMPOUND_MONTHLY_RANGE: (i64, i64) = (0, 10_000_000);
pub const COMPOUND_RATE_RANGE: (f64, f64) = (0.0, 20.0);
pub const COMPOUND_YEARS_RANGE: (i32, i32) = (1, 40);
pub const AGE_CURRENT_RANGE: (i32, i32) = (18, 80);
pub const AGE_EXPECTANCY_RANGE: (i32, i32) = (40, 100);
pub const SMOKING_PACKS_RANGE: (f64, f64) = (0.0, 5.0);
pub const SMOKING_PRICE_RANGE: (i64, i64) = (5_000, 100_000);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionInput {
    pub monthly: i64,
    pub count: i32,
    pub years: i32,
}

impl SubscriptionInput {
    pub fn new(monthly: i64, count: i32, years: i32) -> Self {
        Self {
            monthly: monthly.clamp(SUBSCRIPTION_MONTHLY_RANGE.0, SUBSCRIPTION_MONTHLY_RANGE.1),
            count: count.clamp(SUBSCRIPTION_COUNT_RANGE.0, SUBSCRIPTION_COUNT_RANGE.1),
            years: years.clamp(SUBSCRIPTION_YEARS_RANGE.0, SUBSCRIPTION_YEARS_RANGE.1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionResult {
    pub monthly_total: i64,
    pub annual: i64,
    pub lifetime: i64,
}

pub fn subscriptions(input: SubscriptionInput) -> SubscriptionResult {
    let monthly_total = input.monthly.saturating_mul(i64::from(input.count));
    let annual = monthly_total.saturating_mul(12);
    let lifetime = annual.saturating_mul(i64::from(input.years));
    SubscriptionResult {
        monthly_total,
        annual,
        lifetime,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompoundInput {
    pub initial: i64,
    pub monthly: i64,
    pub annual_rate: f64,
    pub years: i32,
}

impl CompoundInput {
    pub fn new(initial: i64, monthly: i64, annual_rate: f64, years: i32) -> Self {
        Self {
            initial: initial.clamp(COMPOUND_INITIAL_RANGE.0, COMPOUND_INITIAL_RANGE.1),
            monthly: monthly.clamp(COMPOUND_MONTHLY_RANGE.0, COMPOUND_MONTHLY_RANGE.1),
            annual_rate: clamp_float(annual_rate, COMPOUND_RATE_RANGE),
            years: years.clamp(COMPOUND_YEARS_RANGE.0, COMPOUND_YEARS_RANGE.1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompoundResult {
    pub capital: i64,
    pub future: i64,
    pub gain: i64,
}

pub fn compound(input: CompoundInput) -> CompoundResult {
    let months = input.years * 12;
    let capital = input
        .initial
        .saturating_add(input.monthly.saturating_mul(i64::from(months)));
    let monthly_rate = input.annual_rate / 100.0 / 12.0;
    let future = if monthly_rate == 0.0 {
        capital
    } else {
        let growth = (1.0 + monthly_rate).powi(months);
        let interest = to_f64(input.initial) * growth
            + to_f64(input.monthly) * ((growth - 1.0) / monthly_rate);
        round_i64(interest).max(capital)
    };
    CompoundResult {
        capital,
        future,
        gain: future.saturating_sub(capital),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgeInput {
    pub current: i32,
    pub expectancy: i32,
}

impl AgeInput {
    pub fn new(current: i32, expectancy: i32) -> Self {
        Self {
            current: current.clamp(AGE_CURRENT_RANGE.0, AGE_CURRENT_RANGE.1),
            expectancy: expectancy.clamp(AGE_EXPECTANCY_RANGE.0, AGE_EXPECTANCY_RANGE.1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgeResult {
    pub current: i32,
    pub expectancy: i32,
    pub remaining: i32,
    pub used_percent: i32,
}

pub fn age(input: AgeInput) -> AgeResult {
    let remaining = (input.expectancy - input.current).max(0);
    let used = f64::from(input.current) / f64::from(input.expectancy) * 100.0;
    AgeResult {
        current: input.current,
        expectancy: input.expectancy,
        remaining,
        used_percent: round_i64(used).clamp(0, 100) as i32,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmokingInput {
    pub packs_per_day: f64,
    pub pack_price: i64,
}

impl SmokingInput {
    pub fn new(packs_per_day: f64, pack_price: i64) -> Self {
        Self {
            packs_per_day: clamp_float(packs_per_day, SMOKING_PACKS_RANGE),
            pack_price: pack_price.clamp(SMOKING_PRICE_RANGE.0, SMOKING_PRICE_RANGE.1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmokingResult {
    pub daily: i64,
    pub annual: i64,
    pub ten_years: i64,
    pub days_lost: i64,
}

pub fn smoking(input: SmokingInput) -> SmokingResult {
    let daily = round_i64(input.packs_per_day * to_f64(input.pack_price));
    let annual = daily.saturating_mul(365);
    SmokingResult {
        daily,
        annual,
        ten_years: annual.saturating_mul(10),
        days_lost: round_i64(input.packs_per_day * 0.14 * 365.0 * 10.0),
    }
}

#[allow(clippy::cast_precision_loss, clippy::cast_sign_loss)]
fn to_f64(value: i64) -> f64 {
    value as f64
}

fn clamp_float(value: f64, (min, max): (f64, f64)) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
fn round_i64(value: f64) -> i64 {
    if value.is_finite() {
        value.round() as i64
    } else {
        i64::MAX
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subscription_matches_design_defaults() {
        let result = subscriptions(SubscriptionInput::new(150_000, 3, 5));
        assert_eq!(result.monthly_total, 450_000);
        assert_eq!(result.annual, 5_400_000);
        assert_eq!(result.lifetime, 27_000_000);
    }

    #[test]
    fn input_fields_are_clamped_for_display_labels() {
        let input = SubscriptionInput::new(9_000_000, 99, 99);
        assert_eq!(input.monthly, 2_000_000);
        assert_eq!(input.count, 20);
        assert_eq!(input.years, 20);
        let compound = CompoundInput::new(-1, -1, -1.0, -1);
        assert_eq!(compound.initial, 0);
        assert_eq!(compound.monthly, 0);
        assert_eq!(compound.annual_rate, 0.0);
        assert_eq!(compound.years, 1);
    }

    #[test]
    fn subscription_clamps_out_of_range_inputs() {
        let low = subscriptions(SubscriptionInput::new(-1, 0, -5));
        assert_eq!(low.monthly_total, 0);
        assert_eq!(low.annual, 0);
        assert_eq!(low.lifetime, 0);
        let high = subscriptions(SubscriptionInput::new(9_000_000, 99, 99));
        assert_eq!(high.monthly_total, 40_000_000);
        assert_eq!(high.annual, 480_000_000);
        assert_eq!(high.lifetime, 9_600_000_000);
    }

    #[test]
    fn compound_zero_interest_has_no_gain() {
        let result = compound(CompoundInput::new(5_000_000, 1_000_000, 0.0, 10));
        assert_eq!(result.capital, 125_000_000);
        assert_eq!(result.future, 125_000_000);
        assert_eq!(result.gain, 0);
    }

    #[test]
    fn compound_matches_design_defaults() {
        let result = compound(CompoundInput::new(5_000_000, 1_000_000, 8.0, 10));
        assert_eq!(result.capital, 125_000_000);
        assert_eq!(result.future, 194_044_236);
        assert_eq!(result.gain, 69_044_236);
    }

    #[test]
    fn compound_clamps_out_of_range_inputs() {
        let low = compound(CompoundInput::new(-5_000_000, -1_000_000, -8.0, -1));
        assert_eq!(low.capital, 0);
        assert_eq!(low.future, 0);
        assert_eq!(low.gain, 0);
        let high = compound(CompoundInput::new(999_999_999, 999_999_999, 999.0, 999));
        assert_eq!(high.capital, 100_000_000 + 10_000_000 * 480);
        assert!(high.future > high.capital);
        assert_eq!(high.gain, high.future - high.capital);
    }

    #[test]
    fn compound_handles_non_finite_rate() {
        let result = compound(CompoundInput::new(1_000_000, 0, f64::NAN, 1));
        assert_eq!(result.future, 1_000_000);
        assert_eq!(result.gain, 0);
    }

    #[test]
    fn age_matches_design_defaults() {
        let result = age(AgeInput::new(30, 75));
        assert_eq!(result.current, 30);
        assert_eq!(result.remaining, 45);
        assert_eq!(result.used_percent, 40);
    }

    #[test]
    fn age_when_current_exceeds_expectancy() {
        let result = age(AgeInput::new(90, 40));
        assert_eq!(result.current, 80);
        assert_eq!(result.expectancy, 40);
        assert_eq!(result.remaining, 0);
        assert_eq!(result.used_percent, 100);
    }

    #[test]
    fn age_clamps_out_of_range_inputs() {
        let result = age(AgeInput::new(10, 200));
        assert_eq!(result.current, 18);
        assert_eq!(result.remaining, 82);
        assert_eq!(result.used_percent, 18);
    }

    #[test]
    fn smoking_matches_design_defaults() {
        let result = smoking(SmokingInput::new(1.0, 30_000));
        assert_eq!(result.daily, 30_000);
        assert_eq!(result.annual, 10_950_000);
        assert_eq!(result.ten_years, 109_500_000);
        assert_eq!(result.days_lost, 511);
    }

    #[test]
    fn smoking_handles_zero_and_half_pack() {
        let zero = smoking(SmokingInput::new(0.0, 30_000));
        assert_eq!(zero.daily, 0);
        assert_eq!(zero.annual, 0);
        assert_eq!(zero.ten_years, 0);
        assert_eq!(zero.days_lost, 0);
        let half = smoking(SmokingInput::new(0.5, 30_000));
        assert_eq!(half.daily, 15_000);
        assert_eq!(half.days_lost, 256);
    }

    #[test]
    fn smoking_clamps_out_of_range_inputs() {
        let low = smoking(SmokingInput::new(-1.0, 1));
        assert_eq!(low.daily, 0);
        assert_eq!(low.days_lost, 0);
        let high = smoking(SmokingInput::new(99.0, 999_999));
        assert_eq!(high.daily, 500_000);
        assert_eq!(high.annual, 182_500_000);
    }
}
