//! Soundings: a dredging survey of the pounds, and the shoals a boat will find.
//!
//! Silt gathers in a pound, worst below the bywash outfalls and at the tails of locks
//! where the paddles scour it out of the chamber. A survey gives the depth at points along
//! each pound at top water level. The pound's lowest working level is a lockful down, so a
//! shoal is anywhere the depth there is less than the boat's draught and her keel room.
//!
//! A survey is CSV with a header: the pound, how far along it, and the depth at top water
//! level.
//!
//! ```text
//! pound,chainage,depth
//! Pound 4,0 m,1.15 m
//! ```

use crate::boat::{Boat, KEEL_ROOM};
use crate::error::{Error, Result};
use crate::flight::Flight;
use crate::units::{self, Kind};

/// A depth taken in a pound.
#[derive(Debug, Clone, PartialEq)]
pub struct Sounding {
    pub pound: String,
    pub chainage: f64,
    pub depth: f64,
}

/// A run of soundings too shallow for a boat.
#[derive(Debug, Clone, PartialEq)]
pub struct Shoal {
    pub pound: String,
    pub from: f64,
    pub to: f64,
    /// the shallowest depth on it, at top water level
    pub least: f64,
    /// the silt to lift to bring it to the target depth, m3
    pub dredge: f64,
}

/// Reads a survey.
pub fn parse(text: &str) -> Result<Vec<Sounding>> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
    match lines.next() {
        Some((_, h)) if h.trim().to_lowercase() == "pound,chainage,depth" => {}
        _ => {
            return Err(Error::File(
                "soundings: the first line must be the header pound,chainage,depth".into(),
            ))
        }
    }
    let mut out = Vec::new();
    for (n, line) in lines {
        let at = |m: String| Error::File(format!("soundings line {}: {m}", n + 1));
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        if cells.len() != 3 {
            return Err(at(format!("wanted 3 cells, found {}", cells.len())));
        }
        let chainage = units::parse(cells[1], Kind::Length).map_err(|e| at(e.to_string()))?;
        let depth = units::parse(cells[2], Kind::Length).map_err(|e| at(e.to_string()))?;
        if chainage < 0.0 || depth < 0.0 {
            return Err(at("chainage and depth cannot be below nought".into()));
        }
        out.push(Sounding {
            pound: cells[0].to_string(),
            chainage,
            depth,
        });
    }
    Ok(out)
}

/// The shoals in a flight's pounds for a boat, and what it would take to dredge each to
/// `target` at top water level.
pub fn shoals(
    flight: &Flight,
    survey: &[Sounding],
    boat: &Boat,
    target: f64,
) -> Result<Vec<Shoal>> {
    flight.check()?;
    let reaches = flight.reaches();
    for s in survey {
        if !reaches.iter().any(|r| r.pound.name == s.pound) {
            return Err(Error::File(format!(
                "soundings: there is no pound called {:?} in {}",
                s.pound, flight.name
            )));
        }
    }
    let need = boat.draught + KEEL_ROOM;
    let lockful = flight.largest_lockful();
    let mut out = Vec::new();
    for reach in reaches {
        let p = &reach.pound;
        let mut pts: Vec<&Sounding> = survey.iter().filter(|s| s.pound == p.name).collect();
        pts.sort_by(|a, b| a.chainage.total_cmp(&b.chainage));
        // the pound's lowest working level: a lockful drawn from it
        let down = p.drop_for(lockful);
        let mut run: Vec<(usize, &Sounding)> = Vec::new();
        let close = |run: &mut Vec<(usize, &Sounding)>, out: &mut Vec<Shoal>| {
            if run.is_empty() {
                return;
            }
            let least = run
                .iter()
                .map(|(_, s)| s.depth)
                .fold(f64::INFINITY, f64::min);
            // each sounding stands for half the way to its neighbours
            let dredge = run
                .iter()
                .map(|&(i, s)| {
                    let before = if i > 0 {
                        s.chainage - pts[i - 1].chainage
                    } else {
                        0.0
                    };
                    let after = pts.get(i + 1).map_or(0.0, |n| n.chainage - s.chainage);
                    let length = (before + after) / 2.0;
                    let lift = (target - s.depth).max(0.0);
                    length * p.bed * lift
                })
                .sum();
            out.push(Shoal {
                pound: p.name.clone(),
                from: run[0].1.chainage,
                to: run[run.len() - 1].1.chainage,
                least,
                dredge,
            });
            run.clear();
        };
        for (i, s) in pts.iter().enumerate() {
            if s.depth - down < need {
                run.push((i, s));
            } else {
                close(&mut run, &mut out);
            }
        }
        close(&mut run, &mut out);
    }
    Ok(out)
}
