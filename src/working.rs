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
use crate::pound::Pound;
use crate::sidepond;

/// How near its level a chamber must be to count as set, m.
const SET: f64 = 0.005;

/// How far water may stand over a chamber's full level before it goes over the side, m.
pub const FREEBOARD: f64 = 0.15;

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
    /// the water each pound sent over its bywash
    pub spilt: Vec<f64>,
    /// pounds that fell under her keel or rose over the bank
    pub warnings: Vec<String>,
    /// lock by lock, in the order she worked them
    pub locks: Vec<LockMove>,
}

/// What one lock did as a boat went through it.
#[derive(Debug, Clone, PartialEq)]
pub struct LockMove {
    pub lock: String,
    pub turned: bool,
    /// content the body above gave, negative when it gained
    pub from_above: f64,
    /// content the body below gained
    pub to_below: f64,
}

/// The water in a flight.
#[derive(Debug, Clone, PartialEq)]
pub struct Works {
    pub flight: Flight,
    reaches: Vec<f64>,
    chambers: Vec<f64>,
    /// the lower water level of each chamber, above the datum
    bases: Vec<f64>,
    /// the level of each side pond of each lock, measured as its chamber is
    ponds: Vec<Vec<f64>>,
    /// the pounds, top first, and the height of each one's bed above the datum, kept to
    /// hand since every level is worked from them
    pounds: Vec<Pound>,
    beds: Vec<f64>,
    /// the pound below each lock, for those with one
    below_of: Vec<Option<usize>>,
    /// the flight's staircases, as runs of lock indexes
    stairs: Vec<Vec<usize>>,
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
        let pounds: Vec<Pound> = flight.reaches().iter().map(|r| r.pound.clone()).collect();
        let beds = flight
            .reaches()
            .iter()
            .map(|r| r.level - r.pound.depth)
            .collect();
        let mut next = 0;
        let below_of = flight
            .steps
            .iter()
            .map(|s| {
                s.below.as_ref().map(|_| {
                    next += 1;
                    next
                })
            })
            .collect();
        let mut w = Works {
            flight: flight.clone(),
            pounds,
            beds,
            below_of,
            stairs: flight.staircases(),
            reaches,
            chambers: vec![0.0; flight.steps.len()],
            bases,
            ponds: flight
                .locks()
                .map(|l| l.ponds.iter().map(|p| p.floor).collect())
                .collect(),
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
        self.below_of[i].expect("asked only of a lock with a pound below")
    }

