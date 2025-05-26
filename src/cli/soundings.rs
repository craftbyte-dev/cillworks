//! `cillworks soundings`: the shoals in a dredging survey.

use super::{FINDINGS, OK};
use crate::boat::KEEL_ROOM;
use crate::error::Result;
use crate::flight::Flight;
use crate::soundings;
use crate::traffic;
use crate::units::{self, Kind};
use std::io::Write;

/// A shoal as JSON.
#[derive(Debug, Clone, serde::Serialize)]
struct ShoalRecord {
    pound: String,
    from_m: f64,
    to_m: f64,
    least_m: f64,
    dredge_m3: f64,
}

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    survey: &str,
    boat: &str,
    target: Option<&str>,
    json: bool,
) -> Result<i32> {
    let survey = soundings::parse(survey)?;
    let boat = traffic::boat(boat, boat)?;
    let need = boat.draught + KEEL_ROOM;
    let target = match target {
        Some(t) => units::parse(t, Kind::Length)?,
        None => need + 0.3,
    };
    let found = soundings::shoals(flight, &survey, &boat, target)?;
    if json {
        let records: Vec<ShoalRecord> = found
            .iter()
            .map(|s| ShoalRecord {
                pound: s.pound.clone(),
                from_m: s.from,
                to_m: s.to,
                least_m: s.least,
                dredge_m3: s.dredge,
            })
            .collect();
        super::emit(out, &crate::report::json(&records))?;
        return Ok(if found.is_empty() { OK } else { FINDINGS });
    }
    say!(
        out,
        "{} soundings in {}, for a {} needing {} under her at the lowest working level",
        survey.len(),
        flight.name,
        boat.name,
        units::metres(need)
    );
    if found.is_empty() {
        say!(out, "No shoals");
        return Ok(OK);
    }
    let total: f64 = found.iter().map(|s| s.dredge).sum();
    for s in &found {
        let place = if s.to > s.from {
            format!("{:.0} m to {:.0} m", s.from, s.to)
        } else {
            format!("at {:.0} m", s.from)
        };
        say!(
            out,
            "  {}: {place}, as little as {}; {} to lift",
            s.pound,
            units::metres(s.least),
            units::cubic_metres(s.dredge)
        );
    }
    say!(
        out,
        "Dredging every shoal to {} at top water level lifts {}",
        units::metres(target),
        units::cubic_metres(total)
    );
    Ok(FINDINGS)
}
