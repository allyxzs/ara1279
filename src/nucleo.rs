//! Core of ARA 1279 Internal Training Simulator.
//!
//! Simulates one internal training program and three variants of it
//! (conservative / base / optimistic), computing total cost, cost per
//! person, estimated benefit, ROI and payback in months. Pure functions,
//! standard library only, fully offline and deterministic.

/// Inputs for one internal training program. Money values are in a
/// generic currency unit chosen by the user (the simulator never
/// converts currencies).
#[derive(Debug, Clone, PartialEq)]
pub struct Scenario {
    pub name: String,
    /// People taking the training (>= 1).
    pub participants: f64,
    /// Training hours per participant (> 0).
    pub hours: f64,
    /// Facilitator / instructor cost per training hour.
    pub facilitator_rate: f64,
    /// Materials cost per participant.
    pub materials_per_person: f64,
    /// Platform / tooling total cost for the program.
    pub platform_total: f64,
    /// Average hourly cost of a participant (salary + charges).
    pub participant_hourly: f64,
    /// Expected productivity gain, in percent (0..=100).
    pub productivity_gain_pct: f64,
    /// How many months the productivity effect lasts (0..=120).
    pub effect_months: f64,
    /// Working hours per month used to value the gain (default 160).
    pub hours_per_month: f64,
}

/// One computed variant (conservative, base or optimistic).
#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
    pub kind: &'static str, // conservative|base|optimistic
    pub facilitator_cost: f64,
    pub materials_cost: f64,
    pub platform_cost: f64,
    /// Opportunity cost of participant time in training.
    pub participant_time_cost: f64,
    pub total_cost: f64,
    pub cost_per_person: f64,
    pub monthly_benefit: f64,
    pub total_benefit: f64,
    pub net_benefit: f64,
    /// (benefit - cost) / cost * 100; 0 when cost is 0.
    pub roi_pct: f64,
    /// Months until cumulative benefit covers the cost; None when the
    /// monthly benefit is zero (never pays back).
    pub payback_months: Option<f64>,
    pub verdict: &'static str, // strong|positive|marginal|negative
}

#[derive(Debug, Clone, PartialEq)]
pub struct Simulation {
    pub input: Scenario,
    pub variants: Vec<Variant>, // conservative, base, optimistic
}

impl Simulation {
    pub fn base(&self) -> &Variant {
        &self.variants[1]
    }
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn verdict(roi_pct: f64) -> &'static str {
    if roi_pct >= 100.0 {
        "strong"
    } else if roi_pct >= 0.0 {
        "positive"
    } else if roi_pct >= -30.0 {
        "marginal"
    } else {
        "negative"
    }
}

pub fn validate(s: &Scenario) -> Result<(), String> {
    if s.name.trim().is_empty() {
        return Err("scenario without name".into());
    }
    if !(1.0..=1_000_000.0).contains(&s.participants) {
        return Err("participants out of 1..1000000".into());
    }
    if !(0.0 < s.hours && s.hours <= 10_000.0) {
        return Err("hours out of (0..10000]".into());
    }
    for (label, v) in [
        ("facilitator_rate", s.facilitator_rate),
        ("materials_per_person", s.materials_per_person),
        ("platform_total", s.platform_total),
        ("participant_hourly", s.participant_hourly),
    ] {
        if !(0.0..=1e12).contains(&v) {
            return Err(format!("{label} must be >= 0"));
        }
    }
    if !(0.0..=100.0).contains(&s.productivity_gain_pct) {
        return Err("productivity_gain_pct out of 0..100".into());
    }
    if !(0.0..=120.0).contains(&s.effect_months) {
        return Err("effect_months out of 0..120".into());
    }
    if !(1.0..=744.0).contains(&s.hours_per_month) {
        return Err("hours_per_month out of 1..744".into());
    }
    Ok(())
}

