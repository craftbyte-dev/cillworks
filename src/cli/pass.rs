//! `cillworks pass`: one boat through the whole flight, and what the pounds did.

use super::{cell, FINDINGS, OK};
use crate::error::Result;
use crate::flight::Flight;
use crate::passage::{Direction, Level};
use crate::traffic;
use crate::units::Style;
use crate::working::Works;
use std::io::Write;

/// What the pass command was asked.
pub(super) struct Args<'a> {
    pub boat: &'a str,
    pub direction: Direction,
    pub start: Level,
    pub careless: bool,
    pub json: bool,
    pub style: Style,
    pub locks: bool,
    pub make_up: Option<f64>,
    pub svg: Option<&'a std::path::Path>,
}

pub(super) fn run(out: &mut dyn Write, flight: &Flight, a: &Args) -> Result<i32> {
    let Args {
        boat,
        direction,
        start,
        careless,
        json,
        style,
        locks,
        make_up,
        svg,
    } = *a;
    let boat = traffic::boat(boat, boat)?;
    let mut works = Works::new(flight, start)?;
    let before = works.depths();
    let p = works.pass_with(&boat, direction, !careless);
    let run_down = make_up.map_or(0.0, |m| works.make_up(m));
    if let Some(path) = svg {
        let doc = crate::svg::long_section_with(flight, Some(&p.lowest));
        std::fs::write(path, doc)
            .map_err(|e| crate::error::Error::Io(format!("{}: {e}", path.display())))?;
    }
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
    say!(out, "  from the top pound    {}", style.volume(p.from_top));
    say!(out, "  to the bottom pound   {}", style.volume(p.to_bottom));
    if run_down > 0.0 {
        say!(out, "  run down after her  {}", style.volume(run_down));
    }
    say!(out, "");
    say!(
        out,
        "{} {:>10} {:>10} {:>10}",
        cell("pound", 18),
        "before",
        "lowest",
        "spilt"
    );
    for (r, reach) in flight.reaches().iter().enumerate() {
        say!(
            out,
            "{} {:>10} {:>10} {:>10}",
            cell(&reach.pound.name, 18),
            style.length(before[r]),
            style.length(p.lowest[r]),
            style.volume(p.spilt[r])
        );
    }
    if locks {
        say!(out, "");
        say!(
            out,
            "{} {:>7} {:>12} {:>12}",
            cell("lock", 18),
            "turned",
            "from above",
            "to below"
        );
        for m in &p.locks {
            say!(
                out,
                "{} {:>7} {:>12} {:>12}",
                cell(&m.lock, 18),
                if m.turned { "yes" } else { "" },
                style.volume(m.from_above),
                style.volume(m.to_below)
            );
        }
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
