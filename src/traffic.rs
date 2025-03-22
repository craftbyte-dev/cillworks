//! A day's boats: read from a log of arrivals, or made up from a count and the usual
//! spread through the day.
//!
//! An arrivals file is CSV with a header, one boat a line: the time she reached the
//! flight, her name, her kind or size, and the way she was going.
//!
//! ```text
//! time,name,boat,direction
//! 08:10,Kingfisher,narrowboat,down
//! 08:45,Odd Job,57ft x 6ft 10in x 2ft,up
//! ```

use crate::boat::Boat;
use crate::error::{Error, Result};
use crate::passage::Direction;
use crate::schedule::Arrival;
use crate::units::{self, Kind};

/// Reads "08:45" or "08:45:30" as seconds after midnight.
pub fn clock(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    if !(2..=3).contains(&parts.len()) || parts.iter().any(|p| p.is_empty() || p.len() > 2) {
        return None;
    }
    let mut n = [0u32; 3];
    for (slot, p) in n.iter_mut().zip(&parts) {
        *slot = p.parse().ok()?;
    }
    if n[0] > 23 || n[1] > 59 || n[2] > 59 {
        return None;
    }
    Some(f64::from(n[0] * 3600 + n[1] * 60 + n[2]))
}

/// Writes seconds after midnight as "08:45", past midnight as "+1 00:15".
pub fn time_of_day(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as i64;
    let (days, rest) = (s / 86_400, s % 86_400);
    let hm = format!("{:02}:{:02}", rest / 3600, rest % 3600 / 60);
    if days > 0 {
        format!("+{days} {hm}")
    } else {
        hm
    }
}

/// Reads a boat from a kind name or from "length x beam x draught".
pub fn boat(name: &str, text: &str) -> Result<Boat> {
    if let Some(mut b) = Boat::of_kind(text) {
        b.name = name.to_string();
        return Ok(b);
    }
    let dims: Vec<&str> = text.split(['x', '\u{d7}']).map(str::trim).collect();
    if dims.len() != 3 {
        return Err(Error::File(format!(
            "{name}: {text:?} is neither a kind of boat nor length x beam x draught"
        )));
    }
    let read = |t: &str, what: &str| {
        units::parse(t, Kind::Length).map_err(|e| Error::File(format!("{name}: {what}: {e}")))
    };
    let b = Boat::new(
        name,
        read(dims[0], "length")?,
        read(dims[1], "beam")?,
        read(dims[2], "draught")?,
        0.8,
    );
    b.check()?;
    Ok(b)
}

/// Reads a way of going.
pub fn direction(text: &str) -> Option<Direction> {
    match text.trim().to_lowercase().as_str() {
        "down" | "d" => Some(Direction::Down),
        "up" | "u" => Some(Direction::Up),
        _ => None,
    }
}

/// Reads an arrivals file, sorted by time.
pub fn parse(text: &str) -> Result<Vec<Arrival>> {
    let mut out = Vec::new();
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
    match lines.next() {
        Some((_, head)) if head.trim().to_lowercase().starts_with("time") => {}
        _ => {
            return Err(Error::File(
                "arrivals: the first line must be the header time,name,boat,direction".into(),
            ))
        }
    }
    for (n, line) in lines {
        let at = |m: String| Error::File(format!("arrivals line {}: {m}", n + 1));
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        if cells.len() != 4 {
            return Err(at(format!("wanted 4 cells, found {}", cells.len())));
        }
        let t =
            clock(cells[0]).ok_or_else(|| at(format!("{:?} is not a time of day", cells[0])))?;
        let b = boat(cells[1], cells[2]).map_err(|e| at(e.to_string()))?;
        let d = direction(cells[3])
            .ok_or_else(|| at(format!("{:?} is neither up nor down", cells[3])))?;
        out.push(Arrival {
            boat: b,
            direction: d,
            at: t,
        });
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    Ok(out)
}

/// How a summer day's boats spread over the hours from 08:00, a share for each hour; the
/// shares add to one.
pub const SUMMER: [f64; 11] = [
    0.04, 0.08, 0.12, 0.13, 0.12, 0.11, 0.11, 0.10, 0.09, 0.06, 0.04,
];

/// A small fixed generator so that a made up day is the same every time it is made.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Makes up a day of `count` boats, `down` of every hundred going down, spread over the
/// hours by [`SUMMER`], each a narrowboat or now and then something else.
pub fn summer_day(count: usize, down: u32, seed: u64) -> Vec<Arrival> {
    let mut rng = Lcg(seed ^ 0x9e37_79b9_7f4a_7c15);
    let kinds = [
        "narrowboat",
        "narrowboat",
        "narrowboat",
        "short narrowboat",
        "narrowboat",
    ];
    let mut out: Vec<Arrival> = (0..count)
        .map(|k| {
            let (mut pick, mut hour) = (rng.next(), 0);
            while hour + 1 < SUMMER.len() && pick > SUMMER[hour] {
                pick -= SUMMER[hour];
                hour += 1;
            }
            let at = (8.0 + hour as f64 + rng.next()) * 3600.0;
            let kind = kinds[(rng.next() * kinds.len() as f64) as usize % kinds.len()];
            let mut b = Boat::of_kind(kind).expect("a known kind");
            b.name = format!("Boat {}", k + 1);
            let direction = if rng.next() * 100.0 < f64::from(down) {
                Direction::Down
            } else {
                Direction::Up
            };
            Arrival {
                boat: b,
                direction,
                at: at.round(),
            }
        })
        .collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}
