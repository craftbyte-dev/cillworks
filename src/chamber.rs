//! A lock chamber: its length between the gates, its width, how far it rises, and the
//! cills a boat must keep clear of.
//!
//! Heights in a chamber are measured up from the lower pound's water, so the chamber is
//! empty at 0 and full at its rise. Most chambers have upright walls; a turf sided chamber
//! has banks that slope back above some height, and takes more water for the same rise.

use crate::error::{gather, Error, Result};

/// Banks that slope back above some height: `slope` metres out for each metre up, on each
/// side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Batter {
    pub from: f64,
    pub slope: f64,
}

/// A lock chamber.
#[derive(Debug, Clone, PartialEq)]
pub struct Chamber {
    pub name: String,
    /// between the gates, at the walls
    pub length: f64,
    /// between the walls, low down where a boat lies
    pub width: f64,
    /// from the lower pound's water to the upper pound's
    pub rise: f64,
    /// how far the upper cill reaches into the chamber; a boat going down must lie clear
    /// of it or hang on it as the water falls
    pub cill: f64,
    /// water over the lower cill at the lower pound's level
    pub depth: f64,
    pub batter: Option<Batter>,
}

impl Chamber {
    /// A chamber with upright walls.
    pub fn new(name: &str, length: f64, width: f64, rise: f64) -> Chamber {
        Chamber {
            name: name.to_string(),
            length,
            width,
            rise,
            cill: 0.0,
            depth: 1.2,
            batter: None,
        }
    }

    /// The reasons the chamber cannot be used, empty when it can.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !positive(self.length) {
            out.push(format!(
                "{}: the length must be more than nothing",
                self.name
            ));
        }
        if !positive(self.width) {
            out.push(format!(
                "{}: the width must be more than nothing",
                self.name
            ));
        }
        if !positive(self.rise) {
            out.push(format!("{}: the rise must be more than nothing", self.name));
        }
        if !(self.cill.is_finite()
            && self.cill >= 0.0
            && (self.cill < self.length || !positive(self.length)))
        {
            out.push(format!(
                "{}: the cill must lie within the chamber",
                self.name
            ));
        }
        if !(self.depth.is_finite() && self.depth >= 0.0) {
            out.push(format!(
                "{}: the depth over the cill cannot be below nothing",
                self.name
            ));
        }
        if let Some(b) = self.batter {
            if !(b.from.is_finite() && b.from >= 0.0 && b.slope.is_finite() && b.slope >= 0.0) {
                out.push(format!(
                    "{}: the batter must start at or above the lower water and slope outward",
                    self.name
                ));
            }
        }
        out
    }

    /// Ok when the chamber can be used, or every reason it cannot.
    pub fn check(&self) -> Result<()> {
        gather(self.problems(), Error::Chamber)
    }

    /// The width of the water surface at a height in the chamber.
    pub fn width_at(&self, z: f64) -> f64 {
        match self.batter {
            Some(b) if z > b.from => self.width + 2.0 * b.slope * (z - b.from),
            _ => self.width,
        }
    }

    /// The area of the water surface at a height in the chamber.
    pub fn area_at(&self, z: f64) -> f64 {
        self.length * self.width_at(z)
    }

    /// The water between two heights in the chamber, the lower given first.
    pub fn volume_between(&self, low: f64, high: f64) -> f64 {
        if high <= low {
            return 0.0;
        }
        let upright = self.length * self.width * (high - low);
        let sloped = match self.batter {
            Some(b) => {
                // the banks add a triangle of water on each side above `from`
                let above = |z: f64| (z - b.from).max(0.0);
                self.length * b.slope * (above(high).powi(2) - above(low).powi(2))
            }
            None => 0.0,
        };
        upright + sloped
    }

    /// The water a chamber takes to fill from the lower pound's level to the upper's.
    pub fn lockful(&self) -> f64 {
        self.volume_between(0.0, self.rise)
    }

    /// The length a boat may use going down: the chamber less the upper cill.
    pub fn usable_length(&self) -> f64 {
        self.length - self.cill
    }

    /// The mean surface area over the rise: the lockful over the rise, which is what a
    /// pound's level changes are worked from.
    pub fn mean_area(&self) -> f64 {
        self.lockful() / self.rise
    }
}
