//! `cillworks leaks`: the leak past each lock, from a night's level log.

use super::{cell, FINDINGS, OK};
use crate::error::Result;
use crate::flight::Flight;
use crate::gauges;
use crate::losses;
use crate::units::{self, Kind};

/// A fall in mm an hour to a tenth, a nought never signed.
fn mm_an_hour(fall: f64) -> f64 {
    let v = fall * 3_600_000.0;
    if (v * 10.0).round() == 0.0 {
        0.0
    } else {
        v
    }
}

fn lps(v: f64) -> String {
    let v = if (v * 10_000.0).round() == 0.0 {
        0.0
    } else {
        v
    };
    format!("{:.1} l/s", v * 1000.0)
}
use std::io::Write;

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    log: &str,
    lining: &str,
    limit: &str,
    json: bool,
) -> Result<i32> {
    let readings = gauges::parse(log)?;
    let lining = match losses::lining(lining) {
        Some(v) => v,
        None => units::parse(lining, Kind::Length)?,
    };
    let limit = units::parse(limit, Kind::Flow)?;
    let estimates = gauges::leaks(flight, &readings, lining)?;
    if json {
        let records: Vec<crate::report::LeakRecord> = estimates
            .iter()
            .map(crate::report::LeakRecord::of)
            .collect();
        super::emit(out, &crate::report::json(&records))?;
        let worst = gauges::worst(&estimates, limit);
        return Ok(if worst.is_empty() { OK } else { FINDINGS });
    }
    say!(
        out,
        "Leaks in {} from {} readings, seepage taken at {:.0} mm a day",
        flight.name,
        readings.len(),
        lining * 1000.0
    );
    say!(
        out,
        "Pounds with no readings are taken to have held their level."
    );
    say!(out, "");
    say!(
        out,
        "{} {:>10} {:>9} {:>9}",
        cell("lock", 30),
        "fall above",
        "leak",
        "readings"
    );
    for e in &estimates {
        say!(
            out,
            "{} {:>5.1} mm/h {:>9} {:>9}",
            cell(&e.locks, 30),
            mm_an_hour(e.fall),
            lps(e.leak),
            e.readings
        );
    }
    let worst = gauges::worst(&estimates, limit);
    if worst.is_empty() {
        say!(out, "");
        say!(out, "No gates leak more than {}", lps(limit));
        return Ok(OK);
    }
    say!(out, "");
    for e in worst {
        say!(
            out,
            "! {} let by {}, more than {}",
            e.locks,
            lps(e.leak),
            lps(limit)
        );
    }
    Ok(FINDINGS)
}
