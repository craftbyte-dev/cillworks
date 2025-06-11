//! What the commands share: the enums the command line reads, how a command writes,
//! and reading the files a command is given.

use super::{Error, Result};
use crate::passage::{Direction, Level};
use clap::{Args, ValueEnum};
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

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

/// The boats of a day, as the day and compare commands both take them.
#[derive(Debug, Args)]
pub(crate) struct Traffic {
    /// the boats that came, as CSV; a made up summer day when left out
    #[arg(long)]
    arrivals: Option<PathBuf>,
    /// boats in a made up day
    #[arg(long, default_value_t = 40)]
    boats: usize,
    /// of every hundred boats in a made up day, how many go down
    #[arg(long, default_value_t = 50)]
    down: u32,
    /// the seed of a made up day
    #[arg(long, default_value_t = 1)]
    seed: u64,
}

impl Traffic {
    pub(crate) fn arrivals(&self) -> Result<Vec<crate::schedule::Arrival>> {
        day_of(self.arrivals.as_deref(), self.boats, self.down, self.seed)
    }
}

/// How a flight is worked through a day, as the day and compare commands both take it.
#[derive(Debug, Args)]
pub(crate) struct Working {
    /// a boat's speed along the pounds, m/s
    #[arg(long, default_value_t = 0.9)]
    speed: f64,
    /// how the chambers stand at dawn
    #[arg(long, value_enum, default_value = "empty")]
    start: Stand,
    /// how far a pound may fall before water is run down to it, such as 6in
    #[arg(long, default_value = "0.15 m", conflicts_with = "no_make_up")]
    make_up: String,
    /// leave the pounds to fall as they will
    #[arg(long)]
    no_make_up: bool,
    /// the hours boats may be started through, such as 08:00-18:00
    #[arg(long)]
    hours: Option<String>,
    /// a back pump lifting from the bottom pound to the top all day, such as 30l/s
    #[arg(long)]
    pump: Option<String>,
}

impl Working {
    /// The settings these options make, with the keeper's choices left as usual.
    pub(crate) fn settings(&self) -> Result<crate::schedule::Settings> {
        use crate::units::{parse, Kind};
        Ok(crate::schedule::Settings {
            speed: self.speed,
            start: self.start.into(),
            pump: match &self.pump {
                Some(p) => parse(p, Kind::Flow)?,
                None => 0.0,
            },
            hours: match &self.hours {
                Some(h) => Some(opening_hours(h)?),
                None => None,
            },
            make_up: if self.no_make_up {
                None
            } else {
                Some(parse(&self.make_up, Kind::Length)?)
            },
            ..Default::default()
        })
    }
}
