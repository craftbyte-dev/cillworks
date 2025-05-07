//! Culverts: the passages a ground paddle lets water through, and what they cost it.
//!
//! Water entering a culvert, rubbing along it, turning its bends, squeezing past the
//! paddle and bursting out into the chamber each loses some of its head, as a share of
//! the velocity head in the culvert. Their sum K sets what the culvert passes: the flow is
//! the culvert's area times `sqrt(2 g H / K)`, so its coefficient is `1 / sqrt(K)`.

use crate::error::{Error, Result};

/// The loss where water enters a culvert with a square edge.
pub const SQUARE_ENTRY: f64 = 0.5;
/// The loss at a rounded, bellmouthed entry.
pub const ROUNDED_ENTRY: f64 = 0.1;
/// The loss of a right angled bend in a square culvert.
pub const BEND: f64 = 0.4;
/// The loss where the culvert bursts out into the chamber: all its velocity head.
pub const EXIT: f64 = 1.0;
/// How far a jet under a sluice gate narrows.
pub const CONTRACTION: f64 = 0.62;

/// A culvert.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Culvert {
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub entry: f64,
    pub bends: usize,
    /// Darcy friction factor; brickwork is about 0.03
    pub friction: f64,
}

/// What each part of a culvert costs, as shares of the velocity head.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Losses {
    pub entry: f64,
    pub friction: f64,
    pub bends: f64,
    pub paddle: f64,
    pub exit: f64,
}

impl Losses {
    pub fn total(&self) -> f64 {
        self.entry + self.friction + self.bends + self.paddle + self.exit
    }
}

/// The loss past a sluice paddle drawn to a share of its opening: the jet under it narrows
/// and spreads again, `(1 / (c e) - 1)^2`.
pub fn paddle_loss(open: f64) -> f64 {
    let e = open.clamp(1e-3, 1.0);
    (1.0 / (CONTRACTION * e) - 1.0).powi(2)
}

impl Culvert {
    /// A brick culvert with a square entry.
    pub fn new(length: f64, width: f64, height: f64, bends: usize) -> Culvert {
        Culvert {
            length,
            width,
            height,
            entry: SQUARE_ENTRY,
            bends,
            friction: 0.03,
        }
    }

    pub fn check(&self) -> Result<()> {
        let ok = |v: f64| v.is_finite() && v > 0.0;
        if ok(self.length)
            && ok(self.width)
            && ok(self.height)
            && self.entry >= 0.0
            && self.friction >= 0.0
        {
            Ok(())
        } else {
            Err(Error::Filling(
                "a culvert needs a length, a width and a height".into(),
            ))
        }
    }

    pub fn area(&self) -> f64 {
        self.width * self.height
    }

    /// The hydraulic diameter: four times the area over the wetted perimeter.
    pub fn diameter(&self) -> f64 {
        4.0 * self.area() / (2.0 * (self.width + self.height))
    }

    /// The losses with the paddle drawn fully.
    pub fn losses(&self) -> Losses {
        Losses {
            entry: self.entry,
            friction: self.friction * self.length / self.diameter(),
            bends: BEND * self.bends as f64,
            paddle: paddle_loss(1.0),
            exit: EXIT,
        }
    }

    /// The discharge coefficient of the whole culvert on its own area.
    pub fn coefficient(&self) -> f64 {
        1.0 / self.losses().total().sqrt()
    }
}
