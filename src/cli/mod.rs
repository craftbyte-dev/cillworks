//! The cillworks command line. Each command writes to the output it is given and returns
//! an exit code, so tests drive it as a user would.

use crate::error::Result;
use clap::{Parser, Subcommand};
use std::io::Write;
use std::path::PathBuf;

/// Writes a line to the output, a broken pipe an error like any other.
macro_rules! say {
    ($out:expr, $($arg:tt)*) => {
        writeln!($out, $($arg)*).map_err(|e| $crate::error::Error::Io(e.to_string()))?
    };
}

mod info;
mod lockful;

/// The exit codes every command uses.
pub const OK: i32 = 0;
/// an input could not be read or a result found
pub const FAILED: i32 = 1;
/// the command line could not be run
pub const USAGE: i32 = 2;
/// the command ran and found something worth looking at
pub const FINDINGS: i32 = 3;

#[derive(Debug, Parser)]
#[command(
    name = "cillworks",
    version,
    about = "Water, time and forces for canal lock flights"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// The locks and pounds of a flight, with their lockfuls
    Info {
        /// the flight file
        flight: PathBuf,
    },
    /// The water one chamber takes, and what a boat draws through it each way
    Lockful {
        /// between the gates, such as 72ft
        #[arg(long)]
        length: String,
        /// between the walls, such as "7ft 6in"
        #[arg(long)]
        width: String,
        /// from the lower water to the upper
        #[arg(long)]
        rise: String,
        /// where turf sides begin to slope back, above the lower water
        #[arg(long, requires = "batter")]
        batter_from: Option<String>,
        /// how far the turf sides run out for each metre up
        #[arg(long, requires = "batter_from")]
        batter: Option<f64>,
        /// a kind of boat to work through it, such as narrowboat
        #[arg(long)]
        boat: Option<String>,
    },
}

/// Runs the command line on its arguments, the program's name first.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let cli = match Cli::try_parse_from(args) {
        Ok(c) => c,
        Err(e) => {
            let code = if e.use_stderr() { USAGE } else { OK };
            let text = e.render().to_string();
            let _ = if code == OK {
                write!(out, "{text}")
            } else {
                write!(err, "{text}")
            };
            return code;
        }
    };
    match dispatch(cli.command, out) {
        Ok(code) => code,
        Err(e) => {
            let _ = writeln!(err, "cillworks: {e}");
            FAILED
        }
    }
}

fn load(path: &std::path::Path) -> Result<crate::flight::Flight> {
    crate::spec::load(path)
}

fn dispatch(command: Command, out: &mut dyn Write) -> Result<i32> {
    match command {
        Command::Info { flight } => info::run(out, &load(&flight)?),
        Command::Lockful {
            length,
            width,
            rise,
            batter_from,
            batter,
            boat,
        } => lockful::run(
            out,
            &lockful::Args {
                length,
                width,
                rise,
                batter_from,
                batter,
                boat,
            },
        ),
    }
}

/// Pads or cuts text to a width, for the columns of a table.
pub(crate) fn cell(text: &str, width: usize) -> String {
    let t: String = text.chars().take(width).collect();
    format!("{t:<width$}")
}
