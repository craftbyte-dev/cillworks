//! `cillworks capacity`: how many boats a day a flight can take.

use super::{cell, OK};
use crate::capacity;
use crate::error::Result;
use crate::flight::Flight;
use crate::timing::Times;
use crate::units;
use std::io::Write;

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    times: &Times,
    hours: f64,
    json: bool,
) -> Result<i32> {
    let places = capacity::places(flight, times)?;
    if json {
        super::emit(out, &crate::report::json(&places))?;
        return Ok(OK);
    }
    say!(out, "{} over a {hours:.0} hour day", flight.name);
    say!(out, "");
    say!(
        out,
        "{} {:>14} {:>14} {:>9} {:>9}",
        cell("place", 30),
        "taking turns",
        "all one way",
        "a day",
        "one way"
    );
    for p in &places {
        say!(
            out,
            "{} {:>14} {:>14} {:>9.0} {:>9.0}",
            cell(&p.name, 30),
            units::minutes(p.turns),
            units::minutes(p.one_way),
            hours * p.alternating(),
            hours * p.same_way()
        );
    }
    let (turns, one_way) = capacity::per_day(&places, hours);
    if let Some(b) = capacity::bottleneck(&places) {
        say!(out, "");
        say!(
            out,
            "{} sets the pace: {turns:.0} boats a day taking turns, {one_way:.0} all one way",
            b.name
        );
    }
    Ok(OK)
}
