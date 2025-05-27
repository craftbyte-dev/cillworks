//! cillworks works out what a flight of canal locks does with its water and its time:
//! how much a boat takes from the summit, what side ponds save, how long a chamber takes
//! to fill, what the gates and paddles hold back, and how the pounds between the locks
//! rise and fall as boats work through.
//!
//! Lengths are in metres, volumes in cubic metres, flows in cubic metres a second,
//! durations in seconds and masses in kilograms throughout; [`units`] reads quantities
//! written in other units.

pub mod boat;
pub mod capacity;
pub mod chamber;
pub mod check;
pub mod cli;
pub mod culvert;
pub mod demand;
pub mod error;
pub mod filling;
pub mod flight;
pub mod gates;
pub mod gauges;
pub mod losses;
pub mod packing;
pub mod paddlegear;
pub mod passage;
pub mod pound;
pub mod report;
pub mod reservoir;
pub mod schedule;
pub mod season;
pub mod sidepond;
pub mod soundings;
pub mod spec;
pub mod summit;
pub mod svg;
pub mod timing;
pub mod topics;
pub mod traffic;
pub mod units;
pub mod working;

pub use error::{Error, Result};
pub use units::Kind;
