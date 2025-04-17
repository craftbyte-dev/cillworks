//! What the commands found, as plain records that can be written as JSON or CSV.
//!
//! Every quantity here is in the crate's base units, named in the field: metres, cubic
//! metres, seconds. A program reading the JSON need not parse a unit.

use crate::flight::Flight;
use crate::passage::Direction;
use crate::schedule::Day;
use crate::working::Passage;
use serde::Serialize;

/// A lock in a flight.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LockRecord {
    pub name: String,
    pub length_m: f64,
    pub width_m: f64,
    pub rise_m: f64,
    pub lockful_m3: f64,
    pub side_ponds: usize,
    /// the pound below, or none in a staircase
    pub below: Option<String>,
}

/// A pound in a flight.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PoundRecord {
    pub name: String,
    pub length_m: f64,
    pub level_m: f64,
    pub depth_m: f64,
}

/// A flight laid out.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FlightRecord {
    pub name: String,
    pub fall_m: f64,
    pub locks: Vec<LockRecord>,
    pub pounds: Vec<PoundRecord>,
    pub staircases: Vec<Vec<String>>,
}

impl FlightRecord {
    pub fn of(flight: &Flight) -> FlightRecord {
        FlightRecord {
            name: flight.name.clone(),
            fall_m: flight.fall(),
            locks: flight
                .steps
                .iter()
                .map(|s| LockRecord {
                    name: s.lock.name().to_string(),
                    length_m: s.lock.chamber.length,
                    width_m: s.lock.chamber.width,
                    rise_m: s.lock.chamber.rise,
                    lockful_m3: s.lock.chamber.lockful(),
                    side_ponds: s.lock.ponds.len(),
                    below: s.below.as_ref().map(|r| r.pound.name.clone()),
                })
                .collect(),
            pounds: flight
                .reaches()
                .iter()
                .map(|r| PoundRecord {
                    name: r.pound.name.clone(),
                    length_m: r.pound.length,
                    level_m: r.level,
                    depth_m: r.pound.depth,
                })
                .collect(),
            staircases: flight
                .staircases()
                .iter()
                .map(|g| {
                    g.iter()
                        .map(|&i| flight.steps[i].lock.name().to_string())
                        .collect()
                })
                .collect(),
        }
    }
}

fn way(d: Direction) -> &'static str {
    match d {
        Direction::Up => "up",
        Direction::Down => "down",
    }
}

/// A pound through a passage or a day.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PoundLow {
    pub name: String,
    pub lowest_m: f64,
    pub spilt_m3: f64,
}

/// One boat through a flight.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PassRecord {
    pub flight: String,
    pub boat: String,
    pub direction: &'static str,
    pub turned: usize,
    pub from_top_m3: f64,
    pub to_bottom_m3: f64,
    pub pounds: Vec<PoundLow>,
    pub warnings: Vec<String>,
}

impl PassRecord {
    pub fn of(flight: &Flight, p: &Passage) -> PassRecord {
        PassRecord {
            flight: flight.name.clone(),
            boat: p.boat.clone(),
            direction: way(p.direction),
            turned: p.turned,
            from_top_m3: p.from_top,
            to_bottom_m3: p.to_bottom,
            pounds: lows(flight, &p.lowest, &p.spilt),
            warnings: p.warnings.clone(),
        }
    }
}

fn lows(flight: &Flight, lowest: &[f64], spilt: &[f64]) -> Vec<PoundLow> {
    flight
        .reaches()
        .iter()
        .zip(lowest.iter().zip(spilt))
        .map(|(r, (&low, &s))| PoundLow {
            name: r.pound.name.clone(),
            lowest_m: low,
            spilt_m3: s,
        })
        .collect()
}

/// One boat's day.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BoatRecord {
    pub boat: String,
    pub direction: &'static str,
    pub arrived_s: f64,
    pub finished_s: f64,
    pub waited_s: f64,
    pub shared: usize,
}

/// A lock through a day.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LockDay {
    pub name: String,
    pub worked: usize,
    pub turned: usize,
}

/// A day of boats through a flight.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DayRecord {
    pub flight: String,
    pub boats: Vec<BoatRecord>,
    pub locks: Vec<LockDay>,
    pub pounds: Vec<PoundLow>,
    pub from_top_m3: f64,
    pub to_bottom_m3: f64,
    pub run_down_m3: f64,
    pub warnings: Vec<String>,
}

impl DayRecord {
    pub fn of(flight: &Flight, day: &Day) -> DayRecord {
        DayRecord {
            flight: flight.name.clone(),
            boats: day
                .logs
                .iter()
                .map(|l| BoatRecord {
                    boat: l.boat.clone(),
                    direction: way(l.direction),
                    arrived_s: l.arrived,
                    finished_s: l.finished,
                    waited_s: l.waited,
                    shared: l.shared,
                })
                .collect(),
            locks: flight
                .locks()
                .enumerate()
                .map(|(i, l)| LockDay {
                    name: l.name().to_string(),
                    worked: day.lockages[i],
                    turned: day.turned[i],
                })
                .collect(),
            pounds: lows(flight, &day.lowest, &day.spilt),
            from_top_m3: day.from_top,
            to_bottom_m3: day.to_bottom,
            run_down_m3: day.run_down,
            warnings: day.warnings.clone(),
        }
    }
}

/// Writes a record as pretty JSON with a closing newline.
pub fn json<T: Serialize>(record: &T) -> String {
    let mut s = serde_json::to_string_pretty(record).expect("records hold only plain values");
    s.push('\n');
    s
}
