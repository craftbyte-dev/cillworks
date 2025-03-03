//! Paddle gear: what it takes to wind a paddle up with a windlass.
//!
//! A paddle board slides up its frame across the culvert mouth. The water above presses
//! it against its seat, so lifting it means beating the friction of that pressure as
//! well as its weight, and the pressure is the difference in head across the board: all
//! of it for a ground paddle with the chamber empty, nothing once the levels have made.
//! The rack, the pinion and any gears between turn a modest push on the windlass into
//! that lift, and how many turns it takes is the price.

use crate::error::{Error, Result};
use crate::units::{GRAVITY, WATER};

/// The push a boater can keep up on a windlass handle, N; more than this and the gear
/// is called heavy.
pub const COMFORTABLE: f64 = 180.0;

/// A paddle board.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Board {
    pub width: f64,
    pub height: f64,
    /// friction between the board and its seat; oak on iron is about half
    pub friction: f64,
    /// the board and rack's weight less what the water buoys up, N
    pub weight: f64,
    /// height of the board's middle, measured as the chamber is
    pub centre: f64,
}

/// The gearing from the windlass to the rack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gear {
    /// the pitch radius of the pinion on the rack
    pub pinion: f64,
    /// how many turns of the spindle make one of the pinion
    pub ratio: f64,
    /// the share of the work that survives the teeth and the bearings
    pub efficiency: f64,
    /// the throw of the windlass, from spindle to handle
    pub handle: f64,
}

/// What winding one paddle takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Winding {
    /// the difference in head across the board at its middle
    pub head: f64,
    /// the lift on the rack to start the board
    pub lift: f64,
    /// the push at the windlass handle
    pub effort: f64,
    /// turns of the windlass to raise the board clear of the opening
    pub turns: f64,
}

impl Gear {
    fn check(&self) -> Result<()> {
        let ok = |v: f64| v.is_finite() && v > 0.0;
        if ok(self.pinion)
            && ok(self.ratio)
            && ok(self.handle)
            && self.efficiency > 0.0
            && self.efficiency <= 1.0
        {
            Ok(())
        } else {
            Err(Error::Paddle(
                "the gear needs a pinion, a ratio, a handle and an efficiency from 0 to 1".into(),
            ))
        }
    }
}

/// The difference in head across a board with its middle at `centre`, the water above at
/// `upper` and the water below at `lower`, all measured as the chamber is. Water below
/// the board's middle presses nothing back on it.
pub fn head(upper: f64, lower: f64, centre: f64) -> f64 {
    ((upper - centre).max(0.0) - (lower - centre).max(0.0)).max(0.0)
}

/// What it takes to wind a board with the given head across it.
pub fn wind(board: &Board, gear: &Gear, upper: f64, lower: f64) -> Result<Winding> {
    gear.check()?;
    let ok = |v: f64| v.is_finite() && v > 0.0;
    if !(ok(board.width) && ok(board.height) && board.friction >= 0.0 && board.weight.is_finite()) {
        return Err(Error::Paddle(
            "the board needs a width, a height and friction not below nought".into(),
        ));
    }
    let h = head(upper, lower, board.centre);
    let pressing = WATER * GRAVITY * h * board.width * board.height;
    let lift = (board.friction * pressing + board.weight).max(0.0);
    let torque = lift * gear.pinion / gear.ratio / gear.efficiency;
    let effort = torque / gear.handle;
    let turns = board.height / (2.0 * std::f64::consts::PI * gear.pinion) * gear.ratio;
    Ok(Winding {
        head: h,
        lift,
        effort,
        turns,
    })
}

/// The gear ratio that brings the effort down to `push` N for a given lift, rounded up to
/// the next half; what a lock keeper asks the fitter for.
pub fn ratio_for(lift: f64, gear: &Gear, push: f64) -> f64 {
    let need = lift * gear.pinion / (gear.efficiency * gear.handle * push);
    (need * 2.0).ceil() / 2.0
}

/// The waiting a boater could save: the head across the board at which the effort falls
/// to what can be managed, so a heavy paddle is drawn a little after the other side.
pub fn manageable_head(board: &Board, gear: &Gear, push: f64) -> f64 {
    let torque = push * gear.handle;
    let lift = torque * gear.ratio * gear.efficiency / gear.pinion;
    let pressing = (lift - board.weight) / board.friction.max(f64::EPSILON);
    (pressing / (WATER * GRAVITY * board.width * board.height)).max(0.0)
}

/// Gravity over a newton: what turns a weight in N into the mass that would give it, kg.
pub fn kilograms_force(n: f64) -> f64 {
    n / GRAVITY
}
