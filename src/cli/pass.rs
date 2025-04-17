//! `cillworks pass`: one boat through the whole flight, and what the pounds did.

use super::{cell, FINDINGS, OK};
use crate::error::Result;
use crate::flight::Flight;
use crate::passage::{Direction, Level};
use crate::traffic;
use crate::units;
use crate::working::Works;
use std::io::Write;

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    boat: &str,
    direction: Direction,
    start: Level,
    careless: bool,
    json: bool,
) -> Result<i32> {
    let boat = traffic::boat(boat, boat)?;
    let mut works = Works::new(flight, start)?;
    let before = works.depths();
    let p = works.pass_with(&boat, direction, !careless);
    if json {
        super::emit(
            out,
            &crate::report::json(&crate::report::PassRecord::of(flight, &p)),
        )?;
        return Ok(if p.warnings.is_empty() { OK } else { FINDINGS });
    }
    say!(
        out,
        "A {} going {} {} with the chambers {}",
        boat.name,
        match direction {
            Direction::Up => "up",
            Direction::Down => "down",
        },
        flight.name,
        match start {
            Level::Full => "full",
            Level::Empty => "empty",
        }
    );
    say!(
        out,
        "  locks turned for her  {} of {}",
        p.turned,
        flight.steps.len()
    );
    say!(
        out,
        "  from the top pound    {}",
        units::cubic_metres(p.from_top)
    );
    say!(
        out,
        "  to the bottom pound   {}",
        units::cubic_metres(p.to_bottom)
    );
    say!(out, "");
    say!(
        out,
        "{} {:>8} {:>8} {:>8}",
        cell("pound", 18),
        "before",
        "lowest",
        "spilt"
    );
    for (r, reach) in flight.reaches().iter().enumerate() {
        say!(
            out,
            "{} {:>8} {:>8} {:>8}",
            cell(&reach.pound.name, 18),
            units::metres(before[r]),
            units::metres(p.lowest[r]),
            units::cubic_metres(p.spilt[r])
        );
    }
    let mut first = true;
    for (i, lock) in flight.locks().enumerate() {
        let levels = works.pond_levels(i);
        if levels.is_empty() {
            continue;
        }
        if first {
            say!(out, "");
            first = false;
        }
        let shown: Vec<String> = levels.iter().map(|y| format!("{y:.2} m")).collect();
        say!(
            out,
            "{} side ponds stand at {} above its lower water",
            lock.name(),
            shown.join(" and ")
        );
    }
    for w in &p.warnings {
        say!(out, "! {w}");
    }
    Ok(if p.warnings.is_empty() { OK } else { FINDINGS })
}
