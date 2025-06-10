//! A year at the summit month by month: the boats each month brings, and the water.
//!
//! A count of boats by month is CSV with a header, a month a line:
//!
//! ```text
//! month,boats
//! Jan,120
//! ```
//!
//! Each month's boats are spread over its days, and the summit's day reckoned with the
//! evaporation usual for open water in that month in lowland Britain.

use crate::error::{Error, Result};
use crate::summit::Summit;

/// The months, their days and the evaporation off open water usual in each, mm a day.
pub const MONTHS: [(&str, f64, f64); 12] = [
    ("Jan", 31.0, 0.3),
    ("Feb", 28.0, 0.6),
    ("Mar", 31.0, 1.2),
    ("Apr", 30.0, 2.1),
    ("May", 31.0, 3.0),
    ("Jun", 30.0, 3.6),
    ("Jul", 31.0, 3.7),
    ("Aug", 31.0, 3.1),
    ("Sep", 30.0, 2.0),
    ("Oct", 31.0, 1.0),
    ("Nov", 30.0, 0.5),
    ("Dec", 31.0, 0.3),
];

/// One month at the summit.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Month {
    pub month: &'static str,
    pub boats: f64,
    /// taken by the boats at both ends
    pub lockage: f64,
    /// leakage, seepage and evaporation
    pub losses: f64,
    /// what the feeders must find
    pub wanted: f64,
}

/// Reads a count of boats by month; months left out have none.
pub fn parse(text: &str) -> Result<[f64; 12]> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
    match lines.next() {
        Some((_, h)) if h.trim().to_lowercase() == "month,boats" => {}
        _ => {
            return Err(Error::File(
                "months: the first line must be the header month,boats".into(),
            ))
        }
    }
    let mut out = [0.0; 12];
    for (n, line) in lines {
        let at = |m: String| Error::File(format!("months line {}: {m}", n + 1));
        let (m, b) = line
            .split_once(',')
            .ok_or_else(|| at("wanted 2 cells".into()))?;
        let i = MONTHS
            .iter()
            .position(|(name, _, _)| m.trim().to_lowercase().starts_with(&name.to_lowercase()))
            .ok_or_else(|| at(format!("{:?} is not a month", m.trim())))?;
        out[i] = match b.trim().parse::<f64>() {
            Ok(v) if v.is_finite() && v >= 0.0 => v,
            _ => return Err(at(format!("{:?} is not a count of boats", b.trim()))),
        };
    }
    Ok(out)
}

/// Each month of a year at the summit, with `per_boat` lockfuls a boat and the boats
/// shared between the ends as `ends` says.
pub fn year(summit: &Summit, boats: &[f64; 12], ends: &[f64], per_boat: f64) -> Result<Vec<Month>> {
    let mut out = Vec::new();
    for (i, &(month, days, evap)) in MONTHS.iter().enumerate() {
        let a_day = boats[i] / days;
        let at: Vec<f64> = ends.iter().map(|s| s * a_day).collect();
        let b = summit.balance(&at, per_boat, evap)?;
        out.push(Month {
            month,
            boats: boats[i],
            lockage: b.lockage.iter().sum::<f64>() * days,
            losses: (b.leakage + b.seepage + b.evaporation) * days,
            wanted: b.wanted() * days,
        });
    }
    Ok(out)
}
