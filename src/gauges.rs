//! Level logs: finding leaky gates from how the pounds fall overnight.
//!
//! With no boats moving, each pound in a flight gains what leaks past the gates of the
//! lock above it and loses what leaks past the lock below, and seepage besides. A pound
//! that falls is losing more than it gains. Starting from a top pound that holds its level
//! and working down, the leak past each lock is the leak into the pound above it plus
//! what that pound lost.
//!
//! A log is CSV with a header, a reading a line: when, which pound, and the level on its
//! gauge board.
//!
//! ```text
//! time,pound,level
//! 2025-06-03 21:00,Pound 4,1.21 m
//! ```

use crate::error::{Error, Result};
use crate::flight::Flight;
use crate::losses;
use crate::units::{self, Kind};

/// One gauge reading.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// seconds from the first day of the log's year
    pub at: f64,
    pub pound: String,
    pub level: f64,
}

/// The leak past the lock or locks below a pound, worked from the levels.
#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    /// the locks between this pound and the next
    pub locks: String,
    /// how fast the pound above them fell, m/s; rising is negative
    pub fall: f64,
    /// the leak past them, m3/s
    pub leak: f64,
    /// readings the fall was worked from
    pub readings: usize,
}

/// Days from 1970-01-01 to a date in the Gregorian calendar.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Reads "2025-06-03 21:00" as seconds from 1970.
pub fn timestamp(text: &str) -> Option<f64> {
    let (date, time) = text.trim().split_once([' ', 'T'])?;
    let parts: Vec<i64> = date
        .split('-')
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    let [y, m, d] = parts[..] else { return None };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let secs = crate::traffic::clock(time)?;
    Some(days_from_civil(y, m, d) as f64 * 86_400.0 + secs)
}

/// Reads a level log.
pub fn parse(text: &str) -> Result<Vec<Reading>> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
    match lines.next() {
        Some((_, h)) if h.trim().to_lowercase() == "time,pound,level" => {}
        _ => {
            return Err(Error::File(
                "levels: the first line must be the header time,pound,level".into(),
            ))
        }
    }
    let mut out = Vec::new();
    for (n, line) in lines {
        let at = |m: String| Error::File(format!("levels line {}: {m}", n + 1));
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        if cells.len() != 3 {
            return Err(at(format!("wanted 3 cells, found {}", cells.len())));
        }
        let t = timestamp(cells[0])
            .ok_or_else(|| at(format!("{:?} is not a date and time", cells[0])))?;
        let level = units::parse(cells[2], Kind::Length).map_err(|e| at(e.to_string()))?;
        out.push(Reading {
            at: t,
            pound: cells[1].to_string(),
            level,
        });
    }
    Ok(out)
}

/// The slope of a least squares line through points, or None for fewer than two times.
pub fn slope(points: &[(f64, f64)]) -> Option<f64> {
    let n = points.len() as f64;
    if points.len() < 2 {
        return None;
    }
    let mx = points.iter().map(|p| p.0).sum::<f64>() / n;
    let my = points.iter().map(|p| p.1).sum::<f64>() / n;
    let sxx: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
    if sxx == 0.0 {
        return None;
    }
    let sxy: f64 = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    Some(sxy / sxx)
}

/// The leak past each lock or staircase in a flight, from a night's level log. A pound
/// with no readings is taken to have held its level; `lining` is the seepage in metres a
/// day, taken off each pound's loss before it is laid at the gates.
pub fn leaks(flight: &Flight, readings: &[Reading], lining: f64) -> Result<Vec<Estimate>> {
    flight.check()?;
    let reaches = flight.reaches();
    for r in readings {
        if !reaches.iter().any(|x| x.pound.name == r.pound) {
            return Err(Error::File(format!(
                "levels: there is no pound called {:?} in {}",
                r.pound, flight.name
            )));
        }
    }
    let mut names = Vec::new();
    let mut group = Vec::new();
    for step in &flight.steps {
        group.push(step.lock.name().to_string());
        if step.below.is_some() {
            names.push(group.join(", "));
            group.clear();
        }
    }
    let mut out = Vec::new();
    let mut coming_in = 0.0;
    for (k, locks) in names.into_iter().enumerate() {
        let reach = reaches[k];
        let points: Vec<(f64, f64)> = readings
            .iter()
            .filter(|r| r.pound == reach.pound.name)
            .map(|r| (r.at, r.level))
            .collect();
        let fall = slope(&points).map_or(0.0, |s| -s);
        let pound = &reach.pound;
        let seep = if k == 0 {
            0.0
        } else {
            losses::seepage(pound, pound.depth, lining)
        };
        let lost = fall * pound.surface(pound.depth);
        let leak = coming_in + lost - seep;
        out.push(Estimate {
            locks,
            fall,
            leak,
            readings: points.len(),
        });
        coming_in = leak;
    }
    Ok(out)
}

/// The gates worth looking at: those leaking more than `limit`, worst first.
pub fn worst(estimates: &[Estimate], limit: f64) -> Vec<&Estimate> {
    let mut out: Vec<&Estimate> = estimates.iter().filter(|e| e.leak > limit).collect();
    out.sort_by(|a, b| b.leak.total_cmp(&a.leak));
    out
}
