//! A feeder reservoir: what it holds, what runs into it, and what it can send down the
//! feeder to the summit.
//!
//! What a reservoir holds is read from its stage and storage table, the level against
//! the volume, as surveyed. Rain on its catchment runs in, a share of it, and the
//! surface loses to the air. It owes the river below its compensation water before the
//! canal gets anything, and the feeder can carry only so much and loses some on the way.
//! Below the draw off the water cannot be had at all.

use crate::error::{Error, Result};

/// A reservoir.
#[derive(Debug, Clone, PartialEq)]
pub struct Reservoir {
    pub name: String,
    /// the level and the volume held at it, from the bottom up
    pub curve: Vec<(f64, f64)>,
    /// the level of the draw off, below which the water is dead
    pub draw_off: f64,
    /// the catchment draining to it, m2
    pub catchment: f64,
    /// the share of rain on the catchment that reaches the reservoir
    pub runoff: f64,
    /// owed to the river below, m3/s
    pub compensation: f64,
    /// what the feeder can carry, m3/s
    pub feeder: f64,
    /// the share of the feeder's flow lost before the summit
    pub feeder_loss: f64,
}

/// One day of a reservoir's working.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Day {
    /// the volume held at the end of the day
    pub volume: f64,
    pub inflow: f64,
    pub evaporation: f64,
    pub compensation: f64,
    /// sent down the feeder
    pub released: f64,
    /// reaching the summit
    pub delivered: f64,
    /// asked for and not delivered
    pub short: f64,
    pub spilt: f64,
}

/// Interpolates along a table of pairs that rises in both, clamped at its ends.
fn along(table: &[(f64, f64)], x: f64, forward: bool) -> f64 {
    let pick = |p: &(f64, f64)| if forward { (p.0, p.1) } else { (p.1, p.0) };
    let first = pick(&table[0]);
    if x <= first.0 {
        return first.1;
    }
    for w in table.windows(2) {
        let (a, b) = (pick(&w[0]), pick(&w[1]));
        if x <= b.0 {
            return a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0);
        }
    }
    pick(&table[table.len() - 1]).1
}

impl Reservoir {
    /// Ok when the reservoir can be worked.
    pub fn check(&self) -> Result<()> {
        let fail = |m: &str| Err(Error::Reservoir(format!("{}: {m}", self.name)));
        if self.curve.len() < 2 {
            return fail("the stage and storage table needs two rows or more");
        }
        if self
            .curve
            .windows(2)
            .any(|w| !(w[1].0 > w[0].0 && w[1].1 > w[0].1))
        {
            return fail("the stage and storage table must rise in both level and volume");
        }
        if self
            .curve
            .iter()
            .any(|p| !p.0.is_finite() || !p.1.is_finite() || p.1 < 0.0)
        {
            return fail("the stage and storage table has a level or volume that is no number");
        }
        let numbers = [
            self.draw_off,
            self.catchment,
            self.runoff,
            self.compensation,
            self.feeder,
            self.feeder_loss,
        ];
        if numbers.iter().any(|v| !v.is_finite() || *v < 0.0)
            || self.runoff > 1.0
            || self.feeder_loss >= 1.0
        {
            return fail("the catchment, flows and shares must be numbers not below nought, the shares under one");
        }
        Ok(())
    }

    /// The volume held at a level.
    pub fn volume_at(&self, level: f64) -> f64 {
        along(&self.curve, level, true)
    }

    /// The level at which a volume stands.
    pub fn level_of(&self, volume: f64) -> f64 {
        along(&self.curve, volume, false)
    }

    /// The volume held when full.
    pub fn capacity(&self) -> f64 {
        self.curve[self.curve.len() - 1].1
    }

    /// The volume below the draw off, which cannot be used.
    pub fn dead(&self) -> f64 {
        self.volume_at(self.draw_off)
    }

    /// The water surface at a volume, from the slope of the table there, m2.
    pub fn surface(&self, volume: f64) -> f64 {
        let level = self.level_of(volume);
        let dh = 0.05;
        let (lo, hi) = (self.volume_at(level - dh), self.volume_at(level + dh));
        let span = if hi > lo { 2.0 * dh } else { 1.0 };
        ((hi - lo) / span).max(0.0)
    }

    /// Works a day: the rain and the evaporation in mm, and the delivery asked for at
    /// the summit, m3.
    pub fn day(&self, volume: f64, rain: f64, evaporation: f64, asked: f64) -> Day {
        const DAY: f64 = 86_400.0;
        let inflow = self.catchment * rain.max(0.0) / 1000.0 * self.runoff;
        let evaporation = self.surface(volume) * evaporation.max(0.0) / 1000.0;
        let mut v = (volume + inflow - evaporation).max(0.0);
        let usable = |v: f64| (v - self.dead()).max(0.0);
        let compensation = (self.compensation * DAY).min(usable(v));
        v -= compensation;
        let want = asked.max(0.0) / (1.0 - self.feeder_loss);
        let released = want.min(self.feeder * DAY).min(usable(v));
        v -= released;
        let delivered = released * (1.0 - self.feeder_loss);
        let spilt = (v - self.capacity()).max(0.0);
        v -= spilt;
        Day {
            volume: v,
            inflow,
            evaporation,
            compensation,
            released,
            delivered,
            short: (asked.max(0.0) - delivered).max(0.0),
            spilt,
        }
    }

    /// Works a run of days from a starting volume, each given as rain, evaporation and
    /// the delivery asked for.
    pub fn run(&self, start: f64, days: &[(f64, f64, f64)]) -> Result<Vec<Day>> {
        self.check()?;
        let mut v = start.clamp(0.0, self.capacity());
        Ok(days
            .iter()
            .map(|&(rain, evap, asked)| {
                let d = self.day(v, rain, evap, asked);
                v = d.volume;
                d
            })
            .collect())
    }
}
