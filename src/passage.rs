//! The water a boat moves between two pounds as she works through a lock.
//!
//! A boat finds the chamber full or empty. Going up she wants it empty: if it is full she
//! must first let a lockful down to waste before she can go in. Either way the chamber is
//! then filled from above, and as she floats out the upper pound runs in behind her to
//! take her place. Going down the account runs the other way. So a lock worked by boats
//! taking turns up and down, each finding it ready, passes one lockful for every two
//! boats, and one worked by boats all going the same way passes a lockful for each.
//!
//! Volumes are signed as the pounds see them: positive when a pound gains water.

use crate::chamber::Chamber;

/// Which way a boat is going through the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

/// How the water stands in the chamber.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// at the upper pound's level
    Full,
    /// at the lower pound's level
    Empty,
}

/// How a canal asks for its locks to be left after a boat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    /// as the boat left it
    AsFound,
    /// emptied, which some canals ask to keep the gates from leaking
    Empty,
    /// full
    Full,
}

/// What one passage did to the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exchange {
    /// water the upper pound gained; negative when it gave water
    pub upper: f64,
    /// water the lower pound gained
    pub lower: f64,
    /// whether the chamber had to be turned round for the boat first
    pub turned: bool,
    /// how the chamber was left
    pub after: Level,
}

impl Direction {
    /// How a boat going this way wants to find the chamber.
    pub fn wants(self) -> Level {
        match self {
            Direction::Up => Level::Empty,
            Direction::Down => Level::Full,
        }
    }
}

/// The water moved by a boat displacing `displacement` m3 through a chamber found at
/// `found`, and the chamber left as `leave` asks.
pub fn pass(
    chamber: &Chamber,
    direction: Direction,
    found: Level,
    displacement: f64,
    leave: Leave,
) -> Exchange {
    let l = chamber.lockful();
    let d = displacement;
    let turned = found != direction.wants();
    let (mut upper, mut lower) = (0.0, 0.0);
    if turned {
        match found {
            // a lockful to waste below before she can go in
            Level::Full => lower += l,
            // a lockful from above before she can go in
            Level::Empty => upper -= l,
        }
    }
    let after = match direction {
        Direction::Up => {
            // in from below, pushing her own volume back out; up on a lockful from above;
            // out into the upper pound, which runs in behind her
            lower += d;
            upper -= l;
            upper -= d;
            Level::Full
        }
        Direction::Down => {
            upper += d;
            lower += l;
            lower -= d;
            Level::Empty
        }
    };
    let after = match (leave, after) {
        (Leave::Empty, Level::Full) => {
            lower += l;
            Level::Empty
        }
        (Leave::Full, Level::Empty) => {
            upper -= l;
            Level::Full
        }
        _ => after,
    };
    Exchange {
        upper,
        lower,
        turned,
        after,
    }
}

/// The account of a lock over a run of boats.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tally {
    pub boats: usize,
    /// passages that found the chamber against them
    pub turned: usize,
    /// water the upper pound gave, net
    pub from_upper: f64,
    /// water the lower pound took, net
    pub to_lower: f64,
}

impl Tally {
    /// The water taken from above in lockfuls of the chamber.
    pub fn lockfuls(&self, chamber: &Chamber) -> f64 {
        self.from_upper / chamber.lockful()
    }

    /// Lockfuls taken from above for each boat through.
    pub fn per_boat(&self, chamber: &Chamber) -> f64 {
        if self.boats == 0 {
            0.0
        } else {
            self.lockfuls(chamber) / self.boats as f64
        }
    }
}

/// Works a run of boats through a chamber found at `start`, each given by her direction
/// and displacement, and returns the account and how the chamber was left.
pub fn run(
    chamber: &Chamber,
    start: Level,
    boats: &[(Direction, f64)],
    leave: Leave,
) -> (Tally, Level) {
    let mut tally = Tally::default();
    let mut level = start;
    for &(direction, displacement) in boats {
        let x = pass(chamber, direction, level, displacement, leave);
        tally.boats += 1;
        tally.turned += usize::from(x.turned);
        tally.from_upper -= x.upper;
        tally.to_lower += x.lower;
        level = x.after;
    }
    (tally, level)
}
