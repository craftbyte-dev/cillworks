//! Working boats through a flight and following the water in every pound and chamber.
//!
//! Each pound and chamber holds some content: its water and any boat floating in it,
//! which sets its level. Drawing a paddle between two neighbours lets them come level,
//! keeping their content between them; opening the gates and moving a boat across then
//! changes nothing, for the water runs in behind her as she goes. So the passages of
//! [`crate::passage`] fall out of levelling alone, boats' displacements and all, and a
//! short pound in a flight is seen to fall when the chamber below it fills and to rise
//! and spill over its bywash when the chamber above it empties.

use crate::boat::{Boat, KEEL_ROOM};
use crate::error::Result;
use crate::flight::Flight;
use crate::passage::{Direction, Level};

/// A pound or a chamber in a flight, by its place: pounds counted from the top pound at
/// 0, chambers from the top lock at 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Body {
    Reach(usize),
    Chamber(usize),
}

/// What one boat's passage through the flight did.
#[derive(Debug, Clone, PartialEq)]
pub struct Passage {
    pub boat: String,
    pub direction: Direction,
    /// content taken from the top pound
    pub from_top: f64,
    /// content given to the bottom pound, spills included
    pub to_bottom: f64,
    /// locks she found against her
    pub turned: usize,
    /// the lowest depth each pound fell to while she was working through
    pub lowest: Vec<f64>,
    /// the water each pound sent over its bywash afterwards
    pub spilt: Vec<f64>,
    /// pounds that fell under her keel or rose over the bank
    pub warnings: Vec<String>,
}

/// The water in a flight.
#[derive(Debug, Clone, PartialEq)]
pub struct Works {
    pub flight: Flight,
    reaches: Vec<f64>,
    chambers: Vec<f64>,
    /// the lower water level of each chamber, above the datum
    bases: Vec<f64>,
}

impl Works {
    /// The flight with every pound at top water level and every chamber standing as
    /// given.
    pub fn new(flight: &Flight, start: Level) -> Result<Works> {
        flight.check()?;
        let reaches = flight
            .reaches()
            .iter()
            .map(|r| r.pound.volume_between(0.0, r.pound.depth))
            .collect();
        let mut bases = Vec::new();
        let mut top = flight.top.level;
        for step in &flight.steps {
            let base = top - step.lock.chamber.rise;
            bases.push(base);
            top = match &step.below {
                Some(r) => r.level,
                None => base,
            };
        }
        let mut w = Works {
            flight: flight.clone(),
            reaches,
            chambers: vec![0.0; flight.steps.len()],
            bases,
        };
        for i in 0..w.chambers.len() {
            let level = match start {
                Level::Full => w.bases[i] + w.flight.steps[i].lock.chamber.rise,
                Level::Empty => w.bases[i],
            };
            w.chambers[i] = w.volume(Body::Chamber(i), level);
        }
        Ok(w)
    }

    /// The body above a chamber.
    pub fn above(&self, i: usize) -> Body {
        if i == 0 {
            return Body::Reach(0);
        }
        match self.flight.steps[i - 1].below {
            Some(_) => Body::Reach(self.reach_below(i - 1)),
            None => Body::Chamber(i - 1),
        }
    }

    /// The body below a chamber.
    pub fn below(&self, i: usize) -> Body {
        match self.flight.steps[i].below {
            Some(_) => Body::Reach(self.reach_below(i)),
            None => Body::Chamber(i + 1),
        }
    }

    fn reach_below(&self, i: usize) -> usize {
        self.flight.steps[..=i]
            .iter()
            .filter(|s| s.below.is_some())
            .count()
    }

    /// The content a body holds with its water at a level above the datum.
    pub fn volume(&self, body: Body, level: f64) -> f64 {
        match body {
            Body::Reach(r) => {
                let reach = self.flight.reaches()[r];
                let bed = reach.level - reach.pound.depth;
                reach.pound.volume_between(0.0, level - bed)
            }
            Body::Chamber(i) => {
                let c = &self.flight.steps[i].lock.chamber;
                let base = self.bases[i];
                let floor = base - c.depth;
                let low = c.length * c.width * (level.min(base) - floor).max(0.0);
                low + c.volume_between(0.0, level - base)
            }
        }
    }

    fn floor(&self, body: Body) -> f64 {
        match body {
            Body::Reach(r) => {
                let reach = self.flight.reaches()[r];
                reach.level - reach.pound.depth
            }
            Body::Chamber(i) => self.bases[i] - self.flight.steps[i].lock.chamber.depth,
        }
    }

    /// The content a body holds now.
    pub fn content(&self, body: Body) -> f64 {
        match body {
            Body::Reach(r) => self.reaches[r],
            Body::Chamber(i) => self.chambers[i],
        }
    }

