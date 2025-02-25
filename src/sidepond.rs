//! Side ponds: basins beside a chamber that keep part of each lockful for the next fill.
//!
//! Emptying, the chamber is let into the highest pond until the two levels meet, then
//! into the next, and only what is left goes to the lower pound. Filling, the ponds are
//! let back in lowest first, and only the top of the chamber comes from above. With n
//! ponds each the size of the chamber, set at the right heights, a fill takes 2/(n+2) of
//! a lockful from above and saves n/(n+2).
//!
//! Heights are measured in the chamber, up from the lower pound's water.

use crate::chamber::Chamber;
use crate::error::{Error, Result};

/// A pond: its plan area, the height of its floor where the culvert meets it, and the
/// height of its walls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pond {
    pub area: f64,
    pub floor: f64,
    pub top: f64,
}

/// What the ponds settle to after the chamber has been worked enough times that every
/// cycle is like the last.
#[derive(Debug, Clone, PartialEq)]
pub struct Steady {
    /// water a fill takes from the upper pound
    pub from_upper: f64,
    /// water an emptying sends to the lower pound
    pub to_lower: f64,
    /// the share of a lockful the ponds save
    pub saving: f64,
    /// the level in each pond with the chamber full, before emptying
    pub levels: Vec<f64>,
    /// the cycles worked before it settled
    pub cycles: usize,
}

/// The saving of n ponds each the size of the chamber, ideally set.
pub fn ideal_saving(n: usize) -> f64 {
    n as f64 / (n as f64 + 2.0)
}

/// n ponds each the size of the chamber with their floors set so that each takes one
/// slice of the chamber and gives it all back: the chamber is cut into n + 2 slices, the
/// top two come from above and go below, and pond k from the top keeps slice k + 1.
pub fn ideal(chamber: &Chamber, n: usize) -> Vec<Pond> {
    let s = chamber.rise / (n as f64 + 2.0);
    let area = chamber.mean_area();
    (1..=n)
        .map(|k| {
            let floor = (n + 1 - k) as f64 * s;
            Pond {
                area,
                floor,
                top: floor + 1.5 * s,
            }
        })
        .collect()
}

/// Ok when the ponds can be worked with the chamber.
pub fn check(chamber: &Chamber, ponds: &[Pond]) -> Result<()> {
    if ponds.is_empty() {
        return Err(Error::Ponds("there are no ponds".into()));
    }
    for (i, p) in ponds.iter().enumerate() {
        let n = i + 1;
        if !(p.area.is_finite() && p.area > 0.0) {
            return Err(Error::Ponds(format!("pond {n} has no area")));
        }
        if !(p.floor.is_finite() && p.top.is_finite() && p.top > p.floor) {
            return Err(Error::Ponds(format!(
                "pond {n} has its top below its floor"
            )));
        }
        if p.floor >= chamber.rise || p.top <= 0.0 {
            return Err(Error::Ponds(format!(
                "pond {n} lies wholly above or below the chamber"
            )));
        }
    }
    Ok(())
}

/// Finds where the chamber at `z` and a pond at `y` come to rest when the culvert between
/// them is opened, returning the new chamber and pond levels.
pub fn meet(chamber: &Chamber, z: f64, pond: &Pond, y: f64) -> (f64, f64) {
    if z > y {
        // the chamber runs into the pond, which can rise no higher than its walls
        let room = (pond.top - y).max(0.0) * pond.area;
        let e = solve(|e| chamber.volume_between(e, z) - pond.area * (e - y), y, z);
        if pond.area * (e - y) <= room {
            (e, e)
        } else {
            let e = solve(|e| chamber.volume_between(e, z) - room, 0.0_f64.min(y), z);
            (e, pond.top)
        }
    } else if y > z && y > pond.floor {
        // the pond runs into the chamber, but no lower than its own floor
        let e = solve(|e| pond.area * (y - e) - chamber.volume_between(z, e), z, y);
        if e >= pond.floor {
            (e, e)
        } else {
            let gain = pond.area * (y - pond.floor);
            let e = solve(|e| gain - chamber.volume_between(z, e), z, y.max(z + gain));
            (e, pond.floor)
        }
    } else {
        (z, y)
    }
}

/// The root of a function that falls from positive at `low` to negative at `high`.
fn solve(f: impl Fn(f64) -> f64, mut low: f64, mut high: f64) -> f64 {
    for _ in 0..200 {
        let mid = 0.5 * (low + high);
        if f(mid) > 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

/// Empties a full chamber through the ponds in turn and then to the lower pound,
/// returning the water sent below.
pub fn empty(chamber: &Chamber, ponds: &[Pond], levels: &mut [f64]) -> f64 {
    let mut z = chamber.rise;
    for (pond, y) in ponds.iter().zip(levels.iter_mut()) {
        let (nz, ny) = meet(chamber, z, pond, *y);
        z = nz;
        *y = ny;
    }
    chamber.volume_between(0.0, z)
}

/// Fills an empty chamber from the ponds, lowest first, and then from the upper pound,
/// returning the water taken from above.
pub fn fill(chamber: &Chamber, ponds: &[Pond], levels: &mut [f64]) -> f64 {
    let mut z = 0.0;
    for (pond, y) in ponds.iter().zip(levels.iter_mut()).rev() {
        let (nz, ny) = meet(chamber, z, pond, *y);
        z = nz;
        *y = ny;
    }
    chamber.volume_between(z, chamber.rise)
}

/// Works the chamber from ponds standing at their floors until each cycle is like the
/// last, and reports what it settles to.
pub fn steady(chamber: &Chamber, ponds: &[Pond]) -> Result<Steady> {
    chamber.check()?;
    check(chamber, ponds)?;
    let mut levels: Vec<f64> = ponds.iter().map(|p| p.floor).collect();
    let mut last = f64::NAN;
    for cycle in 1..=10_000 {
        let before = levels.clone();
        let to_lower = empty(chamber, ponds, &mut levels);
        let from_upper = fill(chamber, ponds, &mut levels);
        if (from_upper - last).abs() < 1e-9 * chamber.lockful() {
            return Ok(Steady {
                from_upper,
                to_lower,
                saving: 1.0 - from_upper / chamber.lockful(),
                levels: before,
                cycles: cycle,
            });
        }
        last = from_upper;
    }
    Err(Error::Ponds("the ponds never settle".into()))
}
