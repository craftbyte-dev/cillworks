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

/// A day's water at the summit.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SummitRecord {
    pub flight: String,
    pub boats: f64,
    pub lockage_m3: Vec<(String, f64)>,
    pub leakage_m3: f64,
    pub seepage_m3: f64,
    pub evaporation_m3: f64,
    pub streams_m3: f64,
    pub pumped_m3: f64,
    pub pump_energy_kwh: f64,
    pub wanted_m3: f64,
}

/// A season at the summit, day by day.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeasonDay {
    pub day: String,
    pub stored: f64,
    pub restriction: Option<String>,
    pub boats: f64,
    pub wanted_m3: f64,
    pub delivered_m3: f64,
    pub summit_down_m: f64,
}

impl SeasonDay {
    pub fn of(d: &crate::season::Day) -> SeasonDay {
        SeasonDay {
            day: d.day.clone(),
            stored: d.stored,
            restriction: d.restriction.clone(),
            boats: d.boats,
            wanted_m3: d.wanted,
            delivered_m3: d.delivered,
            summit_down_m: d.summit_down,
        }
    }
}

/// The leak past a lock, from a level log.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LeakRecord {
    pub locks: String,
    pub fall_m_per_hour: f64,
    pub leak_m3_per_s: f64,
    pub readings: usize,
}

impl LeakRecord {
    pub fn of(e: &crate::gauges::Estimate) -> LeakRecord {
        LeakRecord {
            locks: e.locks.clone(),
            fall_m_per_hour: e.fall * 3600.0,
            leak_m3_per_s: e.leak,
            readings: e.readings,
        }
    }
}

/// Quotes a CSV cell when it holds a comma, a quote or a line break.
pub fn csv_cell(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

/// A table as CSV: the header, then a line a row.
pub fn csv(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = header.join(",");
    out.push('\n');
    for row in rows {
        let cells: Vec<String> = row.iter().map(|c| csv_cell(c)).collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

impl DayRecord {
    /// The boats of the day as CSV, times of day as clock times.
    pub fn boats_csv(&self) -> String {
        let rows: Vec<Vec<String>> = self
            .boats
            .iter()
            .map(|b| {
                vec![
                    b.boat.clone(),
                    b.direction.to_string(),
                    crate::traffic::time_of_day(b.arrived_s),
                    crate::traffic::time_of_day(b.finished_s),
                    format!("{:.0}", b.waited_s),
                    b.shared.to_string(),
                ]
            })
            .collect();
        csv(
            &[
                "boat",
                "direction",
                "arrived",
                "cleared",
                "waited_s",
                "shared",
            ],
            &rows,
        )
    }
}

/// A season's days as CSV.
pub fn season_csv(days: &[SeasonDay]) -> String {
    let rows: Vec<Vec<String>> = days
        .iter()
        .map(|d| {
            vec![
                d.day.clone(),
                format!("{:.4}", d.stored),
                d.restriction.clone().unwrap_or_default(),
                format!("{:.1}", d.boats),
                format!("{:.1}", d.wanted_m3),
                format!("{:.1}", d.delivered_m3),
                format!("{:.4}", d.summit_down_m),
            ]
        })
        .collect();
    csv(
        &[
            "day",
            "stored",
            "restriction",
            "boats",
            "wanted_m3",
            "delivered_m3",
            "summit_down_m",
        ],
        &rows,
    )
}
