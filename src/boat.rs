//! Boats: how big they are, what they displace, and whether they fit a chamber.
//!
//! A boat's displacement matters to the water account as much as the chamber does, for a
//! boat that floats into a chamber pushes its own volume of water out ahead of it.

use crate::chamber::Chamber;
use crate::error::{gather, Error, Result};
use crate::units::WATER;

/// The room a boat should have each side and at each end, m: a hand's breadth beside
/// it, and enough at the ends that the gates close without touching.
pub const BEAM_ROOM: f64 = 0.05;
pub const LENGTH_ROOM: f64 = 0.15;
/// Water a boat should keep under her over a cill, m.
pub const KEEL_ROOM: f64 = 0.15;

/// A boat.
#[derive(Debug, Clone, PartialEq)]
pub struct Boat {
    pub name: String,
    pub length: f64,
    pub beam: f64,
    pub draught: f64,
    /// how full the hull is below the water, from 0 to 1
    pub block: f64,
}

/// The kinds of boat a canal sees, with sizes typical of each.
pub const KINDS: [(&str, f64, f64, f64, f64); 7] = [
    ("narrowboat", 21.34, 2.08, 0.60, 0.82),
    ("short narrowboat", 17.68, 2.08, 0.55, 0.82),
    ("working narrowboat", 21.95, 2.13, 1.07, 0.88),
    ("widebeam", 18.29, 3.66, 0.70, 0.80),
    ("cruiser", 9.14, 3.05, 0.75, 0.45),
    ("dutch barge", 18.0, 4.0, 0.95, 0.85),
    ("canoe", 4.5, 0.8, 0.15, 0.40),
];

impl Boat {
    pub fn new(name: &str, length: f64, beam: f64, draught: f64, block: f64) -> Boat {
        Boat {
            name: name.to_string(),
            length,
            beam,
            draught,
            block,
        }
    }

    /// A boat of one of the kinds in [`KINDS`].
    pub fn of_kind(kind: &str) -> Option<Boat> {
        let k = kind.trim().to_lowercase();
        KINDS
            .iter()
            .find(|row| row.0 == k)
            .map(|&(name, l, b, t, cb)| Boat::new(name, l, b, t, cb))
    }

    /// The reasons the boat cannot be used, empty when it can.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (what, v) in [
            ("length", self.length),
            ("beam", self.beam),
            ("draught", self.draught),
        ] {
            if !(v.is_finite() && v > 0.0) {
                out.push(format!(
                    "{}: the {what} must be more than nothing",
                    self.name
                ));
            }
        }
        if !(self.block > 0.0 && self.block <= 1.0) {
            out.push(format!(
                "{}: the block coefficient must be above 0 and at most 1",
                self.name
            ));
        }
        out
    }

    /// Ok when the boat can be used, or every reason she cannot.
    pub fn check(&self) -> Result<()> {
        gather(self.problems(), Error::Boat)
    }

    /// The water the boat pushes aside, m3.
    pub fn displacement(&self) -> f64 {
        self.length * self.beam * self.draught * self.block
    }

    /// What the boat weighs, kg.
    pub fn mass(&self) -> f64 {
        self.displacement() * WATER
    }

    /// Why the boat will not go through a chamber, or an empty list when she will.
    /// Going down she must lie clear of the upper cill, so a boat that fits going up can
    /// still be too long to come down.
    pub fn misfits(&self, chamber: &Chamber, down: bool) -> Vec<String> {
        let mut out = Vec::new();
        let room = if down {
            chamber.usable_length()
        } else {
            chamber.length
        };
        if self.length + LENGTH_ROOM > room {
            out.push(format!(
                "{} is {:.2} m long and {} has {:.2} m{}",
                self.name,
                self.length,
                chamber.name,
                room,
                if down { " clear of the cill" } else { "" }
            ));
        }
        if self.beam + 2.0 * BEAM_ROOM > chamber.width {
            out.push(format!(
                "{} is {:.2} m in the beam and {} is {:.2} m wide",
                self.name, self.beam, chamber.name, chamber.width
            ));
        }
        if self.draught + KEEL_ROOM > chamber.depth {
            out.push(format!(
                "{} draws {:.2} m and {} has {:.2} m over the cill",
                self.name, self.draught, chamber.name, chamber.depth
            ));
        }
        out
    }
}
