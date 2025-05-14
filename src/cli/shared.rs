//! What the commands share: the enums the command line reads, how a command writes,
//! and reading the files a command is given.

use super::{Error, Result};
use crate::passage::{Direction, Level};
use clap::ValueEnum;
use std::io::Write;
use std::path::Path;

/// Which way a boat goes, on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Way {
    Up,
    Down,
}

impl From<Way> for Direction {
    fn from(w: Way) -> Direction {
        match w {
            Way::Up => Direction::Up,
            Way::Down => Direction::Down,
        }
    }
}

/// How chambers stand, on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Stand {
    Full,
    Empty,
}

impl From<Stand> for Level {
    fn from(s: Stand) -> Level {
        match s {
            Stand::Full => Level::Full,
            Stand::Empty => Level::Empty,
        }
    }
}

/// How the keeper picks the next boat, on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Pick {
    /// the boat that has waited longest
    First,
    /// a boat the lock is set for, before one it is not
    Ready,
}

/// Reads a file the command was given, naming it when it cannot be read.
pub(crate) fn read_text(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| Error::File(format!("{}: {e}", path.display())))
}

/// The day's boats: from an arrivals file when one is named, or made up.
pub(crate) fn day_of(
    file: Option<&Path>,
    boats: usize,
    down: u32,
    seed: u64,
) -> Result<Vec<crate::schedule::Arrival>> {
    match file {
        Some(path) => crate::traffic::parse(&read_text(path)?),
        None => Ok(crate::traffic::summer_day(boats, down.min(100), seed)),
    }
}

/// Reads "08:00-18:00" as the times of day a flight opens and closes.
pub(crate) fn opening_hours(text: &str) -> Result<(f64, f64)> {
    let fail = || Error::Schedule(format!("{text:?} is not opening hours such as 08:00-18:00"));
    let (a, b) = text.split_once('-').ok_or_else(fail)?;
    let open = crate::traffic::clock(a).ok_or_else(fail)?;
    let close = if b.trim() == "24:00" {
        86_400.0
    } else {
        crate::traffic::clock(b).ok_or_else(fail)?
    };
    Ok((open, close))
}

/// How a command writes what it found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Form {
    Text,
    Json,
    Csv,
}

impl Form {
    pub(crate) fn of(json: bool, csv: bool) -> Form {
        match (json, csv) {
            (true, _) => Form::Json,
            (_, true) => Form::Csv,
            _ => Form::Text,
        }
    }
}

/// Writes text as it is, a broken pipe an error like any other.
pub(crate) fn emit(out: &mut dyn Write, text: &str) -> Result<()> {
    write!(out, "{text}").map_err(|e| Error::Io(e.to_string()))
}

/// Pads or cuts text to a width, for the columns of a table.
pub(crate) fn cell(text: &str, width: usize) -> String {
    let t: String = text.chars().take(width).collect();
    format!("{t:<width$}")
}
