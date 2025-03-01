//! The water on a lock's gates, and what it takes to open them.
//!
//! A pair of mitre gates meets at an angle pointing upstream, so the water presses the
//! leaves together and each is held in compression between the mitre and its quoin. A
//! leaf at angle t to the line straight across the lock, carrying a water load P, is
//! pressed against its fellow by P / (2 sin t), which puts P / (2 tan t) along the leaf.
//! The shallower the mitre, the harder the gates press: the usual rise of one in three
//! puts about one and a half times the water load on the mitre.
//!
//! The same water is why a gate will not open until the levels have made: a few
//! centimetres of difference press on the whole wetted face, and the balance beam is
//! too short to beat it.

use crate::error::{Error, Result};
use crate::units::{GRAVITY, WATER};

/// The angle of the common mitre, which rises one in three, in degrees.
pub fn one_in_three() -> f64 {
    (1.0_f64 / 3.0).atan().to_degrees()
}

/// The net water load on a leaf `width` wide with water `high` deep on one side and
/// `low` deep on the other, N, and the height of its line of action above the cill.
pub fn thrust(width: f64, high: f64, low: f64) -> (f64, f64) {
    let (h, l) = (high.max(0.0), low.max(0.0));
    let k = 0.5 * WATER * GRAVITY * width;
    let force = k * (h * h - l * l);
    if force.abs() < f64::EPSILON {
        return (0.0, 0.0);
    }
    // each triangle of pressure acts a third of the way up its depth
    let moment = k * (h * h * h / 3.0 - l * l * l / 3.0);
    (force, moment / force)
}

/// What a pair of mitre gates carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mitre {
    /// the length of each leaf from quoin to mitre
    pub leaf: f64,
    /// the net water load on each leaf
    pub load: f64,
    /// how hard the leaves press on each other at the mitre
    pub mitre: f64,
    /// the compression along each leaf
    pub compression: f64,
    /// how hard each leaf presses into its quoin
    pub quoin: f64,
}

/// The loads on a pair of mitre gates closing a chamber `width` wide, with each leaf at
/// `angle` degrees to the line straight across.
pub fn mitre(width: f64, angle: f64, high: f64, low: f64) -> Result<Mitre> {
    if !(width.is_finite() && width > 0.0) {
        return Err(Error::Gates("the chamber must have a width".into()));
    }
    if !(angle > 1.0 && angle < 45.0) {
        return Err(Error::Gates(format!(
            "a mitre of {angle} degrees will not hold; gates are set between 1 and 45"
        )));
    }
    if !(high.is_finite() && low.is_finite() && high >= low && low >= 0.0) {
        return Err(Error::Gates(
            "the water must be deeper on the side the gates point into".into(),
        ));
    }
    let t = angle.to_radians();
    let leaf = width / 2.0 / t.cos();
    let (load, _) = thrust(leaf, high, low);
    let mitre = load / (2.0 * t.sin());
    let compression = mitre * t.cos();
    let quoin = (compression.powi(2) + (load / 2.0).powi(2)).sqrt();
    Ok(Mitre {
        leaf,
        load,
        mitre,
        compression,
        quoin,
    })
}

/// The push on the end of a balance beam `beam` long needed to swing a leaf `width` wide
/// against a difference in level of `difference`, with the lower water `depth` deep over
/// the cill, N. The water's load acts at the middle of the leaf.
pub fn push(width: f64, depth: f64, difference: f64, beam: f64) -> f64 {
    let (load, _) = thrust(width, depth + difference, depth);
    load * width / 2.0 / beam
}

/// The difference in level at which a push of `force` N on the beam will start a leaf,
/// m: what a boater waits for before leaning on the beam.
pub fn openable(width: f64, depth: f64, beam: f64, force: f64) -> f64 {
    // the load grows as d dh + dh^2 / 2, so solve the quadratic for dh
    let need = force * beam * 2.0 / width / (WATER * GRAVITY * width);
    -depth + (depth * depth + 2.0 * need).sqrt()
}
