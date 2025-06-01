//! `cillworks day`: a day of boats through the flight.

use super::{cell, FINDINGS, OK};
use crate::error::Result;
use crate::flight::Flight;
use crate::passage::Direction;
use crate::schedule::{self, Arrival, Settings};
use crate::traffic;
use crate::units;
use std::io::Write;

/// What a day is written as.
pub(super) struct Outputs<'a> {
    pub log: bool,
    pub json: bool,
    pub csv: bool,
    pub svg: Option<&'a std::path::Path>,
    pub section: Option<&'a std::path::Path>,
}

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    arrivals: &[Arrival],
    settings: Settings,
    to: &Outputs,
) -> Result<i32> {
    let Outputs {
        log,
        json,
        csv,
        svg,
        section,
    } = *to;
    let day = schedule::run(flight, arrivals, settings)?;
    if let Some(path) = svg {
        std::fs::write(path, crate::svg::day_chart(flight, &day))
            .map_err(|e| crate::error::Error::Io(format!("{}: {e}", path.display())))?;
    }
    if let Some(path) = section {
        let doc = crate::svg::long_section_with(flight, Some(&day.lowest));
        std::fs::write(path, doc)
            .map_err(|e| crate::error::Error::Io(format!("{}: {e}", path.display())))?;
    }
    let record = crate::report::DayRecord::of(flight, &day);
    let code = if day.warnings.is_empty() {
        OK
    } else {
        FINDINGS
    };
    if csv {
        super::emit(out, &record.boats_csv())?;
        return Ok(code);
    }
    if json {
        super::emit(out, &crate::report::json(&record))?;
        return Ok(code);
    }
    let n = day.logs.len();
    say!(
        out,
        "A day at {}: {n} boats, the last clear at {}",
        flight.name,
        traffic::time_of_day(day.last())
    );
    let longest = day.logs.iter().map(|l| l.waited).fold(0.0, f64::max);
    say!(
        out,
        "  waiting         {} on average, {} at the longest",
        units::minutes(day.mean_wait()),
        units::minutes(longest)
    );
    let through = if n == 0 {
        0.0
    } else {
        day.logs.iter().map(|l| l.through()).sum::<f64>() / n as f64
    };
    say!(
        out,
        "  through         {} on average",
        units::minutes(through)
    );
    let shared = day.logs.iter().filter(|l| l.shared > 0).count();
    say!(out, "  boats sharing   {shared} of {n}");
    let lockful = flight.steps[0].lock.chamber.lockful();
    say!(
        out,
        "  from the top    {}, {:.2} lockfuls a boat",
        units::cubic_metres(day.from_top),
        crate::summit::per_boat(day.from_top, lockful, n)
    );
    let leaked: f64 = day.leaked.iter().sum();
    if leaked > 0.0 {
        say!(
            out,
            "  leaked          {} past the gates",
            units::cubic_metres(leaked)
        );
    }
    if day.pumped > 0.0 {
        // the main adds a tenth to the lift, and the set runs at two thirds
        let pump = crate::summit::BackPump {
            flow: settings.pump,
            head: 1.1 * flight.fall(),
            efficiency: 0.65,
            hours: 0.0,
        };
        let hours = day.pumped / settings.pump / 3600.0;
        say!(
            out,
            "  pumped back     {} to the top, {:.0} kWh",
            units::cubic_metres(day.pumped),
            pump.power() * hours
        );
    }
    if day.run_down > 0.0 {
        say!(
            out,
            "  run down        {} from the top to pounds that fell too low",
            units::cubic_metres(day.run_down)
        );
    }
    say!(out, "");
    say!(out, "{} {:>7} {:>7}", cell("lock", 18), "worked", "turned");
    for (i, l) in flight.locks().enumerate() {
        say!(
            out,
            "{} {:>7} {:>7}",
            cell(l.name(), 18),
            day.lockages[i],
            day.turned[i]
        );
    }
    say!(out, "");
    say!(out, "{} {:>8} {:>8}", cell("pound", 18), "lowest", "spilt");
    for (r, reach) in flight.reaches().iter().enumerate() {
        say!(
            out,
            "{} {:>8} {:>8}",
            cell(&reach.pound.name, 18),
            units::metres(day.lowest[r]),
            units::cubic_metres(day.spilt[r])
        );
    }
    if log {
        say!(out, "");
        say!(
            out,
            "{} {:>5} {:>6} {:>8} {:>14}",
            cell("boat", 18),
            "way",
            "came",
            "cleared",
            "waited"
        );
        for l in &day.logs {
            say!(
                out,
                "{} {:>5} {:>6} {:>8} {:>14}",
                cell(&l.boat, 18),
                if l.direction == Direction::Up {
                    "up"
                } else {
                    "down"
                },
                traffic::time_of_day(l.arrived),
                traffic::time_of_day(l.finished),
                units::minutes(l.waited)
            );
        }
    }
    for w in &day.warnings {
        say!(out, "! {w}");
    }
    Ok(if day.warnings.is_empty() {
        OK
    } else {
        FINDINGS
    })
}
