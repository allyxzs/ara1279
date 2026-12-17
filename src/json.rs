//! Minimal JSON helpers (no external crates): parse one scenario
//! object, escape strings.

use crate::nucleo::Scenario;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse one scenario object:
/// {"name":"...","participants":24,"hours":16,"facilitator_rate":180,
///  "materials_per_person":45,"platform_total":1200,
///  "participant_hourly":38,"productivity_gain_pct":3,
///  "effect_months":9,"hours_per_month":160}
/// Optional fields: name (default "Training program"),
/// materials_per_person / platform_total (default 0),
/// hours_per_month (default 160).
pub fn parse_scenario(input: &str) -> Result<Scenario, String> {
    if !input.contains('{') {
        return Err("expected a JSON object".into());
    }
    let req = |key: &str| field_num(input, key).ok_or_else(|| format!("missing {key}"));
    Ok(Scenario {
        name: field_str(input, "name").unwrap_or_else(|| "Training program".into()),
        participants: req("participants")?,
        hours: req("hours")?,
        facilitator_rate: req("facilitator_rate")?,
        materials_per_person: field_num(input, "materials_per_person").unwrap_or(0.0),
        platform_total: field_num(input, "platform_total").unwrap_or(0.0),
        participant_hourly: req("participant_hourly")?,
        productivity_gain_pct: req("productivity_gain_pct")?,
        effect_months: req("effect_months")?,
        hours_per_month: field_num(input, "hours_per_month").unwrap_or(160.0),
    })
}
