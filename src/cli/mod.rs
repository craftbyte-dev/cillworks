//! The cillworks command line. Each command writes to the output it is given and returns
//! an exit code, so tests drive it as a user would.

use crate::error::{Error, Result};
use clap::{Parser, Subcommand};
use std::io::Write;
use std::path::PathBuf;

pub(crate) use shared::{cell, emit, Form};
use shared::{day_of, opening_hours, read_text, Pick, Stand, Way};

/// Writes a line to the output, a broken pipe an error like any other.
macro_rules! say {
    ($out:expr, $($arg:tt)*) => {
        writeln!($out, $($arg)*).map_err(|e| $crate::error::Error::Io(e.to_string()))?
    };
}

mod boats;
mod capacity;
mod check;
mod compare;
mod culvert;
mod day;
mod demand;
mod draw;
mod fill;
mod gates;
mod info;
mod leaks;
mod lockful;
mod new;
mod pass;
mod ponds;
mod report;
mod shared;
mod soundings;
mod water;
mod yields;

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
    /// write lengths in feet and inches and volumes in gallons where a report allows
    #[arg(long, global = true)]
    imperial: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// The locks and pounds of a flight, with their lockfuls
    Info {
        /// the flight file
        flight: PathBuf,
        /// write the flight as JSON
        #[arg(long)]
        json: bool,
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
    /// What side ponds would save on a chamber, from one pond to several
    Ponds {
        /// between the gates
        #[arg(long)]
        length: String,
        /// between the walls
        #[arg(long)]
        width: String,
        /// from the lower water to the upper
        #[arg(long)]
        rise: String,
        /// the most ponds to try
        #[arg(long, default_value_t = 3)]
        count: usize,
        /// each pond's area, such as 150m2; the chamber's own when left out
        #[arg(long)]
        area: Option<String>,
    },
    /// The loads on a pair of mitre gates, and when a boater can push one open
    Gates {
        /// the chamber's width between the quoins
        #[arg(long)]
        width: String,
        /// the water over the cill on the deep side
        #[arg(long)]
        high: String,
        /// the water over the cill on the shallow side
        #[arg(long, default_value = "0")]
        low: String,
        /// each leaf's angle to the line across, in degrees; one in three when left out
        #[arg(long)]
        angle: Option<f64>,
        /// the balance beam's length
        #[arg(long, default_value = "4 m")]
        beam: String,
        /// what a boater pushes with
        #[arg(long, default_value = "250 N")]
        push: String,
    },
    /// What it takes to wind a paddle up against the head
    Paddle {
        /// the board's width
        #[arg(long)]
        width: String,
        /// the board's height
        #[arg(long)]
        height: String,
        /// the difference in head across it
        #[arg(long)]
        head: String,
        /// turns of the spindle to one of the pinion
        #[arg(long, default_value_t = 3.0)]
        ratio: f64,
        /// the pinion's pitch radius
        #[arg(long, default_value = "40 mm")]
        pinion: String,
        /// the windlass's throw
        #[arg(long, default_value = "250 mm")]
        handle: String,
        /// friction between the board and its seat
        #[arg(long, default_value_t = 0.5)]
        friction: f64,
        /// the board and rack's weight in the water
        #[arg(long, default_value = "400 N")]
        weight: String,
    },
    /// One boat worked through the whole flight, and what the pounds did
    Pass {
        /// the flight file
        flight: PathBuf,
        /// her kind, or her length x beam x draught
        #[arg(long, default_value = "narrowboat")]
        boat: String,
        /// the way she is going
        #[arg(long, value_enum)]
        direction: Way,
        /// how the chambers stand when she comes
        #[arg(long, value_enum, default_value = "empty")]
        start: Stand,
        /// take each staircase as it is found rather than setting it first
        #[arg(long)]
        careless: bool,
        /// write what she did as JSON
        #[arg(long)]
        json: bool,
        /// list what each lock did
        #[arg(long)]
        locks: bool,
        /// run water down afterwards to pounds fallen this far, such as 6in
        #[arg(long)]
        make_up: Option<String>,
        /// draw the long section with each pound's lowest water in this SVG file
        #[arg(long)]
        svg: Option<PathBuf>,
    },
    /// A day of boats through the flight: waits, turns, water and the pounds
    Day {
        /// the flight file
        flight: PathBuf,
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
        /// how the keeper picks the next boat
        #[arg(long, value_enum, default_value = "first")]
        policy: Pick,
        /// boats behind the first looked at for a partner; nought for none
        #[arg(long, default_value_t = 3)]
        share: usize,
        /// how long a lone boat waits for a partner, such as 5min
        #[arg(long, default_value = "0")]
        hold: String,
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
        /// list every boat's day
        #[arg(long, conflicts_with = "json")]
        log: bool,
        /// write the day as JSON, every boat included
        #[arg(long, conflicts_with = "csv")]
        json: bool,
        /// write every boat's day as CSV
        #[arg(long, conflicts_with = "log")]
        csv: bool,
        /// draw the day on a time and distance chart in this SVG file as well
        #[arg(long)]
        svg: Option<PathBuf>,
        /// draw the long section with each pound's lowest water of the day in this SVG file
        #[arg(long)]
        section: Option<PathBuf>,
    },
    /// A day's water at the summit: what goes out, what comes in, what the feeders find
    Summit {
        /// the flight file, with its [summit]
        flight: PathBuf,
        /// boats crossing the summit; the file's usual when left out
        #[arg(long)]
        boats: Option<f64>,
        /// evaporation off the summit, in mm
        #[arg(long, default_value_t = 3.0)]
        evaporation: f64,
        /// write the balance as JSON
        #[arg(long)]
        json: bool,
    },
    /// A season of weather at the summit, and the restrictions it brings
    Season {
        /// the flight file, with its [summit] and reservoirs
        flight: PathBuf,
        /// the weather file, CSV of day, rain, evaporation and boats
        weather: PathBuf,
        /// list every day
        #[arg(long)]
        daily: bool,
        /// write every day as JSON
        #[arg(long, conflicts_with = "csv")]
        json: bool,
        /// write every day as CSV
        #[arg(long)]
        csv: bool,
        /// chart the reservoirs through the season in this SVG file as well
        #[arg(long)]
        svg: Option<PathBuf>,
        /// days shut for works, first..last as the weather file writes them; may be repeated
        #[arg(long)]
        stoppage: Vec<String>,
    },
    /// The leak past each lock, from how the pounds fell in a night's level log
    Leaks {
        /// the flight file
        flight: PathBuf,
        /// the level log, CSV of time, pound and level
        log: PathBuf,
        /// the pounds' lining by name, or its seepage a day such as 5mm
        #[arg(long, default_value = "puddled clay")]
        lining: String,
        /// a leak worth mending, such as 3l/s
        #[arg(long, default_value = "3 l/s")]
        limit: String,
        /// write the leaks as JSON
        #[arg(long)]
        json: bool,
    },
    /// A flight looked over before the season: short pounds, cills, leaks and paddles
    Check {
        /// the flight file
        flight: PathBuf,
        /// write what was found as JSON
        #[arg(long)]
        json: bool,
    },
    /// The same day worked six ways: who goes first, and whether boats share
    Compare {
        /// the flight file
        flight: PathBuf,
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
        /// write the six days as JSON
        #[arg(long)]
        json: bool,
    },
    /// The flight written up in Markdown: locks, pounds, findings, a day, the summit
    Report {
        /// the flight file
        flight: PathBuf,
        /// boats in the summer day written up
        #[arg(long, default_value_t = 40)]
        boats: usize,
        /// the file to write; the report goes to the output when left out
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// A flight file to start from
    New {
        /// the flight's name
        #[arg(long, default_value = "New flight")]
        name: String,
        /// how many locks
        #[arg(long, default_value_t = 6)]
        locks: usize,
        /// each lock's rise
        #[arg(long, default_value = "2.2 m")]
        rise: String,
        /// the length of the pounds between
        #[arg(long, default_value = "150 m")]
        pound: String,
        /// broad chambers, 14 ft wide, rather than narrow
        #[arg(long)]
        broad: bool,
        /// make the bottom so many locks a staircase
        #[arg(long, default_value_t = 0)]
        staircase: usize,
        /// add a summit and a reservoir to fill in
        #[arg(long)]
        summit: bool,
    },
    /// A quantity in another unit, such as convert "19000 gal" m3
    Convert {
        /// the quantity with its unit
        value: String,
        /// the unit to give it in
        to: String,
    },
    /// The shoals in a dredging survey of the pounds, and the silt to lift
    Soundings {
        /// the flight file
        flight: PathBuf,
        /// the survey, CSV of pound, chainage and depth at top water level
        survey: PathBuf,
        /// the boat that must get through: a kind, or length x beam x draught
        #[arg(long, default_value = "narrowboat")]
        boat: String,
        /// the depth to dredge to; her draught with room and a foot to spare when left out
        #[arg(long)]
        target: Option<String>,
        /// write the shoals as JSON
        #[arg(long)]
        json: bool,
    },
    /// What a culvert's entry, length, bends, paddle and outfall cost it
    Culvert {
        /// along the culvert
        #[arg(long)]
        length: String,
        /// across it
        #[arg(long)]
        width: String,
        /// its height
        #[arg(long)]
        height: String,
        /// right angled bends
        #[arg(long, default_value_t = 0)]
        bends: usize,
        /// a rounded, bellmouthed entry
        #[arg(long)]
        rounded: bool,
        /// the head across it, for the flow it passes
        #[arg(long, default_value = "2 m")]
        head: String,
    },
    /// What a calculation rests on: lockful, ponds, filling, ropes, gates, pounds and more
    Explain {
        /// the topic; every topic is listed when left out
        topic: Option<String>,
    },
    /// What the summit's water bears: boats a day through a season, and storage needed
    Yield {
        /// the flight file, with its [summit] and reservoirs
        flight: PathBuf,
        /// the weather file
        weather: PathBuf,
    },
    /// The summit's water month by month through a year of boats
    Demand {
        /// the flight file, with its [summit]
        flight: PathBuf,
        /// the boats by month, CSV of month and boats
        months: PathBuf,
        /// write the months as JSON
        #[arg(long)]
        json: bool,
    },
    /// The kinds of boat known, and which of a flight's locks each fits
    Boats {
        /// a flight file to fit them to
        flight: Option<PathBuf>,
        /// write the kinds as JSON
        #[arg(long)]
        json: bool,
    },
    /// How many boats a day the flight can pass, and which lock sets the pace
    Capacity {
        /// the flight file
        flight: PathBuf,
        /// hours the flight is worked in a day
        #[arg(long, default_value_t = 12.0)]
        hours: f64,
        /// write each place's times as JSON
        #[arg(long)]
        json: bool,
    },
    /// The flight drawn in long section as SVG
    Draw {
        /// the flight file
        flight: PathBuf,
        /// the file to write; the drawing goes to the output when left out
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// How long each chamber takes to fill and empty through its paddles
    Fill {
        /// the flight file
        flight: PathBuf,
        /// one lock to follow as it fills
        #[arg(long)]
        lock: Option<String>,
        /// how often to print the level, in seconds
        #[arg(long, default_value_t = 30.0)]
        every: f64,
        /// a boat to check the pull on her ropes for: a kind, or length x beam x draught
        #[arg(long)]
        boat: Option<String>,
        /// chart the one lock's fill in this SVG file as well
        #[arg(long, requires = "lock")]
        svg: Option<PathBuf>,
        /// write the one lock's fill as CSV, a line every half second
        #[arg(long, requires = "lock")]
        csv: bool,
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
    let style = if cli.imperial {
        crate::units::Style::Imperial
    } else {
        crate::units::Style::Metric
    };
    match dispatch(cli.command, out, style) {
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

fn dispatch(command: Command, out: &mut dyn Write, style: crate::units::Style) -> Result<i32> {
    match command {
        Command::Info { flight, json } => info::run(out, &load(&flight)?, json, style),
        Command::Check { flight, json } => check::run(out, &load(&flight)?, json),
        Command::Capacity {
            flight,
            hours,
            json,
        } => capacity::run(out, &load(&flight)?, hours.clamp(1.0, 24.0), json),
        Command::Boats { flight, json } => {
            let flight = match flight {
                Some(p) => Some(load(&p)?),
                None => None,
            };
            boats::run(out, flight.as_ref(), style, json)
        }
        Command::Demand {
            flight,
            months,
            json,
        } => demand::run(
            out,
            &crate::spec::load_file(&flight)?,
            &read_text(&months)?,
            json,
        ),
        Command::Yield { flight, weather } => yields::run(
            out,
            &crate::spec::load_file(&flight)?,
            &read_text(&weather)?,
        ),
        Command::Explain { topic } => explain(out, topic.as_deref()),
        Command::Culvert {
            length,
            width,
            height,
            bends,
            rounded,
            head,
        } => culvert::run(
            out,
            &culvert::Args {
                length,
                width,
                height,
                bends,
                rounded,
                head,
            },
        ),
        Command::Soundings {
            flight,
            survey,
            boat,
            target,
            json,
        } => {
            let text = read_text(&survey)?;
            soundings::run(out, &load(&flight)?, &text, &boat, target.as_deref(), json)
        }
        Command::New {
            name,
            locks,
            rise,
            pound,
            broad,
            staircase,
            summit,
        } => new::new(
            out,
            &new::NewArgs {
                name,
                locks,
                rise,
                pound,
                broad,
                staircase,
                summit,
            },
        ),
        Command::Convert { value, to } => new::convert(out, &value, &to),
        Command::Report {
            flight,
            boats,
            output,
        } => report::run(
            out,
            &crate::spec::load_file(&flight)?,
            boats,
            output.as_deref(),
        ),
        Command::Compare {
            flight,
            arrivals,
            boats,
            down,
            seed,
            json,
        } => {
            let arrivals = day_of(arrivals.as_deref(), boats, down, seed)?;
            compare::run(out, &load(&flight)?, &arrivals, Default::default(), json)
        }
        Command::Draw { flight, output } => {
            draw::long_section(out, &load(&flight)?, output.as_deref())
        }
        Command::Leaks {
            flight,
            log,
            lining,
            limit,
            json,
        } => {
            let text = read_text(&log)?;
            leaks::run(out, &load(&flight)?, &text, &lining, &limit, json)
        }
        Command::Summit {
            flight,
            boats,
            evaporation,
            json,
        } => water::summit(
            out,
            &crate::spec::load_file(&flight)?,
            boats,
            evaporation,
            json,
        ),
        Command::Season {
            flight,
            weather,
            daily,
            json,
            csv,
            svg,
            stoppage,
        } => {
            let text = read_text(&weather)?;
            let stoppages = stoppage
                .iter()
                .map(|s| {
                    s.split_once("..")
                        .map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
                        .ok_or_else(|| {
                            Error::File(format!(
                                "{s:?} is not a stoppage such as 2025-07-08..2025-07-12"
                            ))
                        })
                })
                .collect::<Result<Vec<_>>>()?;
            water::run_season(
                out,
                &crate::spec::load_file(&flight)?,
                &text,
                daily,
                Form::of(json, csv),
                svg.as_deref(),
                &stoppages,
            )
        }
        Command::Day {
            flight,
            arrivals,
            boats,
            down,
            seed,
            policy,
            share,
            hold,
            speed,
            start,
            make_up,
            no_make_up,
            hours,
            pump,
            log,
            json,
            csv,
            svg,
            section,
        } => {
            let arrivals = day_of(arrivals.as_deref(), boats, down, seed)?;
            let settings = crate::schedule::Settings {
                speed,
                policy: match policy {
                    Pick::First => crate::schedule::Policy::FirstCome,
                    Pick::Ready => crate::schedule::Policy::Ready,
                },
                share,
                hold: crate::units::parse(&hold, crate::units::Kind::Duration)?,
                start: start.into(),
                pump: match pump {
                    Some(p) => crate::units::parse(&p, crate::units::Kind::Flow)?,
                    None => 0.0,
                },
                hours: match hours {
                    Some(h) => Some(opening_hours(&h)?),
                    None => None,
                },
                make_up: if no_make_up {
                    None
                } else {
                    Some(crate::units::parse(&make_up, crate::units::Kind::Length)?)
                },
                ..Default::default()
            };
            let to = day::Outputs {
                log,
                json,
                csv,
                svg: svg.as_deref(),
                section: section.as_deref(),
            };
            day::run(out, &load(&flight)?, &arrivals, settings, &to)
        }
        Command::Pass {
            flight,
            boat,
            direction,
            start,
            careless,
            json,
            locks,
            make_up,
            svg,
        } => pass::run(
            out,
            &load(&flight)?,
            &pass::Args {
                boat: &boat,
                direction: direction.into(),
                start: start.into(),
                careless,
                json,
                style,
                locks,
                make_up: match make_up {
                    Some(m) => Some(crate::units::parse(&m, crate::units::Kind::Length)?),
                    None => None,
                },
                svg: svg.as_deref(),
            },
        ),
        Command::Fill {
            flight,
            lock,
            every,
            boat,
            svg,
            csv,
        } => {
            let boat = match boat {
                Some(b) => Some(crate::traffic::boat(&b, &b)?),
                None => None,
            };
            fill::run(
                out,
                &load(&flight)?,
                lock.as_deref(),
                every.max(1.0),
                boat.as_ref(),
                svg.as_deref(),
                csv,
            )
        }
        Command::Gates {
            width,
            high,
            low,
            angle,
            beam,
            push,
        } => gates::gates(
            out,
            &gates::GateArgs {
                width,
                high,
                low,
                angle,
                beam,
                push,
            },
        ),
        Command::Paddle {
            width,
            height,
            head,
            ratio,
            pinion,
            handle,
            friction,
            weight,
        } => gates::paddle(
            out,
            &gates::PaddleArgs {
                width,
                height,
                head,
                ratio,
                pinion,
                handle,
                friction,
                weight,
            },
        ),
        Command::Ponds {
            length,
            width,
            rise,
            count,
            area,
        } => ponds::run(
            out,
            &ponds::Args {
                length,
                width,
                rise,
                count,
                area,
            },
        ),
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
            style,
        ),
    }
}

fn explain(out: &mut dyn Write, topic: Option<&str>) -> Result<i32> {
    use crate::topics::{find, wrap, TOPICS};
    match topic {
        None => {
            for t in TOPICS {
                say!(out, "{:<12} {}", t.name, t.summary);
            }
            Ok(OK)
        }
        Some(name) => {
            let t = find(name).ok_or_else(|| {
                let names: Vec<&str> = TOPICS.iter().map(|t| t.name).collect();
                Error::File(format!("no topic {name:?}; there are {}", names.join(", ")))
            })?;
            say!(
                out, "{}: {}
", t.name, t.summary
            );
            emit(out, &wrap(t.body, 78))?;
            Ok(OK)
        }
    }
}
