//! `cillworks boats`: the kinds of boat known, and which locks of a flight each fits.

use super::{cell, FINDINGS, OK};
use crate::boat::{Boat, KINDS};
use crate::error::Result;
use crate::flight::Flight;
use crate::units::{self, Style};
use std::io::Write;

/// Where a boat cannot go: the first lock that stops her going up and going down.
fn stops(boat: &Boat, flight: &Flight) -> (Option<String>, Option<String>) {
    let first = |down: bool| {
        flight
            .locks()
            .find(|l| !boat.misfits(&l.chamber, down).is_empty())
            .map(|l| l.name().to_string())
    };
    (first(false), first(true))
}

/// A kind of boat as JSON, with where a flight stops her.
#[derive(Debug, Clone, serde::Serialize)]
struct BoatRecord {
    kind: String,
    length_m: f64,
    beam_m: f64,
    draught_m: f64,
    mass_kg: f64,
    stopped_going_up: Option<String>,
    stopped_going_down: Option<String>,
}

pub(super) fn run(
    out: &mut dyn Write,
    flight: Option<&Flight>,
    style: Style,
    json: bool,
) -> Result<i32> {
    let boats: Vec<Boat> = KINDS
        .iter()
        .map(|k| Boat::of_kind(k.0).expect("every kind is known"))
        .collect();
    if json {
        let records: Vec<BoatRecord> = boats
            .iter()
            .map(|b| {
                let (up, down) = flight.map_or((None, None), |f| stops(b, f));
                BoatRecord {
                    kind: b.name.clone(),
                    length_m: b.length,
                    beam_m: b.beam,
                    draught_m: b.draught,
                    mass_kg: b.mass(),
                    stopped_going_up: up,
                    stopped_going_down: down,
                }
            })
            .collect();
        let any = records
            .iter()
            .any(|r| r.stopped_going_up.is_some() || r.stopped_going_down.is_some());
        super::emit(out, &crate::report::json(&records))?;
        return Ok(if any { FINDINGS } else { OK });
    }
    say!(
        out,
        "{} {:>11} {:>11} {:>11} {:>9}{}",
        cell("kind", 20),
        "length",
        "beam",
        "draught",
        "weighs",
        if flight.is_some() {
            "  through the flight"
        } else {
            ""
        }
    );
    let mut stopped = 0;
    for b in &boats {
        let through = match flight {
            None => String::new(),
            Some(f) => match stops(b, f) {
                (None, None) => "  both ways".to_string(),
                (None, Some(at)) => {
                    stopped += 1;
                    format!("  up only, not down {at}")
                }
                (Some(at), _) => {
                    stopped += 1;
                    format!("  not past {at}")
                }
            },
        };
        say!(
            out,
            "{} {:>11} {:>11} {:>11} {:>9}{}",
            cell(&b.name, 20),
            style.length(b.length),
            style.length(b.beam),
            style.length(b.draught),
            units::tonnes(b.mass()),
            through
        );
    }
    Ok(if stopped > 0 && flight.is_some() {
        FINDINGS
    } else {
        OK
    })
}
