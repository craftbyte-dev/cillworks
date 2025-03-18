//! How long a lock takes to work.
//!
//! A passage is a round of small jobs: open the gates, bring the boat in, shut them,
//! draw the paddles and wait for the levels, open the far gates, take her out and shut
//! them behind her. A lock found against her adds the round of turning it first. The
//! filling and emptying come from the paddles; the rest from how long people and boats
//! take, which is worth watching at a real flight and setting here.

use crate::error::Result;
use crate::filling;
use crate::flight::Lock;
use crate::passage::Direction;

/// How long the jobs at a lock take, s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Times {
    /// to swing one pair of gates open or shut
    pub gates: f64,
    /// to bring a boat in and make her fast
    pub enter: f64,
    /// to take her out clear of the gates
    pub leave: f64,
    /// to walk from one end of the chamber to the other
    pub walk: f64,
    /// how near the levels must come before the gates will open, m
    pub within: f64,
}

impl Default for Times {
    fn default() -> Times {
        Times {
            gates: 40.0,
            enter: 90.0,
            leave: 60.0,
            walk: 20.0,
            within: 0.03,
        }
    }
}

/// One job and how long it took.
#[derive(Debug, Clone, PartialEq)]
pub struct Stage {
    pub job: String,
    pub seconds: f64,
}

/// The time to fill and to empty a lock's chamber through its paddles.
pub fn levelling(lock: &Lock, times: &Times) -> Result<(f64, f64)> {
    let step = 0.5;
    let fill = filling::fill(&lock.chamber, &lock.top_paddles, times.within, step)?;
    let empty = filling::empty(&lock.chamber, &lock.bottom_paddles, times.within, step)?;
    Ok((fill.time, empty.time))
}

/// The jobs of one passage through a lock whose fill and empty times are known.
pub fn stages(
    direction: Direction,
    turned: bool,
    fill: f64,
    empty: f64,
    times: &Times,
) -> Vec<Stage> {
    let job = |job: &str, seconds: f64| Stage {
        job: job.to_string(),
        seconds,
    };
    let (ready, through) = match direction {
        Direction::Up => (empty, fill),
        Direction::Down => (fill, empty),
    };
    let mut out = Vec::new();
    if turned {
        out.push(job("shut the far gates", times.gates));
        out.push(job("walk to the paddles", times.walk));
        out.push(job("turn the lock round", ready));
        out.push(job("walk back", times.walk));
    }
    out.push(job("open the gates", times.gates));
    out.push(job("bring her in", times.enter));
    out.push(job("shut the gates", times.gates));
    out.push(job("walk to the far paddles", times.walk));
    out.push(job("level the chamber", through));
    out.push(job("open the far gates", times.gates));
    out.push(job("take her out", times.leave));
    out.push(job("shut the gates behind her", times.gates));
    out
}

/// The time of a passage, s.
pub fn total(stages: &[Stage]) -> f64 {
    stages.iter().map(|s| s.seconds).sum()
}

/// The time a lock is held by a passage, which is all of it but shutting the gates
/// behind her: the next boat can be coming in while they swing.
pub fn occupied(stages: &[Stage]) -> f64 {
    total(stages) - stages.last().map_or(0.0, |s| s.seconds)
}
