//! `cillworks lockful`: one chamber's water, and a boat's draw through it.

use super::OK;
use crate::boat::Boat;
use crate::chamber::{Batter, Chamber};
use crate::error::{Error, Result};
use crate::passage::{pass, Direction, Leave, Level};
use crate::units::{self, Kind, Style, GALLON};
use std::io::Write;

pub(super) struct Args {
    pub length: String,
    pub width: String,
    pub rise: String,
    pub batter_from: Option<String>,
    pub batter: Option<f64>,
    pub boat: Option<String>,
}

pub(super) fn run(out: &mut dyn Write, a: &Args, style: Style) -> Result<i32> {
    let mut c = Chamber::new(
        "chamber",
        units::parse(&a.length, Kind::Length)?,
        units::parse(&a.width, Kind::Length)?,
        units::parse(&a.rise, Kind::Length)?,
    );
    if let (Some(from), Some(slope)) = (&a.batter_from, a.batter) {
        c.batter = Some(Batter {
            from: units::parse(from, Kind::Length)?,
            slope,
        });
    }
    c.check()?;
    let l = c.lockful();
    let gallons = match style {
        Style::Metric => format!(" ({:.0} gallons)", l / GALLON),
        Style::Imperial => String::new(),
    };
    say!(
        out,
        "A lockful is {}{gallons}, {:.1} m2 of water rising {}",
        style.volume(l),
        c.mean_area(),
        style.length(c.rise)
    );
    if let Some(kind) = &a.boat {
        let boat = Boat::of_kind(kind)
            .ok_or_else(|| Error::Boat(format!("{kind:?} is not a kind of boat this knows")))?;
        let d = boat.displacement();
        say!(
            out,
            "A {} displaces {} and draws from the pound above:",
            boat.name,
            style.volume(d)
        );
        for (direction, way) in [(Direction::Up, "up"), (Direction::Down, "down")] {
            for (found, how) in [
                (direction.wants(), "set for her"),
                (other(direction.wants()), "against her"),
            ] {
                let x = pass(&c, direction, found, d, Leave::AsFound);
                let above = if x.upper <= 0.0 {
                    format!("takes {} from above", style.volume(-x.upper))
                } else {
                    format!("gives {} back above", style.volume(x.upper))
                };
                say!(
                    out,
                    "  going {way:<4} with the lock {how:<11}: {above}, {} to the pound below",
                    style.volume(x.lower)
                );
            }
        }
    }
    Ok(OK)
}

fn other(level: Level) -> Level {
    match level {
        Level::Full => Level::Empty,
        Level::Empty => Level::Full,
    }
}
