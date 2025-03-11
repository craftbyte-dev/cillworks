//! Flight files: a flight written in TOML, every quantity with its unit.
//!
//! ```toml
//! name = "Wharf flight"
//!
//! [chamber]          # what every lock has unless it says otherwise
//! length = "72 ft"
//! width = "7 ft 6 in"
//!
//! [pound]            # and every pound
//! bed = "5 m"
//! depth = "4 ft"
//!
//! [top]
//! name = "Summit"
//! length = "6 km"
//! level = "112.4 m"
//!
//! [[lock]]
//! name = "Lock 1"
//! leak = "8 l/s"
//! below = { name = "Pound 1", length = "140 m", level = "110.2 m" }
//! ```
//!
//! A lock with no `below` is the upper chamber of a staircase. A lock's rise may be left
//! out and is then worked from the pound levels, shared evenly in a staircase.

use crate::chamber::{Batter, Chamber};
use crate::error::{Error, Result};
use crate::flight::{Flight, Lock, Reach, Step};
use crate::losses::Leak;
use crate::pound::{Pound, Weir};
use crate::sidepond;
use crate::units::{self, Kind};
use serde::Deserialize;

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawChamber {
    length: Option<String>,
    width: Option<String>,
    cill: Option<String>,
    depth: Option<String>,
    batter_from: Option<String>,
    batter: Option<f64>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPound {
    name: Option<String>,
    length: Option<String>,
    bed: Option<String>,
    batter: Option<f64>,
    depth: Option<String>,
    level: Option<String>,
    extra: Option<String>,
    bank: Option<String>,
    weir: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLock {
    name: String,
    #[serde(flatten)]
    chamber: RawChamber,
    rise: Option<String>,
    leak: Option<String>,
    leak_head: Option<String>,
    ponds: Option<usize>,
    below: Option<RawPound>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    name: String,
    #[serde(default)]
    chamber: RawChamber,
    #[serde(default)]
    pound: RawPound,
    top: RawPound,
    #[serde(default)]
    lock: Vec<RawLock>,
}

/// Reads a quantity from the first of the given texts that is present, naming where it
/// came from when it does not read.
fn quantity(texts: &[&Option<String>], kind: Kind, whose: &str, what: &str) -> Result<Option<f64>> {
    match texts.iter().find_map(|t| t.as_ref()) {
        None => Ok(None),
        Some(t) => units::parse(t, kind)
            .map(Some)
            .map_err(|e| Error::File(format!("{whose}: {what}: {e}"))),
    }
}

fn required(texts: &[&Option<String>], kind: Kind, whose: &str, what: &str) -> Result<f64> {
    quantity(texts, kind, whose, what)?
        .ok_or_else(|| Error::File(format!("{whose}: no {what} given")))
}

fn reach(raw: &RawPound, defaults: &RawPound, whose: &str) -> Result<Reach> {
    let name = raw.name.clone().unwrap_or_else(|| whose.to_string());
    let length = required(
        &[&raw.length, &defaults.length],
        Kind::Length,
        &name,
        "length",
    )?;
    let bed = required(&[&raw.bed, &defaults.bed], Kind::Length, &name, "bed")?;
    let depth = required(&[&raw.depth, &defaults.depth], Kind::Length, &name, "depth")?;
    let level = required(&[&raw.level], Kind::Length, &name, "level")?;
    let mut pound = Pound::new(&name, length, bed, depth);
    if let Some(b) = raw.batter.or(defaults.batter) {
        pound.batter = b;
    }
    if let Some(e) = quantity(&[&raw.extra, &defaults.extra], Kind::Area, &name, "extra")? {
        pound.extra = e;
    }
    if let Some(b) = quantity(&[&raw.bank, &defaults.bank], Kind::Length, &name, "bank")? {
        pound.bank = depth + b;
    }
    if let Some(w) = quantity(&[&raw.weir, &defaults.weir], Kind::Length, &name, "weir")? {
        pound.weir = Some(Weir {
            length: w,
            crest: depth,
            coefficient: 0.35,
        });
    }
    Ok(Reach { pound, level })
}

fn chamber(raw: &RawLock, defaults: &RawChamber) -> Result<Chamber> {
    let n = raw.name.as_str();
    let c = &raw.chamber;
    let length = required(&[&c.length, &defaults.length], Kind::Length, n, "length")?;
    let width = required(&[&c.width, &defaults.width], Kind::Length, n, "width")?;
    let mut ch = Chamber::new(n, length, width, 0.0);
    if let Some(v) = quantity(&[&c.cill, &defaults.cill], Kind::Length, n, "cill")? {
        ch.cill = v;
    }
    if let Some(v) = quantity(&[&c.depth, &defaults.depth], Kind::Length, n, "depth")? {
        ch.depth = v;
    }
    let from = quantity(
        &[&c.batter_from, &defaults.batter_from],
        Kind::Length,
        n,
        "batter_from",
    )?;
    if let (Some(from), Some(slope)) = (from, c.batter.or(defaults.batter)) {
        ch.batter = Some(Batter { from, slope });
    }
    Ok(ch)
}

/// Reads a flight from the text of a flight file.
pub fn parse(text: &str) -> Result<Flight> {
    let raw: RawFile =
        toml::from_str(text).map_err(|e| Error::File(e.to_string().trim_end().to_string()))?;
    let top = reach(&raw.top, &raw.pound, "top pound")?;
    let mut steps = Vec::new();
    let mut given = Vec::new();
    for l in &raw.lock {
        let mut lock = Lock::new(chamber(l, &raw.chamber)?);
        given.push(quantity(&[&l.rise], Kind::Length, &l.name, "rise")?);
        if let Some(flow) = quantity(&[&l.leak], Kind::Flow, &l.name, "leak")? {
            let head = quantity(&[&l.leak_head], Kind::Length, &l.name, "leak_head")?;
            lock.leak = Leak {
                flow,
                head: head.unwrap_or(f64::NAN),
            };
        }
        let below = match &l.below {
            Some(b) => Some(reach(b, &raw.pound, &format!("below {}", l.name))?),
            None => None,
        };
        steps.push(Step { lock, below });
    }
    // rises left out are shared from the levels, group by group
    let mut above = top.level;
    let mut start = 0;
    for i in 0..steps.len() {
        if let Some(level) = steps[i].below.as_ref().map(|r| r.level) {
            let group = start..=i;
            let known: f64 = given[group.clone()].iter().flatten().sum();
            let missing = given[group.clone()].iter().filter(|g| g.is_none()).count();
            let share = (above - level - known) / missing.max(1) as f64;
            for j in group {
                steps[j].lock.chamber.rise = given[j].unwrap_or(share);
            }
            above = level;
            start = i + 1;
        }
    }
    for (j, step) in steps.iter_mut().enumerate().skip(start) {
        step.lock.chamber.rise = given[j].unwrap_or(f64::NAN);
    }
    // a leak gauged at no stated head was gauged at the lock's own rise, and side ponds
    // asked for by number are set ideally
    for (step, l) in steps.iter_mut().zip(&raw.lock) {
        if step.lock.leak.head.is_nan() {
            step.lock.leak.head = step.lock.chamber.rise;
        }
        if let Some(n) = l.ponds.filter(|&n| n > 0) {
            step.lock.ponds = sidepond::ideal(&step.lock.chamber, n);
        }
    }
    let flight = Flight {
        name: raw.name,
        top,
        steps,
    };
    flight.check()?;
    Ok(flight)
}

/// Reads a flight file from disk.
pub fn load(path: &std::path::Path) -> Result<Flight> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::File(format!("{}: {e}", path.display())))?;
    parse(&text).map_err(|e| match e {
        Error::File(m) => Error::File(format!("{}: {m}", path.display())),
        other => other,
    })
}
