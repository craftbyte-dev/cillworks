//! The one error type every part of the crate returns, so a flight that goes wrong
//! anywhere comes back to the command line the same way.

use crate::units::Kind;

/// Something that could not be worked out, and why.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    /// a quantity that could not be read
    #[error("{text:?} is not a {kind}; write it in {}", kind.units().join(", "))]
    Unit { text: String, kind: Kind },
    /// a chamber that cannot be used
    #[error("chamber {0}")]
    Chamber(String),
    /// a boat that cannot be used
    #[error("boat {0}")]
    Boat(String),
    /// side ponds that cannot be worked
    #[error("side ponds: {0}")]
    Ponds(String),
    /// paddles that cannot fill or empty a chamber
    #[error("filling: {0}")]
    Filling(String),
    /// gates that cannot be set or loaded
    #[error("gates: {0}")]
    Gates(String),
    /// paddle gear that cannot be wound
    #[error("paddle gear: {0}")]
    Paddle(String),
    /// a pound that cannot be used
    #[error("pound {0}")]
    Pound(String),
    /// a flight that cannot be worked
    #[error("flight {0}")]
    Flight(String),
    /// a flight file that cannot be read
    #[error("{0}")]
    File(String),
    /// a day that cannot be worked
    #[error("schedule: {0}")]
    Schedule(String),
    /// a reservoir that cannot be worked
    #[error("reservoir {0}")]
    Reservoir(String),
    /// a summit that cannot be worked
    #[error("summit: {0}")]
    Summit(String),
    /// output that could not be written
    #[error("writing: {0}")]
    Io(String),
}

/// The crate's result.
pub type Result<T> = std::result::Result<T, Error>;

/// Joins a list of problems into one error, or Ok when there are none.
pub fn gather(problems: Vec<String>, make: fn(String) -> Error) -> Result<()> {
    if problems.is_empty() {
        Ok(())
    } else {
        Err(make(problems.join("; ")))
    }
}
