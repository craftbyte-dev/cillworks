//! A season at the summit: the reservoirs drawn down day by day through a dry summer,
//! and the restrictions a canal puts on boats as they fall.
//!
//! Each day the summit asks the feeders for what it lacks, the reservoirs give what they
//! can, and whatever they cannot give is taken from the summit itself, which falls. As
//! the water stored falls below set shares of what can be used, the canal restricts its
//! hours, which sends fewer boats through and makes those that come wait to share, and at
//! the last it closes the locks.
//!
//! A weather file is CSV with a header: the day, the rain and the evaporation in mm, and
//! optionally the boats that crossed the summit.
//!
//! ```text
//! day,rain,evaporation,boats
//! 2025-07-01,0.0,3.8,74
//! ```

use crate::error::{Error, Result};
use crate::reservoir::Reservoir;
use crate::summit::Summit;

/// A day's weather and traffic.
#[derive(Debug, Clone, PartialEq)]
pub struct Weather {
    pub day: String,
    pub rain: f64,
    pub evaporation: f64,
    /// boats crossing the summit; None for the season's usual
    pub boats: Option<f64>,
}

/// What the canal does when the water stored falls below a share of what can be used.
#[derive(Debug, Clone, PartialEq)]
pub struct Restriction {
    pub name: String,
    /// the share of the usable storage below which it comes in
    pub below: f64,
    /// the share of the usual boats that still come
    pub boats: f64,
    /// how much the lockfuls a boat takes fall by, as boats wait to share
    pub per_boat: f64,
}

/// The restrictions most canals run to: shorter hours at three fifths, a few hours a day
/// at a third, closed at a sixth.
pub fn usual_restrictions() -> Vec<Restriction> {
    let r = |name: &str, below, boats, per_boat| Restriction {
        name: name.to_string(),
        below,
        boats,
        per_boat,
    };
    vec![
        r("restricted hours", 0.6, 0.8, 0.85),
        r("four hours a day", 0.33, 0.45, 0.7),
        r("closed", 0.16, 0.0, 0.0),
    ]
}

/// How a season is worked.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// boats crossing the summit on a day that does not say, and their share at each end
    pub boats: f64,
    pub ends: Vec<f64>,
    /// lockfuls a boat takes from the summit, before any restriction
    pub per_boat: f64,
    pub restrictions: Vec<Restriction>,
    /// how far the summit may fall before the locks are closed whatever the reservoirs
    /// hold, m
    pub summit_draw: f64,
    /// runs of days, first and last as the weather file writes them, when the canal is
    /// shut for works whatever the water
    pub stoppages: Vec<(String, String)>,
}

/// The name a stoppage for works goes by in a season's days.
pub const STOPPAGE: &str = "stoppage for works";

/// Whether a day falls in a stoppage. Days compare as text, so dates written year first
/// fall in order.
pub fn stopped(day: &str, stoppages: &[(String, String)]) -> bool {
    stoppages
        .iter()
        .any(|(a, b)| a.as_str() <= day && day <= b.as_str())
}

/// One day of the season.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    pub day: String,
    /// the share of the usable storage held at the start of the day
    pub stored: f64,
    pub restriction: Option<String>,
    pub boats: f64,
    pub wanted: f64,
    pub delivered: f64,
    /// how far the summit stands below its level at the end of the day
    pub summit_down: f64,
}

/// Reads a weather file.
pub fn parse_weather(text: &str) -> Result<Vec<Weather>> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
    let head: Vec<String> = match lines.next() {
        Some((_, h)) => h.split(',').map(|c| c.trim().to_lowercase()).collect(),
        None => return Err(Error::File("weather: the file is empty".into())),
    };
    if head.len() < 3 || head[0] != "day" || head[1] != "rain" || head[2] != "evaporation" {
        return Err(Error::File(
            "weather: the header must be day,rain,evaporation and may add boats".into(),
        ));
    }
    let mut out = Vec::new();
    for (n, line) in lines {
        let at = |m: String| Error::File(format!("weather line {}: {m}", n + 1));
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        if cells.len() != head.len() {
            return Err(at(format!(
                "wanted {} cells, found {}",
                head.len(),
                cells.len()
            )));
        }
        let number = |k: usize| -> Result<f64> {
            match cells[k].parse::<f64>() {
                Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
                _ => Err(at(format!(
                    "{} {:?} is not a number of nought or more",
                    head[k], cells[k]
                ))),
            }
        };
        out.push(Weather {
            day: cells[0].to_string(),
            rain: number(1)?,
            evaporation: number(2)?,
            boats: if head.len() > 3 {
                Some(number(3)?)
            } else {
                None
            },
        });
    }
    Ok(out)
}

