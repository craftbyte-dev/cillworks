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
use crate::filling::Paddle;
use crate::flight::{Flight, Lock, Reach, Step};
use crate::losses::Leak;
use crate::losses::{self as loss};
use crate::pound::{Pound, Weir};
use crate::reservoir::Reservoir;
use crate::season::{self, Plan};
use crate::sidepond;
use crate::summit::{BackPump, End, Summit};
use crate::timing::Times;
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
    paddles: Option<usize>,
    paddle_area: Option<String>,
    paddle_cd: Option<f64>,
    winding: Option<String>,
    gate_paddles: Option<usize>,
    gate_paddle_outlet: Option<String>,
    gate_paddle_delay: Option<String>,
    culvert: Option<RawCulvert>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCulvert {
    length: String,
    width: String,
    height: String,
    #[serde(default)]
    bends: usize,
    rounded: Option<bool>,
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
    summit: Option<RawSummit>,
    #[serde(default)]
    reservoir: Vec<RawReservoir>,
    times: Option<RawTimes>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTimes {
    gates: Option<String>,
    enter: Option<String>,
    leave: Option<String>,
    walk: Option<String>,
    within: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEnd {
    name: String,
    lockful: String,
    rise: String,
    leak: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPump {
    flow: String,
    head: String,
    efficiency: Option<f64>,
    hours: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSummit {
    boats: Option<f64>,
    shares: Option<Vec<f64>>,
    per_boat: Option<f64>,
    lining: Option<String>,
    streams: Option<String>,
    draw: Option<String>,
    #[serde(default)]
    end: Vec<RawEnd>,
    #[serde(default)]
    pump: Vec<RawPump>,
    #[serde(default)]
    restriction: Vec<RawRestriction>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRestriction {
    name: String,
    below: f64,
    boats: f64,
    per_boat: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawReservoir {
    name: String,
    curve: Vec<(String, String)>,
    draw_off: String,
    catchment: String,
    runoff: f64,
    compensation: Option<String>,
    feeder: String,
    feeder_loss: Option<f64>,
    full: Option<f64>,
}

/// The water behind a flight: its summit, the plan of a season there, and the
/// reservoirs that feed it, with the volume each holds at the start.
#[derive(Debug, Clone, PartialEq)]
pub struct Water {
    pub summit: Summit,
    pub plan: Plan,
    pub reservoirs: Vec<Reservoir>,
    pub start: Vec<f64>,
}

/// Everything a flight file says.
#[derive(Debug, Clone, PartialEq)]
pub struct File {
    pub flight: Flight,
    pub water: Option<Water>,
    /// how long the jobs at a lock take here
    pub times: Times,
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

/// Sets a lock's paddles from what its file says: so many ground paddles at each end,
/// each of an area and coefficient and wound in a time, and gate paddles at the top
/// letting in at a height and drawn after a delay. What is not said keeps the lock's own.
fn paddles(lock: &mut Lock, c: &RawChamber, d: &RawChamber) -> Result<()> {
    let n = lock.name().to_string();
    let n = n.as_str();
    let mut ground = lock.top_paddles[0].clone();
    let count = c.paddles.or(d.paddles).unwrap_or(2);
    if let Some(a) = quantity(
        &[&c.paddle_area, &d.paddle_area],
        Kind::Area,
        n,
        "paddle_area",
    )? {
        ground.area = a;
    } else if count != 2 {
        // the lock's own paddles share the same total opening among however many there are
        ground.area *= 2.0 / count.max(1) as f64;
    }
    if let Some(raw) = c.culvert.as_ref().or(d.culvert.as_ref()) {
        let read = |t: &str, what: &str| required(&[&Some(t.to_string())], Kind::Length, n, what);
        let mut cv = crate::culvert::Culvert::new(
            read(&raw.length, "culvert length")?,
            read(&raw.width, "culvert width")?,
            read(&raw.height, "culvert height")?,
            raw.bends,
        );
        if raw.rounded == Some(true) {
            cv.entry = crate::culvert::ROUNDED_ENTRY;
        }
        cv.check()?;
        ground.area = cv.area();
        ground.cd = cv.coefficient();
    }
    if let Some(cd) = c.paddle_cd.or(d.paddle_cd) {
        ground.cd = cd;
    }
    if let Some(w) = quantity(&[&c.winding, &d.winding], Kind::Duration, n, "winding")? {
        ground.winding = w;
    }
    let set = |end: &str| -> Vec<Paddle> {
        (1..=count)
            .map(|k| Paddle {
                name: format!("{end} ground paddle {k}"),
                ..ground.clone()
            })
            .collect()
    };
    lock.top_paddles = set("top");
    lock.bottom_paddles = set("bottom");
    let gates = c.gate_paddles.or(d.gate_paddles).unwrap_or(0);
    if gates > 0 {
        let outlet = quantity(
            &[&c.gate_paddle_outlet, &d.gate_paddle_outlet],
            Kind::Length,
            n,
            "gate_paddle_outlet",
        )?
        .unwrap_or(0.0);
        let delay = quantity(
            &[&c.gate_paddle_delay, &d.gate_paddle_delay],
            Kind::Duration,
            n,
            "gate_paddle_delay",
        )?
        .unwrap_or(0.0);
        for k in 1..=gates {
            lock.top_paddles.push(Paddle {
                name: format!("gate paddle {k}"),
                opens_at: delay,
                outlet,
                ..ground.clone()
            });
        }
    }
    Ok(())
}

/// Reads a flight from the text of a flight file.
pub fn parse(text: &str) -> Result<Flight> {
    read(text).map(|f| f.flight)
}

/// Reads everything in a flight file: the flight, and its water when it says.
pub fn read(text: &str) -> Result<File> {
    let raw: RawFile =
        toml::from_str(text).map_err(|e| Error::File(e.to_string().trim_end().to_string()))?;
    let flight = flight_of(&raw)?;
    let water = match &raw.summit {
        Some(s) => Some(water_of(s, &raw.reservoir, &flight)?),
        None if !raw.reservoir.is_empty() => {
            return Err(Error::File("reservoirs need a [summit] to feed".into()))
        }
        None => None,
    };
    let times = match &raw.times {
        Some(t) => times_of(t)?,
        None => Times::default(),
    };
    Ok(File {
        flight,
        water,
        times,
    })
}

fn water_of(raw: &RawSummit, reservoirs: &[RawReservoir], flight: &Flight) -> Result<Water> {
    let top = &flight.steps[0].lock;
    let mut ends = vec![End {
        name: top.name().to_string(),
        lockful: top.chamber.lockful(),
        rise: top.chamber.rise,
        leak: top.leak,
    }];
    for e in &raw.end {
        let n = e.name.as_str();
        let rise = required(&[&Some(e.rise.clone())], Kind::Length, n, "rise")?;
        let flow = quantity(&[&e.leak], Kind::Flow, n, "leak")?.unwrap_or(0.0);
        ends.push(End {
            name: n.to_string(),
            lockful: required(&[&Some(e.lockful.clone())], Kind::Volume, n, "lockful")?,
            rise,
            leak: Leak { flow, head: rise },
        });
    }
    let lining = match &raw.lining {
        None => loss::lining("puddled clay").expect("a known lining"),
        Some(t) => match loss::lining(t) {
            Some(v) => v,
            None => required(&[&Some(t.clone())], Kind::Length, "summit", "lining")?,
        },
    };
    let mut pumps = Vec::new();
    for p in &raw.pump {
        pumps.push(BackPump {
            flow: required(&[&Some(p.flow.clone())], Kind::Flow, "pump", "flow")?,
            head: required(&[&Some(p.head.clone())], Kind::Length, "pump", "head")?,
            efficiency: p.efficiency.unwrap_or(0.65),
            hours: p.hours.unwrap_or(12.0),
        });
    }
    let summit = Summit {
        pound: flight.top.pound.clone(),
        streams: quantity(&[&raw.streams], Kind::Flow, "summit", "streams")?.unwrap_or(0.0),
        lining,
        pumps,
        ends,
    };
    summit.check()?;
    let n = summit.ends.len();
    let plan = Plan {
        boats: raw.boats.unwrap_or(40.0),
        ends: raw
            .shares
            .clone()
            .unwrap_or_else(|| vec![1.0 / n as f64; n]),
        per_boat: raw.per_boat.unwrap_or(0.75),
        restrictions: if raw.restriction.is_empty() {
            season::usual_restrictions()
        } else {
            restrictions(&raw.restriction)?
        },
        summit_draw: quantity(&[&raw.draw], Kind::Length, "summit", "draw")?.unwrap_or(0.15),
        stoppages: Vec::new(),
    };
    let mut out = Vec::new();
    let mut start = Vec::new();
    for r in reservoirs {
        let n = r.name.as_str();
        let mut curve = Vec::new();
        for (level, volume) in &r.curve {
            curve.push((
                required(&[&Some(level.clone())], Kind::Length, n, "curve level")?,
                required(&[&Some(volume.clone())], Kind::Volume, n, "curve volume")?,
            ));
        }
        let res = Reservoir {
            name: n.to_string(),
            curve,
            draw_off: required(&[&Some(r.draw_off.clone())], Kind::Length, n, "draw_off")?,
            catchment: required(&[&Some(r.catchment.clone())], Kind::Area, n, "catchment")?,
            runoff: r.runoff,
            compensation: quantity(&[&r.compensation], Kind::Flow, n, "compensation")?
                .unwrap_or(0.0),
            feeder: required(&[&Some(r.feeder.clone())], Kind::Flow, n, "feeder")?,
            feeder_loss: r.feeder_loss.unwrap_or(0.0),
        };
        res.check()?;
        let full = r.full.unwrap_or(1.0).clamp(0.0, 1.0);
        start.push(res.dead() + full * (res.capacity() - res.dead()));
        out.push(res);
    }
    Ok(Water {
        summit,
        plan,
        reservoirs: out,
        start,
    })
}

/// A canal's own restrictions, each with the share of the usable storage it comes in at
/// and the share of the boats that still come.
fn restrictions(raw: &[RawRestriction]) -> Result<Vec<season::Restriction>> {
    let mut out = Vec::new();
    for r in raw {
        let share = |v: f64| (0.0..=1.0).contains(&v);
        let per_boat = r.per_boat.unwrap_or(1.0);
        if !(share(r.below) && share(r.boats) && share(per_boat)) {
            return Err(Error::File(format!(
                "restriction {}: below, boats and per_boat are shares from 0 to 1",
                r.name
            )));
        }
        out.push(season::Restriction {
            name: r.name.clone(),
            below: r.below,
            boats: r.boats,
            per_boat,
        });
    }
    Ok(out)
}

/// The times a flight's jobs take, where its file says, the usual where it does not.
fn times_of(raw: &RawTimes) -> Result<Times> {
    let mut t = Times::default();
    let read = |text: &Option<String>, what: &str| quantity(&[text], Kind::Duration, "times", what);
    if let Some(v) = read(&raw.gates, "gates")? {
        t.gates = v;
    }
    if let Some(v) = read(&raw.enter, "enter")? {
        t.enter = v;
    }
    if let Some(v) = read(&raw.leave, "leave")? {
        t.leave = v;
    }
    if let Some(v) = read(&raw.walk, "walk")? {
        t.walk = v;
    }
    if let Some(v) = quantity(&[&raw.within], Kind::Length, "times", "within")? {
        t.within = v;
    }
    let all = [t.gates, t.enter, t.leave, t.walk];
    if all.iter().any(|v| *v < 0.0) || t.within.is_nan() || t.within <= 0.0 {
        return Err(Error::File(
            "times: the jobs cannot take less than nothing, and within must be more".into(),
        ));
    }
    Ok(t)
}

fn flight_of(raw: &RawFile) -> Result<Flight> {
    let top = reach(&raw.top, &raw.pound, "top pound")?;
    let mut steps = Vec::new();
    let mut given = Vec::new();
    for l in &raw.lock {
        let mut lock = Lock::new(chamber(l, &raw.chamber)?);
        paddles(&mut lock, &l.chamber, &raw.chamber)?;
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
        name: raw.name.clone(),
        top,
        steps,
    };
    flight.check()?;
    Ok(flight)
}

/// Reads a flight from a flight file on disk.
pub fn load(path: &std::path::Path) -> Result<Flight> {
    load_file(path).map(|f| f.flight)
}

/// Reads everything in a flight file on disk.
pub fn load_file(path: &std::path::Path) -> Result<File> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::File(format!("{}: {e}", path.display())))?;
    read(&text).map_err(|e| match e {
        Error::File(m) => Error::File(format!("{}: {m}", path.display())),
        other => other,
    })
}
