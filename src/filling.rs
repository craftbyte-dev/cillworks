//! How long a chamber takes to fill or empty through its paddles.
//!
//! Each paddle is an orifice: it passes `cd a sqrt(2 g H)` under a head H, where a is how
//! far it has been wound open. Paddles are wound up over some seconds, so the opening
//! grows from nothing. The chamber rises at the total flow over its surface area, and the
//! head falls as it does, so the flow tails away and a chamber is called full when it is
//! within a few centimetres of the pound.
//!
//! A gate paddle lets water in partway up the chamber: below its outlet it spouts free
//! onto whatever lies under it, which is why a keeper waits for the ground paddles to
//! cover it first.

use crate::chamber::Chamber;
use crate::error::{Error, Result};
use crate::units::GRAVITY;

/// One paddle or a pair worked together.
#[derive(Debug, Clone, PartialEq)]
pub struct Paddle {
    pub name: String,
    /// the opening wound fully up, m2
    pub area: f64,
    /// discharge coefficient of the opening and its culvert together
    pub cd: f64,
    /// seconds after the start that winding begins
    pub opens_at: f64,
    /// seconds it takes to wind fully up; nought for one dropped open
    pub winding: f64,
    /// height of the outlet in the chamber, for a gate paddle; nought for a ground paddle
    pub outlet: f64,
}

impl Paddle {
    /// A ground paddle wound up from the start.
    pub fn ground(name: &str, area: f64, cd: f64, winding: f64) -> Paddle {
        Paddle {
            name: name.to_string(),
            area,
            cd,
            opens_at: 0.0,
            winding,
            outlet: 0.0,
        }
    }

    /// How much of the opening is wound up at a time.
    pub fn opening(&self, t: f64) -> f64 {
        if t < self.opens_at {
            0.0
        } else if self.winding <= 0.0 || t >= self.opens_at + self.winding {
            self.area
        } else {
            self.area * (t - self.opens_at) / self.winding
        }
    }

    fn check(&self) -> Result<()> {
        let fine = self.area.is_finite()
            && self.area > 0.0
            && self.cd > 0.0
            && self.cd <= 1.0
            && self.opens_at.is_finite()
            && self.opens_at >= 0.0
            && self.winding.is_finite()
            && self.winding >= 0.0
            && self.outlet.is_finite()
            && self.outlet >= 0.0;
        if fine {
            Ok(())
        } else {
            Err(Error::Filling(format!(
                "paddle {} needs an opening, a coefficient from 0 to 1 and times not below nought",
                self.name
            )))
        }
    }
}

/// The chamber's level and the flow at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub t: f64,
    /// height of the water in the chamber above the lower pound
    pub level: f64,
    pub flow: f64,
}

/// A fill or an emptying worked through.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// seconds until the chamber is within `within` of the pound
    pub time: f64,
    pub peak_flow: f64,
    /// fastest rise or fall of the water, m/s
    pub peak_rate: f64,
    pub samples: Vec<Sample>,
    pub warnings: Vec<String>,
}

/// Fills a chamber from empty through its paddles until it is within `within` of the
/// upper pound, stepping `step` seconds at a time.
pub fn fill(chamber: &Chamber, paddles: &[Paddle], within: f64, step: f64) -> Result<Run> {
    work(chamber, paddles, within, step, true)
}

/// Empties a full chamber through its paddles until it is within `within` of the lower
/// pound. Every paddle discharges below the lower water, so outlets play no part.
pub fn empty(chamber: &Chamber, paddles: &[Paddle], within: f64, step: f64) -> Result<Run> {
    work(chamber, paddles, within, step, false)
}

/// The time an upright chamber takes to fill through one orifice dropped open:
/// `2 A (sqrt(H) - sqrt(h)) / (cd a sqrt(2g))` from a head H to a head h.
pub fn orifice_time(area: f64, opening: f64, cd: f64, head: f64, within: f64) -> f64 {
    2.0 * area * (head.sqrt() - within.sqrt()) / (cd * opening * (2.0 * GRAVITY).sqrt())
}

