//! The water a canal loses without a boat moving: past the gates, into the ground and
//! into the air.
//!
//! Old gates leak at the mitre and along the cill, and the leak grows with the head as
//! any orifice does, so a gauged leak at one head can be carried to another. Seepage
//! goes out through the wetted bed and banks at a rate set by the lining: a sound puddled
//! clay loses a few millimetres a day, a leaky length many times that. Evaporation comes
//! off the surface.

use crate::pound::Pound;
use crate::units::GRAVITY;

/// A leak past a pair of gates, gauged as a flow at a head.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leak {
    pub flow: f64,
    pub head: f64,
}

impl Leak {
    /// The leak at another head: it goes as the square root.
    pub fn at(&self, head: f64) -> f64 {
        if self.head <= 0.0 || head <= 0.0 {
            return 0.0;
        }
        self.flow * (head / self.head).sqrt()
    }
}

/// The flow through a gap of `area` m2 under `head`, with a discharge coefficient.
pub fn gap(area: f64, head: f64, cd: f64) -> f64 {
    cd * area.max(0.0) * (2.0 * GRAVITY * head.max(0.0)).sqrt()
}

/// Seepage linings and their loss, metres of water a day over the wetted perimeter.
pub const LININGS: [(&str, f64); 5] = [
    ("concrete", 0.001),
    ("puddled clay", 0.005),
    ("clay loam", 0.02),
    ("sandy loam", 0.08),
    ("gravel", 0.3),
];

/// The loss of a lining by name.
pub fn lining(name: &str) -> Option<f64> {
    let n = name.trim().to_lowercase();
    LININGS.iter().find(|(k, _)| *k == n).map(|&(_, v)| v)
}

/// The wetted perimeter of a pound at a depth: the bed and both banks under the water.
pub fn wetted(pound: &Pound, depth: f64) -> f64 {
    let d = depth.max(0.0);
    pound.bed + 2.0 * d * (1.0 + pound.batter * pound.batter).sqrt()
}

/// Seepage from a pound at a depth, m3/s, for a lining losing `rate` metres a day.
pub fn seepage(pound: &Pound, depth: f64, rate: f64) -> f64 {
    wetted(pound, depth) * pound.length * rate / 86_400.0
}

/// Evaporation from a pound's surface at a depth, m3/s, for `mm` a day off open water.
pub fn evaporation(pound: &Pound, depth: f64, mm: f64) -> f64 {
    pound.surface(depth) * mm / 1000.0 / 86_400.0
}

/// What a pound loses, each way, m3/s.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Losses {
    /// past the gates of the lock below
    pub leakage: f64,
    pub seepage: f64,
    pub evaporation: f64,
}

impl Losses {
    pub fn total(&self) -> f64 {
        self.leakage + self.seepage + self.evaporation
    }

    /// The losses in megalitres a day, the figure a canal's water records are kept in.
    pub fn megalitres_a_day(&self) -> f64 {
        self.total() * 86.4
    }
}

/// Everything a pound at a depth loses, with the lock below it leaking `leak` at a head
/// of `head`.
pub fn of_pound(pound: &Pound, depth: f64, leak: Leak, head: f64, rate: f64, mm: f64) -> Losses {
    Losses {
        leakage: leak.at(head),
        seepage: seepage(pound, depth, rate),
        evaporation: evaporation(pound, depth, mm),
    }
}

/// How far a pound falls over `hours` with no feed coming in and losses as given at its
/// starting depth, worked ten minutes at a time so the leak eases as the head falls.
pub fn overnight(
    pound: &Pound,
    depth: f64,
    leak: Leak,
    head: f64,
    rate: f64,
    mm: f64,
    hours: f64,
) -> f64 {
    let mut d = depth;
    let mut h = head;
    let steps = (hours * 6.0).ceil().max(1.0) as usize;
    let dt = hours * 3600.0 / steps as f64;
    for _ in 0..steps {
        let out = of_pound(pound, d, leak, h, rate, mm).total() * dt;
        let next = pound.depth_after(d, -out);
        h -= d - next;
        d = next;
    }
    depth - d
}
