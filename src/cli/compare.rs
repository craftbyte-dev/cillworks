//! `cillworks compare`: the same day worked each way a flight could be run.

use super::OK;
use crate::error::Result;
use crate::flight::Flight;
use crate::schedule::{self, Arrival, Policy, Settings};
use crate::units;
use std::io::Write;

/// One way of running the flight, and its name.
pub(super) fn ways(base: Settings) -> Vec<(String, Settings)> {
    let mut out = Vec::new();
    for (policy, pname) in [
        (Policy::FirstCome, "first come"),
        (Policy::Ready, "ready boat first"),
    ] {
        for (share, hold, sname) in [
            (0, 0.0, "no sharing"),
            (3, 0.0, "sharing"),
            (3, 300.0, "waiting 5 min to share"),
        ] {
            out.push((
                format!("{pname}, {sname}"),
                Settings {
                    policy,
                    share,
                    hold,
                    ..base
                },
            ));
        }
    }
    out
}

/// One way's day, as a row of the table or a JSON record.
#[derive(Debug, Clone, serde::Serialize)]
pub(super) struct Row {
    pub way: String,
    pub mean_wait_s: f64,
    pub last_s: f64,
    pub turned: usize,
    pub from_top_m3: f64,
}

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    arrivals: &[Arrival],
    base: Settings,
    json: bool,
) -> Result<i32> {
    let mut rows = Vec::new();
    for (way, settings) in ways(base) {
        let day = schedule::run(flight, arrivals, settings)?;
        rows.push(Row {
            way,
            mean_wait_s: day.mean_wait(),
            last_s: day.last(),
            turned: day.turned.iter().sum(),
            from_top_m3: day.from_top,
        });
    }
    if json {
        super::emit(out, &crate::report::json(&rows))?;
        return Ok(OK);
    }
    say!(
        out,
        "{} boats at {}, worked six ways",
        arrivals.len(),
        flight.name
    );
    say!(out, "");
    say!(
        out,
        "{:<40} {:>14} {:>9} {:>7} {:>10}",
        "way",
        "mean wait",
        "last out",
        "turned",
        "from top"
    );
    for r in &rows {
        say!(
            out,
            "{:<40} {:>14} {:>9} {:>7} {:>10}",
            r.way,
            units::minutes(r.mean_wait_s),
            crate::traffic::time_of_day(r.last_s),
            r.turned,
            units::cubic_metres(r.from_top_m3)
        );
    }
    if let Some(best) = rows
        .iter()
        .min_by(|a, b| a.from_top_m3.total_cmp(&b.from_top_m3))
    {
        say!(out, "");
        say!(
            out,
            "Least water from the top: {}, {}",
            best.way,
            units::cubic_metres(best.from_top_m3)
        );
    }
    Ok(OK)
}