/// Works a season from reservoirs standing at the given volumes.
pub fn run(
    summit: &Summit,
    reservoirs: &[Reservoir],
    start: &[f64],
    weather: &[Weather],
    plan: &Plan,
) -> Result<Vec<Day>> {
    summit.check()?;
    if reservoirs.is_empty() || start.len() != reservoirs.len() {
        return Err(Error::Summit(
            "a season needs its reservoirs and where each stands".into(),
        ));
    }
    if plan.ends.len() != summit.ends.len() || (plan.ends.iter().sum::<f64>() - 1.0).abs() > 1e-6 {
        return Err(Error::Summit(
            "the boats' shares must be one for each end and add to one".into(),
        ));
    }
    for r in reservoirs {
        r.check()?;
    }
    let usable: f64 = reservoirs.iter().map(|r| r.capacity() - r.dead()).sum();
    let mut volumes = start.to_vec();
    let mut short = 0.0;
    let surface = summit.pound.surface(summit.pound.depth);
    let mut restrictions = plan.restrictions.clone();
    restrictions.sort_by(|a, b| a.below.total_cmp(&b.below));
    let mut out = Vec::new();
    for w in weather {
        let held: f64 = reservoirs
            .iter()
            .zip(&volumes)
            .map(|(r, v)| (v - r.dead()).max(0.0))
            .sum();
        let stored = held / usable;
        let down = short / surface;
        let mut rule = restrictions.iter().find(|r| stored < r.below).cloned();
        if down > plan.summit_draw {
            rule = Some(Restriction {
                name: "closed, the summit is down".into(),
                below: 0.0,
                boats: 0.0,
                per_boat: 0.0,
            });
        }
        if stopped(&w.day, &plan.stoppages) {
            rule = Some(Restriction {
                name: STOPPAGE.into(),
                below: 0.0,
                boats: 0.0,
                per_boat: 0.0,
            });
        }
        let (boat_share, per_boat_share) =
            rule.as_ref().map_or((1.0, 1.0), |r| (r.boats, r.per_boat));
        let boats = w.boats.unwrap_or(plan.boats) * boat_share;
        let at_ends: Vec<f64> = plan.ends.iter().map(|s| s * boats).collect();
        let balance = summit.balance(&at_ends, plan.per_boat * per_boat_share, w.evaporation)?;
        // the summit asks for its day's want and for what it is down
        let mut asked =
            balance.wanted() + short.max(0.0) - (balance.found() - balance.out()).max(0.0);
        asked = asked.max(0.0);
        let mut delivered = 0.0;
        let capacity: f64 = reservoirs.iter().map(|r| r.feeder).sum();
        for (r, v) in reservoirs.iter().zip(volumes.iter_mut()) {
            let share = if capacity > 0.0 {
                r.feeder / capacity
            } else {
                0.0
            };
            let d = r.day(*v, w.rain, w.evaporation, asked * share);
            *v = d.volume;
            delivered += d.delivered;
        }
        let surplus = (balance.found() - balance.out()).max(0.0);
        short = (short + balance.wanted() - delivered - surplus).max(0.0);
        out.push(Day {
            day: w.day.clone(),
            stored,
            restriction: rule.map(|r| r.name),
            boats,
            wanted: balance.wanted(),
            delivered,
            summit_down: short / surface,
        });
    }
    Ok(out)
}

/// Days spent under each restriction, in the order they first came in.
pub fn tally(days: &[Day]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for name in days.iter().filter_map(|d| d.restriction.as_ref()) {
        match out.iter_mut().find(|(n, _)| n == name) {
            Some((_, k)) => *k += 1,
            None => out.push((name.clone(), 1)),
        }
    }
    out
}

/// The storage needed to meet a run of demands from a run of inflows without running
/// dry, by the sequent peak method: the greatest deficit built up over any dry spell.
pub fn sequent_peak(inflows: &[f64], demands: &[f64]) -> f64 {
    let mut deficit: f64 = 0.0;
    let mut worst: f64 = 0.0;
    for (q, d) in inflows.iter().zip(demands) {
        deficit = (deficit + d - q).max(0.0);
        worst = worst.max(deficit);
    }
    worst
}

/// The most boats a day the summit could take through a season, every day alike, without
/// the reservoirs falling to the first restriction. Found by halving, to a boat.
pub fn sustainable(
    summit: &Summit,
    reservoirs: &[Reservoir],
    start: &[f64],
    weather: &[Weather],
    plan: &Plan,
) -> Result<f64> {
    let first = plan
        .restrictions
        .iter()
        .map(|r| r.below)
        .fold(0.0, f64::max);
    let even: Vec<Weather> = weather
        .iter()
        .map(|w| Weather {
            boats: None,
            ..w.clone()
        })
        .collect();
    // a plan with no restrictions, so the storage falls as the boats ask
    let free = |boats: f64| Plan {
        boats,
        restrictions: Vec::new(),
        summit_draw: f64::INFINITY,
        stoppages: Vec::new(),
        ..plan.clone()
    };
    let holds = |boats: f64| -> Result<bool> {
        let days = run(summit, reservoirs, start, &even, &free(boats))?;
        Ok(days
            .iter()
            .all(|d| d.stored >= first && d.summit_down < 1e-6))
    };
    if !holds(0.0)? {
        return Ok(0.0);
    }
    let (mut lo, mut hi) = (0.0, 50.0);
    while holds(hi)? {
        lo = hi;
        hi *= 2.0;
        if hi > 1e5 {
            return Ok(hi);
        }
    }
    while hi - lo > 1.0 {
        let mid = 0.5 * (lo + hi);
        if holds(mid)? {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(lo.floor())
}
