//! `cillworks demand`: the summit's water month by month through a year.

use super::OK;
use crate::demand;
use crate::error::{Error, Result};
use crate::spec::File;
use crate::units;
use std::io::Write;

pub(super) fn run(out: &mut dyn Write, file: &File, months: &str, json: bool) -> Result<i32> {
    let w = file
        .water
        .as_ref()
        .ok_or_else(|| Error::File(format!("{} has no [summit] in its file", file.flight.name)))?;
    let boats = demand::parse(months)?;
    let year = demand::year(&w.summit, &boats, &w.plan.ends, w.plan.per_boat)?;
    if json {
        super::emit(out, &crate::report::json(&year))?;
        return Ok(OK);
    }
    say!(out, "A year at the summit of {}", file.flight.name);
    say!(out, "");
    say!(
        out,
        "{:<6} {:>6} {:>12} {:>12} {:>12}",
        "month",
        "boats",
        "lockage",
        "losses",
        "feeders"
    );
    for m in &year {
        say!(
            out,
            "{:<6} {:>6.0} {:>12} {:>12} {:>12}",
            m.month,
            m.boats,
            units::cubic_metres(m.lockage),
            units::cubic_metres(m.losses),
            units::cubic_metres(m.wanted)
        );
    }
    let total = |f: fn(&demand::Month) -> f64| year.iter().map(f).sum::<f64>();
    say!(
        out,
        "{:<6} {:>6.0} {:>12} {:>12} {:>12}",
        "year",
        total(|m| m.boats),
        units::cubic_metres(total(|m| m.lockage)),
        units::cubic_metres(total(|m| m.losses)),
        units::cubic_metres(total(|m| m.wanted))
    );
    let busiest = year
        .iter()
        .max_by(|a, b| a.wanted.total_cmp(&b.wanted))
        .expect("a year has months");
    say!(
        out,
        "The feeders work hardest in {}: {:.0} l/s on average",
        busiest.month,
        busiest.wanted
            / (demand::MONTHS
                .iter()
                .find(|m| m.0 == busiest.month)
                .map_or(30.0, |m| m.1)
                * 86.4)
    );
    Ok(OK)
}
