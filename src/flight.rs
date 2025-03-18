//! A flight of locks: the pound at the top, then each lock in turn with the pound below
//! it, down to the canal at the bottom.
//!
//! Locks with no pound between them make a staircase, where the top gates of one chamber
//! are the bottom gates of the next. The rises of the chambers between two pounds must add
//! up to the difference in their levels.

use crate::chamber::Chamber;
use crate::error::{Error, Result};
use crate::filling::Paddle;
use crate::losses::Leak;
use crate::pound::Pound;
use crate::sidepond::Pond;

/// How far the rises may stray from the levels before a flight is refused, m.
pub const LEVEL_SLACK: f64 = 0.05;

/// A pound and the height of its top water level above the flight's datum.
#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    pub pound: Pound,
    pub level: f64,
}

/// A lock in a flight.
#[derive(Debug, Clone, PartialEq)]
pub struct Lock {
    pub chamber: Chamber,
    /// what the bottom gates let by
    pub leak: Leak,
    pub ponds: Vec<Pond>,
    /// the paddles at the top gates, that fill the chamber
    pub top_paddles: Vec<Paddle>,
    /// the paddles at the bottom gates, that empty it
    pub bottom_paddles: Vec<Paddle>,
}

impl Lock {
    /// A lock with a pair of ground paddles at each end, sized as most are to fill the
    /// chamber in some five minutes: together a three hundredth of its area.
    pub fn new(chamber: Chamber) -> Lock {
        let each = chamber.length * chamber.width / 600.0;
        let pair = |end: &str| {
            ["left", "right"]
                .map(|side| Paddle::ground(&format!("{end} {side}"), each, 0.65, 20.0))
                .to_vec()
        };
        Lock {
            chamber,
            leak: Leak {
                flow: 0.0,
                head: 1.0,
            },
            ponds: Vec::new(),
            top_paddles: pair("top"),
            bottom_paddles: pair("bottom"),
        }
    }

    pub fn name(&self) -> &str {
        &self.chamber.name
    }
}

/// A lock and what lies below it: a pound, or nothing when the next chamber follows
/// straight on in a staircase.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub lock: Lock,
    pub below: Option<Reach>,
}

/// A flight of locks.
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    pub name: String,
    pub top: Reach,
    pub steps: Vec<Step>,
}

impl Flight {
    /// Ok when the flight can be worked, or the first reason it cannot.
    pub fn check(&self) -> Result<()> {
        let fail = |m: String| Err(Error::Flight(format!("{}: {m}", self.name)));
        if self.steps.is_empty() {
            return fail("there are no locks".into());
        }
        if self.steps.last().is_some_and(|s| s.below.is_none()) {
            return fail("the bottom lock has no pound below it".into());
        }
        self.top.pound.check()?;
        let mut above = self.top.level;
        let mut rises = 0.0;
        let mut group = Vec::new();
        for step in &self.steps {
            step.lock.chamber.check()?;
            rises += step.lock.chamber.rise;
            group.push(step.lock.name());
            if let Some(reach) = &step.below {
                reach.pound.check()?;
                let fall = above - reach.level;
                if (fall - rises).abs() > LEVEL_SLACK {
                    return fail(format!(
                        "{} rise {:.2} m between pounds {:.2} m apart",
                        group.join(", "),
                        rises,
                        fall
                    ));
                }
                above = reach.level;
                rises = 0.0;
                group.clear();
            }
        }
        Ok(())
    }

    /// The locks, top first.
    pub fn locks(&self) -> impl Iterator<Item = &Lock> {
        self.steps.iter().map(|s| &s.lock)
    }

    /// The pounds, top first, with the reach at the bottom last.
    pub fn reaches(&self) -> Vec<&Reach> {
        std::iter::once(&self.top)
            .chain(self.steps.iter().filter_map(|s| s.below.as_ref()))
            .collect()
    }

    /// The fall from the top pound to the bottom.
    pub fn fall(&self) -> f64 {
        self.locks().map(|l| l.chamber.rise).sum()
    }

    /// The water in all the chambers' lockfuls together.
    pub fn lockfuls(&self) -> f64 {
        self.locks().map(|l| l.chamber.lockful()).sum()
    }

    /// The largest lockful in the flight; a boat going all the way through sets the
    /// summit's water by it.
    pub fn largest_lockful(&self) -> f64 {
        self.locks()
            .map(|l| l.chamber.lockful())
            .fold(0.0, f64::max)
    }

    /// The staircases in the flight, as runs of lock indexes with no pound between.
    pub fn staircases(&self) -> Vec<Vec<usize>> {
        let mut out = Vec::new();
        let mut run = Vec::new();
        for (i, step) in self.steps.iter().enumerate() {
            run.push(i);
            if step.below.is_some() {
                if run.len() > 1 {
                    out.push(std::mem::take(&mut run));
                }
                run.clear();
            }
        }
        out
    }

    /// How far each lock lies along the flight from the top lock, m: the pounds between
    /// and the chambers themselves.
    pub fn chainage(&self) -> Vec<f64> {
        let mut out = Vec::with_capacity(self.steps.len());
        let mut at = 0.0;
        for step in &self.steps {
            out.push(at);
            at += step.lock.chamber.length;
            if let Some(reach) = &step.below {
                at += reach.pound.length;
            }
        }
        out
    }
}
