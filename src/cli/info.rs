//! `cillworks info`: the flight laid out lock by lock.

use super::{cell, OK};
use crate::error::Result;
use crate::flight::Flight;
use crate::units;
use std::io::Write;

pub(super) fn run(out: &mut dyn Write, flight: &Flight, json: bool) -> Result<i32> {
    if json {
        super::emit(
            out,
            &crate::report::json(&crate::report::FlightRecord::of(flight)),
        )?;
        return Ok(OK);
    }
    let length: f64 = flight.chainage().last().copied().unwrap_or(0.0)
        + flight.steps.last().map_or(0.0, |s| s.lock.chamber.length);
    say!(
        out,
        "{}: {} locks falling {} over {:.1} km",
        flight.name,
        flight.steps.len(),
        units::metres(flight.fall()),
        length / 1000.0
    );
    say!(out, "");
    say!(
        out,
        "{} {:>7} {:>6} {:>6} {:>8}  below",
        cell("lock", 18),
        "length",
        "width",
        "rise",
        "lockful"
    );
    for step in &flight.steps {
        let c = &step.lock.chamber;
        let below = match &step.below {
            Some(r) => format!(
                "{}, {:.0} m long at {:.2} m",
                r.pound.name, r.pound.length, r.level
            ),
            None => "the next chamber of the staircase".to_string(),
        };
        let ponds = match step.lock.ponds.len() {
            0 => String::new(),
            n => format!(" ({n} side pond{})", if n == 1 { "" } else { "s" }),
        };
        say!(
            out,
            "{} {:>7.2} {:>6.2} {:>6.2} {:>8}  {}{}",
            cell(c.name.as_str(), 18),
            c.length,
            c.width,
            c.rise,
            units::cubic_metres(c.lockful()),
            below,
            ponds
        );
    }
    say!(out, "");
    for group in flight.staircases() {
        let first = flight.steps[group[0]].lock.name();
        let last = flight.steps[group[group.len() - 1]].lock.name();
        say!(out, "Staircase of {}: {first} to {last}", group.len());
    }
    say!(
        out,
        "Lockfuls together {}; the largest {}",
        units::cubic_metres(flight.lockfuls()),
        units::cubic_metres(flight.largest_lockful())
    );
    Ok(OK)
}