    /// The content a body holds with its water at a level above the datum.
    pub fn volume(&self, body: Body, level: f64) -> f64 {
        match body {
            Body::Reach(r) => self.pounds[r].volume_between(0.0, level - self.beds[r]),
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
            Body::Reach(r) => self.beds[r],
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
    /// what each spilt; the bottom pound's surplus runs away down the canal below.
    pub fn spill(&mut self) -> Vec<f64> {
        let n = self.reaches.len();
        let mut spilt = vec![0.0; n];
        for (r, out) in spilt.iter_mut().enumerate() {
            if let Some(w) = self.pounds[r].weir {
                let crest = self.floor(Body::Reach(r)) + w.crest;
                let keep = self.volume(Body::Reach(r), crest);
                let surplus = self.reaches[r] - keep;
                if surplus > 0.0 {
                    self.reaches[r] = keep;
                    if r + 1 < n {
                        self.reaches[r + 1] += surplus;
                    }
                    *out = surplus;
                }
            }
        }
        spilt
    }

    /// Works a boat through the whole flight one way.
    pub fn pass(&mut self, boat: &Boat, direction: Direction) -> Passage {
        self.pass_with(boat, direction, true)
    }

    /// The full level of a chamber above the datum.
    pub fn top(&self, i: usize) -> f64 {
        self.bases[i] + self.flight.steps[i].lock.chamber.rise
    }

    fn is_full(&self, i: usize) -> bool {
        self.level(Body::Chamber(i)) > self.top(i) - SET
    }

    fn is_empty(&self, i: usize) -> bool {
        self.level(Body::Chamber(i)) < self.bases[i] + SET
    }

    /// Levels two chambers of a staircase, and says so if the water rose over the side
    /// of the lower one.
    fn level_pair(&mut self, upper: usize, warnings: &mut Vec<String>) {
        self.equalise(Body::Chamber(upper), Body::Chamber(upper + 1));
        let over = self.level(Body::Chamber(upper + 1)) - self.top(upper + 1);
        if over > FREEBOARD {
            warnings.push(format!(
                "water went {:.2} m over the side of {}",
                over,
                self.flight.steps[upper + 1].lock.name()
            ));
        }
    }

    /// Sets a staircase for a boat as the rules ask: going down, every chamber below the
    /// top one empty; going up, the bottom one empty and every other full. Water is only
    /// ever let from a chamber into an empty one, so nothing goes over the side.
    pub fn set_staircase(&mut self, group: &[usize], direction: Direction) {
        let k = group.len();
        let (first, last) = (group[0], group[k - 1]);
        let empty_from = |w: &mut Works, from: usize| {
            for _ in 0..k * k {
                let mut moved = false;
                for &j in group.iter().rev().filter(|&&j| j >= from) {
                    if !w.is_empty(j) {
                        let below = w.below(j);
                        w.equalise(Body::Chamber(j), below);
                        moved = true;
                    }
                }
                if !moved {
                    break;
                }
            }
        };
        match direction {
            Direction::Down => {
                if group[1..].iter().any(|&j| !self.is_empty(j)) {
                    empty_from(self, group[1]);
                }
            }
            Direction::Up => {
                let set = group[..k - 1].iter().all(|&j| self.is_full(j)) && self.is_empty(last);
                if set {
                    return;
                }
                empty_from(self, first);
                // bring a lockful down to the lowest chamber still wanting one, and so on up
                for t in (first..last).rev() {
                    let above = self.above(first);
                    self.equalise(Body::Chamber(first), above);
                    for j in first..t {
                        self.equalise(Body::Chamber(j), Body::Chamber(j + 1));
                    }
                }
            }
        }
    }

    /// The bodies a boat going one way through a chamber comes from and goes to.
    pub fn sides(&self, i: usize, direction: Direction) -> (Body, Body) {
        match direction {
            Direction::Down => (self.above(i), self.below(i)),
            Direction::Up => (self.below(i), self.above(i)),
        }
    }

    /// Whether a chamber stands against a boat going one way: nearer the level she does
    /// not want than the one she does, full going down and empty going up. A pound a few
    /// centimetres up or down does not make a chamber against her; it only levels off as
    /// she goes in.
    pub fn against(&self, i: usize, direction: Direction) -> bool {
        let z = self.level(Body::Chamber(i));
        let (want, other) = match direction {
            Direction::Down => (self.top(i), self.bases[i]),
            Direction::Up => (self.bases[i], self.top(i)),
        };
        (z - want).abs() > (z - other).abs()
    }

    /// The depth of every pound, top first.
    pub fn depths(&self) -> Vec<f64> {
        (0..self.reaches.len()).map(|r| self.depth(r)).collect()
    }

    /// Takes a boat through one chamber: sets its staircase first when she is entering
    /// one and `careful`, turns the chamber if it is against her, and levels it with the
    /// side she is going to. Returns whether it had to be turned.
    pub fn work(
        &mut self,
        i: usize,
        direction: Direction,
        careful: bool,
        warnings: &mut Vec<String>,
    ) -> bool {
        let (from, to) = self.sides(i, direction);
        let entering = self
            .stairs
            .iter()
            .find(|g| match direction {
                Direction::Down => g[0] == i,
                Direction::Up => g[g.len() - 1] == i,
            })
            .cloned();
        if let (Some(group), true) = (entering, careful) {
            self.set_staircase(&group, direction);
        }
        let turned = self.against(i, direction);
        for (k, body) in [from, to].into_iter().enumerate() {
            match body {
                Body::Chamber(j) => self.level_pair(i.min(j), warnings),
                Body::Reach(_) => {
                    // the ponds take part in a real filling or emptying, not in the
                    // last few centimetres of levelling with the side she comes from
                    if careful && (k == 1 || turned) {
                        let emptying = self.level(Body::Chamber(i)) > self.level(body);
                        self.use_ponds(i, emptying);
                    }
                    self.equalise(Body::Chamber(i), body);
                }
            }
        }
        for body in [from, to] {
            if let Body::Reach(r) = body {
                let pound = &self.pounds[r];
                if self.depth(r) > pound.bank {
                    warnings.push(format!(
                        "{} rose over the bank at {}",
                        pound.name,
                        self.flight.steps[i].lock.name()
                    ));
                }
            }
        }
        turned
    }

    /// Lets the gates leak for `seconds`: each lock, or the bottom lock of each
    /// staircase, passes its gauged leak from the pound above to the pound below,
    /// carried to the head between them. Returns the water that went by each lock.
    pub fn leak(&mut self, seconds: f64) -> Vec<f64> {
        let mut out = vec![0.0; self.flight.steps.len()];
        if seconds <= 0.0 {
            return out;
        }
        let mut r = 0;
        for (i, step) in self.flight.steps.iter().enumerate() {
            if step.below.is_none() {
                continue;
            }
            let head = self.level(Body::Reach(r)) - self.level(Body::Reach(r + 1));
            let v = (step.lock.leak.at(head.max(0.0)) * seconds).min(self.reaches[r]);
            self.reaches[r] -= v;
            self.reaches[r + 1] += v;
            out[i] = v;
            r += 1;
        }
        out
    }

    /// Pumps `flow` from the bottom pound back to the top for `seconds`, no more than
    /// the bottom pound holds above its bed, and returns the water lifted.
    pub fn pump(&mut self, flow: f64, seconds: f64) -> f64 {
        let last = self.reaches.len() - 1;
        let v = (flow.max(0.0) * seconds.max(0.0)).min(self.reaches[last]);
        self.reaches[last] -= v;
        self.reaches[0] += v;
        v
    }

    /// The levels of a lock's side ponds, measured as its chamber is.
    pub fn pond_levels(&self, i: usize) -> &[f64] {
        &self.ponds[i]
    }

    /// Lets a chamber into its side ponds in turn before it is emptied, the top pond
    /// first, or out of them before it is filled, the lowest first.
    fn use_ponds(&mut self, i: usize, emptying: bool) {
        let ponds = self.flight.steps[i].lock.ponds.clone();
        if ponds.is_empty() {
            return;
        }
        let chamber = self.flight.steps[i].lock.chamber.clone();
        let base = self.bases[i];
        let order: Vec<usize> = if emptying {
            (0..ponds.len()).collect()
        } else {
            (0..ponds.len()).rev().collect()
        };
        for k in order {
            let z = self.level(Body::Chamber(i)) - base;
            let (nz, ny) = sidepond::meet(&chamber, z, &ponds[k], self.ponds[i][k]);
            self.ponds[i][k] = ny;
            self.chambers[i] = self.volume(Body::Chamber(i), base + nz);
        }
    }

    /// Runs water down from the top to every pound fallen more than `margin` below its
    /// top water level, as a keeper does by drawing the paddles of the locks above it
    /// together. The pounds it passes through on the way keep their level, so the water
    /// is taken from the top pound and given straight to the one that is short. Returns
    /// the water run down.
    pub fn make_up(&mut self, margin: f64) -> f64 {
        let mut total = 0.0;
        for r in 1..self.reaches.len() {
            let pound = &self.pounds[r];
            if self.depth(r) < pound.depth - margin {
                let full = pound.volume_between(0.0, pound.depth);
                let need = full - self.reaches[r];
                self.reaches[0] -= need;
                self.reaches[r] = full;
                total += need;
            }
        }
        total
    }

    /// Works a boat through the whole flight one way, setting each staircase first as
    /// its rules ask when `careful`, or taking each as she finds it when not.
    pub fn pass_with(&mut self, boat: &Boat, direction: Direction, careful: bool) -> Passage {
        let n = self.flight.steps.len();
        let reaches = self.reaches.len();
        let top_before = self.reaches[0];
        let bottom_before = self.reaches[reaches - 1];
        let mut lowest = self.depths();
        let mut spilt = vec![0.0; reaches];
        let mut turned = 0;
        let mut warnings = Vec::new();
        let order: Vec<usize> = match direction {
            Direction::Down => (0..n).collect(),
            Direction::Up => (0..n).rev().collect(),
        };
        let mut locks = Vec::new();
        for i in order {
            let (up, down) = (self.above(i), self.below(i));
            let (a0, b0) = (self.content(up), self.content(down));
            let t = self.work(i, direction, careful, &mut warnings);
            turned += usize::from(t);
            locks.push(LockMove {
                lock: self.flight.steps[i].lock.name().to_string(),
                turned: t,
                from_above: a0 - self.content(up),
                to_below: self.content(down) - b0,
            });
            for (low, now) in lowest.iter_mut().zip(self.depths()) {
                *low = low.min(now);
            }
            // the bywashes carry off any surplus while she goes on to the next lock
            for (s, now) in spilt.iter_mut().zip(self.spill()) {
                *s += now;
            }
        }
        for (r, low) in lowest.iter().enumerate() {
            if *low < boat.draught + KEEL_ROOM {
                warnings.push(format!(
                    "{} fell to {:.2} m, too shallow for {} drawing {:.2} m",
                    self.pounds[r].name, low, boat.name, boat.draught
                ));
            }
        }
        Passage {
            boat: boat.name.clone(),
            direction,
            from_top: top_before - self.reaches[0],
            to_bottom: self.reaches[reaches - 1] - bottom_before + spilt[reaches - 1],
            turned,
            lowest,
            spilt,
            warnings,
            locks,
        }
    }
}