/// Compute one variant. Multipliers adjust the direct costs
/// (facilitator + materials + platform), the productivity gain and the
/// effect duration; participant time cost is kept as entered.
fn variant(s: &Scenario, kind: &'static str, direct: f64, gain: f64, effect: f64) -> Variant {
    let facilitator_cost = round2(s.hours * s.facilitator_rate * direct);
    let materials_cost = round2(s.participants * s.materials_per_person * direct);
    let platform_cost = round2(s.platform_total * direct);
    let participant_time_cost = round2(s.participants * s.hours * s.participant_hourly);
    let total_cost = round2(
        facilitator_cost + materials_cost + platform_cost + participant_time_cost,
    );
    let cost_per_person = round2(total_cost / s.participants);
    let monthly_benefit = round2(
        s.participants
            * s.hours_per_month
            * s.participant_hourly
            * (s.productivity_gain_pct * gain)
            / 100.0,
    );
    let total_benefit = round2(monthly_benefit * s.effect_months * effect);
    let net_benefit = round2(total_benefit - total_cost);
    let roi_pct = if total_cost > 0.0 {
        round2(net_benefit / total_cost * 100.0)
    } else {
        0.0
    };
    let payback_months = if monthly_benefit > 0.0 {
        Some(round2(total_cost / monthly_benefit))
    } else {
        None
    };
    Variant {
        kind,
        facilitator_cost,
        materials_cost,
        platform_cost,
        participant_time_cost,
        total_cost,
        cost_per_person,
        monthly_benefit,
        total_benefit,
        net_benefit,
        roi_pct,
        payback_months,
        verdict: verdict(roi_pct),
    }
}

/// Simulate the program in three variants:
/// - conservative: direct costs +15%, gain x0.6, effect x0.75
/// - base: exactly as entered
/// - optimistic: direct costs -10%, gain x1.4, effect x1.25
pub fn simulate(s: &Scenario) -> Result<Simulation, String> {
    validate(s)?;
    Ok(Simulation {
        input: s.clone(),
        variants: vec![
            variant(s, "conservative", 1.15, 0.6, 0.75),
            variant(s, "base", 1.0, 1.0, 1.0),
            variant(s, "optimistic", 0.9, 1.4, 1.25),
        ],
    })
}

/// Deterministic fictional demo program (reference date 2026-12-17).
pub fn demo_scenario() -> Scenario {
    Scenario {
        name: "Customer support onboarding".into(),
        participants: 24.0,
        hours: 16.0,
        facilitator_rate: 180.0,
        materials_per_person: 45.0,
        platform_total: 1200.0,
        participant_hourly: 38.0,
        productivity_gain_pct: 3.0,
        effect_months: 9.0,
        hours_per_month: 160.0,
    }
}

fn variant_json(v: &Variant) -> String {
    let payback = match v.payback_months {
        Some(p) => format!("{p}"),
        None => "null".to_string(),
    };
    format!(
        "{{\"kind\":\"{}\",\"facilitator_cost\":{},\"materials_cost\":{},\"platform_cost\":{},\"participant_time_cost\":{},\"total_cost\":{},\"cost_per_person\":{},\"monthly_benefit\":{},\"total_benefit\":{},\"net_benefit\":{},\"roi_pct\":{},\"payback_months\":{},\"verdict\":\"{}\"}}",
        v.kind,
        v.facilitator_cost,
        v.materials_cost,
        v.platform_cost,
        v.participant_time_cost,
        v.total_cost,
        v.cost_per_person,
        v.monthly_benefit,
        v.total_benefit,
        v.net_benefit,
        v.roi_pct,
        payback,
        v.verdict
    )
}

pub fn summary_json(sim: &Simulation) -> String {
    let s = &sim.input;
    let variants: Vec<String> = sim.variants.iter().map(variant_json).collect();
    format!(
        "{{\"agent\":\"ara1279\",\"date\":\"2026-12-17\",\"input\":{{\"name\":\"{}\",\"participants\":{},\"hours\":{},\"facilitator_rate\":{},\"materials_per_person\":{},\"platform_total\":{},\"participant_hourly\":{},\"productivity_gain_pct\":{},\"effect_months\":{},\"hours_per_month\":{}}},\"base\":{},\"scenarios\":[{}]}}",
        crate::json::escape(&s.name),
        s.participants,
        s.hours,
        s.facilitator_rate,
        s.materials_per_person,
        s.platform_total,
        s.participant_hourly,
        s.productivity_gain_pct,
        s.effect_months,
        s.hours_per_month,
        variant_json(sim.base()),
        variants.join(",")
    )
}