    fn set(&mut self, body: Body, v: f64) {
        match body {
            Body::Reach(r) => self.reaches[r] = v,
            Body::Chamber(i) => self.chambers[i] = v,
        }
    }

    /// The level of a body's water above the datum.
    pub fn level(&self, body: Body) -> f64 {
        let target = self.content(body);
        let mut low = self.floor(body);
        let mut high = low + 1.0;
        while self.volume(body, high) < target {
            high += 2.0 * (high - low);
        }
        for _ in 0..100 {
            let mid = 0.5 * (low + high);
            if self.volume(body, mid) < target {
                low = mid;
            } else {
                high = mid;
            }
        }
        0.5 * (low + high)
    }

    /// The depth of water in a pound.
    pub fn depth(&self, reach: usize) -> f64 {
        self.level(Body::Reach(reach)) - self.floor(Body::Reach(reach))
    }

    /// Draws the paddles between two bodies until they are level, and returns the
    /// content that ran from the first to the second.
    pub fn equalise(&mut self, a: Body, b: Body) -> f64 {
        let total = self.content(a) + self.content(b);
        let mut low = self.floor(a).min(self.floor(b));
        let mut high = self.level(a).max(self.level(b));
        for _ in 0..100 {
            let mid = 0.5 * (low + high);
            if self.volume(a, mid) + self.volume(b, mid) < total {
                low = mid;
            } else {
                high = mid;
            }
        }
        let e = 0.5 * (low + high);
        let new_a = self.volume(a, e);
        let moved = self.content(a) - new_a;
        self.set(a, new_a);
        self.set(b, total - new_a);
        moved
    }

    /// Lets every pound over its weir spill into the pound below, top first, and returns
    /// what each spilt; the bottom pound keeps its surplus.
    pub fn spill(&mut self) -> Vec<f64> {
        let n = self.reaches.len();
        let mut spilt = vec![0.0; n];
        for (r, out) in spilt.iter_mut().enumerate().take(n - 1) {
            let reach = self.flight.reaches()[r];
            if let Some(w) = reach.pound.weir {
                let crest = self.floor(Body::Reach(r)) + w.crest;
                let keep = self.volume(Body::Reach(r), crest);
                let surplus = self.reaches[r] - keep;
                if surplus > 0.0 {
                    self.reaches[r] = keep;
                    self.reaches[r + 1] += surplus;
                    *out = surplus;
                }
            }
        }
        spilt
    }

    /// Works a boat through the whole flight one way.
    pub fn pass(&mut self, boat: &Boat, direction: Direction) -> Passage {
        let n = self.flight.steps.len();
        let reaches = self.reaches.len();
        let top_before = self.reaches[0];
        let bottom_before = self.reaches[reaches - 1];
        let mut lowest: Vec<f64> = (0..reaches).map(|r| self.depth(r)).collect();
        let mut turned = 0;
        let mut warnings = Vec::new();
        let order: Vec<usize> = match direction {
            Direction::Down => (0..n).collect(),
            Direction::Up => (0..n).rev().collect(),
        };
        for i in order {
            let (from, to) = match direction {
                Direction::Down => (self.above(i), self.below(i)),
                Direction::Up => (self.below(i), self.above(i)),
            };
            let lockful = self.flight.steps[i].lock.chamber.lockful();
            // set the chamber for her if it is not, then take her through
            if self.equalise(Body::Chamber(i), from).abs() > 0.01 * lockful {
                turned += 1;
            }
            self.equalise(Body::Chamber(i), to);
            for (r, low) in lowest.iter_mut().enumerate() {
                *low = low.min(self.depth(r));
            }
            for body in [from, to] {
                if let Body::Reach(r) = body {
                    let pound = &self.flight.reaches()[r].pound;
                    if self.depth(r) > pound.bank {
                        warnings.push(format!(
                            "{} rose over the bank at {}",
                            pound.name,
                            self.flight.steps[i].lock.name()
                        ));
                    }
                }
            }
        }
        let spilt = self.spill();
        for (r, low) in lowest.iter().enumerate() {
            if *low < boat.draught + KEEL_ROOM {
                warnings.push(format!(
                    "{} fell to {:.2} m, too shallow for {} drawing {:.2} m",
                    self.flight.reaches()[r].pound.name,
                    low,
                    boat.name,
                    boat.draught
                ));
            }
        }
        Passage {
            boat: boat.name.clone(),
            direction,
            from_top: top_before - self.reaches[0],
            to_bottom: self.reaches[reaches - 1] - bottom_before,
            turned,
            lowest,
            spilt,
            warnings,
        }
    }
}
