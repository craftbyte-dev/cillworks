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

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    arrivals: &[Arrival],
    base: Settings,
) -> Result<i32> {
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
    let mut best: Option<(f64, String)> = None;
    for (name, settings) in ways(base) {
        let day = schedule::run(flight, arrivals, settings)?;
        let turned: usize = day.turned.iter().sum();
        say!(
            out,
            "{:<40} {:>14} {:>9} {:>7} {:>10}",
            name,
            units::minutes(day.mean_wait()),
            crate::traffic::time_of_day(day.last()),
            turned,
            units::cubic_metres(day.from_top)
        );
        if best.as_ref().is_none_or(|(v, _)| day.from_top < *v) {
            best = Some((day.from_top, name));
        }
    }
    if let Some((v, name)) = best {
        say!(out, "");
        say!(
            out,
            "Least water from the top: {name}, {}",
            units::cubic_metres(v)
        );
    }
    Ok(OK)
}
