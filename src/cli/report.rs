//! `cillworks report`: the flight written up in Markdown.

use super::draw::deliver;
use crate::check;
use crate::error::Result;
use crate::filling;
use crate::schedule::{self, Settings};
use crate::spec::File;
use crate::timing::Times;
use crate::traffic;
use crate::units;
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

/// The whole report as Markdown.
pub(super) fn markdown(file: &File, boats: usize) -> Result<String> {
    let f = &file.flight;
    let mut md = String::new();
    let w = &mut md;
    let _ = writeln!(w, "# {}\n", f.name);
    let _ = writeln!(
        w,
        "{} falling {}, with lockfuls of {} together.\n",
        units::count(f.steps.len(), "lock"),
        units::metres(f.fall()),
        units::cubic_metres(f.lockfuls())
    );
    let _ = writeln!(w, "## Locks\n");
    let _ = writeln!(
        w,
        "| lock | length | width | rise | lockful | fill | below |"
    );
    let _ = writeln!(w, "| --- | ---: | ---: | ---: | ---: | ---: | --- |");
    let times = Times::default();
    for step in &f.steps {
        let l = &step.lock;
        let fill = filling::fill(&l.chamber, &l.top_paddles, times.within, 0.5)?;
        let below = step
            .below
            .as_ref()
            .map_or("staircase".to_string(), |r| r.pound.name.clone());
        let _ = writeln!(
            w,
            "| {} | {:.2} m | {:.2} m | {:.2} m | {} | {} | {} |",
            l.name(),
            l.chamber.length,
            l.chamber.width,
            l.chamber.rise,
            units::cubic_metres(l.chamber.lockful()),
            units::minutes(fill.time),
            below
        );
    }
    let _ = writeln!(w, "\n## Pounds\n");
    let _ = writeln!(w, "| pound | length | level | a lockful drops it |");
    let _ = writeln!(w, "| --- | ---: | ---: | ---: |");
    for r in f.reaches() {
        let _ = writeln!(
            w,
            "| {} | {:.0} m | {:.2} m | {:.0} mm |",
            r.pound.name,
            r.pound.length,
            r.level,
            r.pound.drop_for(f.largest_lockful()) * 1000.0
        );
    }
    let _ = writeln!(w, "\n## Worth looking at\n");
    let found = check::flight(f)?;
    if found.is_empty() {
        let _ = writeln!(w, "Nothing.");
    }
    for x in &found {
        let _ = writeln!(w, "- **{}**: {}", x.at, x.what);
    }
    let places = crate::capacity::places(f, &times)?;
    let (turns, one_way) = crate::capacity::per_day(&places, 12.0);
    let _ = writeln!(w, "\n## Capacity\n");
    if let Some(b) = crate::capacity::bottleneck(&places) {
        let _ = writeln!(
            w,
            "Over a twelve hour day the flight passes some {turns:.0} boats taking turns and \
             {one_way:.0} all going one way. {} sets the pace, held {} a boat when it must be \
             turned for each.",
            b.name,
            units::minutes(b.one_way)
        );
    }
    let _ = writeln!(w, "\n## Boats\n");
    let _ = writeln!(w, "| kind | up | down |");
    let _ = writeln!(w, "| --- | --- | --- |");
    for (kind, ..) in crate::boat::KINDS {
        let b = crate::boat::Boat::of_kind(kind).expect("every kind is known");
        let way = |down: bool| {
            f.locks()
                .find(|l| !b.misfits(&l.chamber, down).is_empty())
                .map_or("yes".to_string(), |l| format!("not past {}", l.name()))
        };
        let _ = writeln!(w, "| {kind} | {} | {} |", way(false), way(true));
    }
    let arrivals = traffic::summer_day(boats, 50, 1);
    let day = schedule::run(f, &arrivals, Settings::default())?;
    let _ = writeln!(w, "\n## A summer day of {boats} boats\n");
    let _ = writeln!(
        w,
        "- the last clear at {}",
        traffic::time_of_day(day.last())
    );
    let _ = writeln!(
        w,
        "- waiting {} on average",
        units::minutes(day.mean_wait())
    );
    let _ = writeln!(
        w,
        "- {} from the top pound",
        units::cubic_metres(day.from_top)
    );
    if day.run_down > 0.0 {
        let _ = writeln!(
            w,
            "- {} run down to pounds that fell too low",
            units::cubic_metres(day.run_down)
        );
    }
    if let Some(water) = &file.water {
        let at: Vec<f64> = water
            .plan
            .ends
            .iter()
            .map(|s| s * water.plan.boats)
            .collect();
        let b = water.summit.balance(&at, water.plan.per_boat, 3.0)?;
        let _ = writeln!(w, "\n## The summit\n");
        let _ = writeln!(
            w,
            "On a day of {:.0} boats the summit loses {} and the feeders must find {}.",
            water.plan.boats,
            units::cubic_metres(b.out()),
            units::cubic_metres(b.wanted())
        );
        if !water.reservoirs.is_empty() {
            // a dry summer: ninety days without rain, losing 3.5 mm a day to the air
            let dry: Vec<crate::season::Weather> = (1..=90)
                .map(|d| crate::season::Weather {
                    day: format!("day {d}"),
                    rain: 0.0,
                    evaporation: 3.5,
                    boats: None,
                })
                .collect();
            let bears = crate::season::sustainable(
                &water.summit,
                &water.reservoirs,
                &water.start,
                &dry,
                &water.plan,
            )?;
            let _ = writeln!(
                w,
                "Through ninety dry days the reservoirs bear some {bears:.0} boats a day before \
                 the first restriction.\n"
            );
        }
        for r in &water.reservoirs {
            let _ = writeln!(
                w,
                "- {}: {} usable, feeder {:.0} l/s",
                r.name,
                units::cubic_metres(r.capacity() - r.dead()),
                r.feeder * 1000.0
            );
        }
    }
    Ok(md)
}

pub(super) fn run(
    out: &mut dyn Write,
    file: &File,
    boats: usize,
    output: Option<&Path>,
) -> Result<i32> {
    deliver(out, &markdown(file, boats)?, output)
}
