//! Boats sharing a chamber.
//!
//! A broad chamber takes two narrowboats side by side, a long one two short boats end to
//! end, and a big one a mixture. Boats lie along the chamber in lanes; each lane is as
//! wide as its widest boat and holds boats end to end, and the lanes together must fit
//! the width with room between. Every boat that shares saves a lockful.

use crate::boat::{Boat, BEAM_ROOM, LENGTH_ROOM};
use crate::chamber::Chamber;

/// How boats lie in a chamber: lanes of boat indexes, and those that would not go in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Packing {
    pub lanes: Vec<Vec<usize>>,
    pub left: Vec<usize>,
}

impl Packing {
    /// The boats that went in, lane by lane.
    pub fn placed(&self) -> Vec<usize> {
        self.lanes.iter().flatten().copied().collect()
    }
}

struct Lane {
    width: f64,
    used: f64,
    boats: Vec<usize>,
}

/// Packs as many of the boats as will go, the widest and longest placed first. Going
/// down the cill is kept clear.
pub fn pack(chamber: &Chamber, boats: &[Boat], down: bool) -> Packing {
    let room = if down {
        chamber.usable_length()
    } else {
        chamber.length
    };
    let mut order: Vec<usize> = (0..boats.len()).collect();
    order.sort_by(|&a, &b| {
        let (x, y) = (&boats[a], &boats[b]);
        y.beam
            .total_cmp(&x.beam)
            .then(y.length.total_cmp(&x.length))
            .then(a.cmp(&b))
    });
    let mut lanes: Vec<Lane> = Vec::new();
    let mut left = Vec::new();
    for i in order {
        let b = &boats[i];
        let need = b.length + LENGTH_ROOM;
        if let Some(lane) = lanes
            .iter_mut()
            .find(|l| b.beam <= l.width && l.used + need <= room)
        {
            lane.used += need;
            lane.boats.push(i);
            continue;
        }
        let width: f64 = lanes.iter().map(|l| l.width).sum::<f64>() + b.beam;
        let gaps = (lanes.len() + 2) as f64 * BEAM_ROOM;
        if need <= room && width + gaps <= chamber.width {
            lanes.push(Lane {
                width: b.beam,
                used: need,
                boats: vec![i],
            });
        } else {
            left.push(i);
        }
    }
    left.sort_unstable();
    Packing {
        lanes: lanes.into_iter().map(|l| l.boats).collect(),
        left,
    }
}

/// The boats to take in together from a queue: the first always, if she fits at all,
/// then any of the next `look` that will share with those already chosen, in turn.
pub fn from_queue(chamber: &Chamber, queue: &[Boat], down: bool, look: usize) -> Vec<usize> {
    let mut chosen: Vec<usize> = Vec::new();
    for i in 0..queue.len().min(look + 1) {
        let mut trial: Vec<Boat> = chosen.iter().map(|&j| queue[j].clone()).collect();
        trial.push(queue[i].clone());
        if pack(chamber, &trial, down).left.is_empty() {
            chosen.push(i);
        } else if i == 0 {
            return Vec::new();
        }
    }
    chosen
}

/// The lockfuls saved by boats sharing: one for every boat beyond the first in each
/// chamberful.
pub fn saved(chamberfuls: &[usize]) -> usize {
    chamberfuls.iter().map(|&n| n.saturating_sub(1)).sum()
}