fn work(
    chamber: &Chamber,
    paddles: &[Paddle],
    within: f64,
    step: f64,
    filling: bool,
) -> Result<Run> {
    chamber.check()?;
    if paddles.is_empty() {
        return Err(Error::Filling("there are no paddles".into()));
    }
    for p in paddles {
        p.check()?;
    }
    if !(within > 0.0 && within < chamber.rise && step > 0.0 && step.is_finite()) {
        return Err(Error::Filling(
            "the margin must lie within the rise and the step must be more than nothing".into(),
        ));
    }
    let rise = chamber.rise;
    // the head on each paddle with the chamber at a level
    let flow = |t: f64, z: f64| -> f64 {
        paddles
            .iter()
            .map(|p| {
                let head = if filling { rise - z.max(p.outlet) } else { z };
                p.cd * p.opening(t) * (2.0 * GRAVITY * head.max(0.0)).sqrt()
            })
            .sum()
    };
    let rate = |t: f64, z: f64| flow(t, z) / chamber.area_at(z) * if filling { 1.0 } else { -1.0 };
    let done = |z: f64| {
        if filling {
            rise - z <= within
        } else {
            z <= within
        }
    };

    let mut warnings = Vec::new();
    if filling {
        for p in paddles.iter().filter(|p| p.outlet > 0.0) {
            // the level when the paddle starts to open, before it can matter
            let mut z = 0.0;
            let mut t = 0.0;
            while t < p.opens_at && !done(z) {
                z += rate(t, z) * step;
                t += step;
            }
            if z < p.outlet {
                warnings.push(format!(
                    "{} opens with its outlet {:.2} m above the water",
                    p.name,
                    p.outlet - z
                ));
            }
        }
    }

    let mut t = 0.0;
    let mut z = if filling { 0.0 } else { rise };
    let mut samples = vec![Sample {
        t,
        level: z,
        flow: flow(t, z),
    }];
    let (mut peak_flow, mut peak_rate) = (0.0_f64, 0.0_f64);
    let limit = 24.0 * 3600.0;
    while !done(z) {
        if t > limit {
            return Err(Error::Filling("the chamber does not fill in a day".into()));
        }
        // a fourth order Runge-Kutta step on the level
        let k1 = rate(t, z);
        let k2 = rate(t + step / 2.0, z + k1 * step / 2.0);
        let k3 = rate(t + step / 2.0, z + k2 * step / 2.0);
        let k4 = rate(t + step, z + k3 * step);
        z += step * (k1 + 2.0 * k2 + 2.0 * k3 + k4) / 6.0;
        z = z.clamp(0.0, rise);
        t += step;
        let q = flow(t, z);
        peak_flow = peak_flow.max(q);
        peak_rate = peak_rate.max(rate(t, z).abs());
        samples.push(Sample {
            t,
            level: z,
            flow: q,
        });
    }
    Ok(Run {
        time: t,
        peak_flow,
        peak_rate,
        samples,
        warnings,
    })
}

/// The share of a boat's weight her ropes should be asked to hold while a chamber fills,
/// a guide long used for barges in rising chambers.
pub const HAWSER_LIMIT: f64 = 1.0 / 600.0;

/// The greatest pull on a boat's ropes during a fill, N.
///
/// As the inflow quickens, the water in the chamber is pushed along it and a boat lying in
/// it is pushed with it: the pull is her mass times the rate the flow grows, over the
/// chamber's wetted section, `m (dQ/dt) / (B h)`. It is greatest early, when the paddles
/// are still being wound and the water is shallow.
pub fn hawser(chamber: &Chamber, run: &Run, mass: f64) -> f64 {
    run.samples
        .windows(2)
        .filter(|w| w[1].t > w[0].t)
        .map(|w| {
            let dq = (w[1].flow - w[0].flow) / (w[1].t - w[0].t);
            let depth = chamber.depth + w[0].level;
            mass * dq.abs() / (chamber.width_at(w[0].level) * depth)
        })
        .fold(0.0, f64::max)
}
