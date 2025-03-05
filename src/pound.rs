//! A pound: the length of canal between two locks, and how its level moves.
//!
//! Its level is the depth of water over the bed. At top water level the bywash weir
//! begins to spill and anything more runs round the lock to the pound below. A lockful
//! taken from a long pound is hardly seen; taken from a short pound in a flight it can
//! drop the level far enough to put the next boat on the bottom.

use crate::error::{Error, Result};
use crate::units::GRAVITY;

/// The weir that carries a pound's surplus round the lock below it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weir {
    /// the crest's length across the flow
    pub length: f64,
    /// the height of the crest above the bed
    pub crest: f64,
    /// discharge coefficient in `Q = c L sqrt(2g) h^1.5`; a broad crest is about 0.35
    pub coefficient: f64,
}

/// A pound.
#[derive(Debug, Clone, PartialEq)]
pub struct Pound {
    pub name: String,
    pub length: f64,
    /// the bed's width
    pub bed: f64,
    /// how far the banks run out for each metre up
    pub batter: f64,
    /// the depth over the bed at top water level
    pub depth: f64,
    /// basins, wharves and winding holes, which add surface but little else
    pub extra: f64,
    pub weir: Option<Weir>,
    /// the height of the towpath above the bed; water over it floods the bank
    pub bank: f64,
}

impl Pound {
    /// A pound with the usual trapezoidal section and a weir at top water level.
    pub fn new(name: &str, length: f64, bed: f64, depth: f64) -> Pound {
        Pound {
            name: name.to_string(),
            length,
            bed,
            batter: 1.5,
            depth,
            extra: 0.0,
            weir: Some(Weir {
                length: 3.0,
                crest: depth,
                coefficient: 0.35,
            }),
            bank: depth + 0.45,
        }
    }

    /// Ok when the pound can be used, or every reason it cannot.
    pub fn check(&self) -> Result<()> {
        let mut out = Vec::new();
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let not_negative = |v: f64| v.is_finite() && v >= 0.0;
        if !positive(self.length) {
            out.push("the length must be more than nothing");
        }
        if !not_negative(self.bed) || !not_negative(self.batter) || self.bed + self.batter <= 0.0 {
            out.push("the section needs a bed or sloping banks");
        }
        if !positive(self.depth) {
            out.push("the depth must be more than nothing");
        }
        if !not_negative(self.extra) {
            out.push("extra surface cannot be below nothing");
        }
        if !(self.bank.is_finite() && self.bank >= self.depth) {
            out.push("the bank must stand at or above top water level");
        }
        if let Some(w) = self.weir {
            if !(positive(w.length) && positive(w.coefficient) && not_negative(w.crest)) {
                out.push("the weir needs a length, a coefficient and a crest");
            }
        }
        if out.is_empty() {
            Ok(())
        } else {
            Err(Error::Pound(format!("{}: {}", self.name, out.join("; "))))
        }
    }

    /// The width of the water at a depth.
    pub fn width_at(&self, depth: f64) -> f64 {
        self.bed + 2.0 * self.batter * depth.max(0.0)
    }

    /// The water's surface area at a depth.
    pub fn surface(&self, depth: f64) -> f64 {
        self.length * self.width_at(depth) + self.extra
    }

    /// The water between two depths, the shallower first.
    pub fn volume_between(&self, low: f64, high: f64) -> f64 {
        let (low, high) = (low.max(0.0), high.max(0.0));
        if high <= low {
            return 0.0;
        }
        let section = |d: f64| self.bed * d + self.batter * d * d;
        self.length * (section(high) - section(low)) + self.extra * (high - low)
    }

    /// The depth after the pound gains `volume` (or gives, when negative) from `depth`.
    /// A pound that gives more than it holds is dry, at nought.
    pub fn depth_after(&self, depth: f64, volume: f64) -> f64 {
        // the volume above the bed is a quadratic in depth: solve it afresh
        let a = self.length * self.batter;
        let b = self.length * self.bed + self.extra;
        let target = self.volume_between(0.0, depth) + volume;
        if target <= 0.0 {
            return 0.0;
        }
        if a == 0.0 {
            return target / b;
        }
        (-b + (b * b + 4.0 * a * target).sqrt()) / (2.0 * a)
    }

    /// The fall in level from taking `volume` at top water level, the figure a lock
    /// keeper watches in a flight.
    pub fn drop_for(&self, volume: f64) -> f64 {
        self.depth - self.depth_after(self.depth, -volume)
    }

    /// The flow over the bywash weir at a depth.
    pub fn spill(&self, depth: f64) -> f64 {
        match self.weir {
            Some(w) if depth > w.crest => {
                let h = depth - w.crest;
                w.coefficient * w.length * (2.0 * GRAVITY).sqrt() * h.powf(1.5)
            }
            _ => 0.0,
        }
    }

    /// The depth after the weir has spilled for `duration` seconds from `depth`, with
    /// `inflow` coming in meanwhile, and the water it spilled.
    pub fn spill_for(&self, depth: f64, inflow: f64, duration: f64) -> (f64, f64) {
        let step = 1.0_f64.min(duration.max(0.0));
        let mut t = 0.0;
        let mut d = depth;
        let mut spilt = 0.0;
        while t < duration {
            let dt = step.min(duration - t);
            let out = self.spill(d) * dt;
            spilt += out;
            d = self.depth_after(d, inflow * dt - out);
            t += dt;
        }
        (d, spilt)
    }

    /// Whether water at a depth stands over the bank.
    pub fn floods(&self, depth: f64) -> bool {
        depth > self.bank
    }
}
