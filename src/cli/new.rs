//! `cillworks new` and `cillworks convert`: a flight file to start from, and quantities
//! from one unit to another.

use super::OK;
use crate::error::{Error, Result};
use crate::units::{self, Kind};
use std::fmt::Write as _;
use std::io::Write;

pub(super) struct NewArgs {
    pub name: String,
    pub locks: usize,
    pub rise: String,
    pub pound: String,
    pub broad: bool,
    pub staircase: usize,
    pub summit: bool,
}

/// A flight file for the given flight, with a comment on every setting.
pub(super) fn template(a: &NewArgs) -> Result<String> {
    if a.locks == 0 || a.locks > 200 {
        return Err(Error::Flight("a new flight has from 1 to 200 locks".into()));
    }
    if a.staircase == 1 || a.staircase > a.locks {
        return Err(Error::Flight(
            "a staircase has two chambers or more, and no more than the flight".into(),
        ));
    }
    let rise = units::parse(&a.rise, Kind::Length)?;
    units::parse(&a.pound, Kind::Length)?;
    let (width, beam) = if a.broad {
        ("14 ft 3 in", "broad")
    } else {
        ("7 ft 6 in", "narrow")
    };
    let mut t = String::new();
    let w = &mut t;
    let _ = writeln!(
        w,
        "# {} locks, {beam}. Every quantity carries its unit.",
        a.locks
    );
    let _ = writeln!(w, "name = {:?}\n", a.name);
    let _ = writeln!(
        w,
        "[chamber]            # every lock unless it says otherwise"
    );
    let _ = writeln!(w, "length = \"74 ft\"     # between the gates");
    let _ = writeln!(w, "width = \"{width}\"");
    let _ = writeln!(
        w,
        "cill = \"2 ft 6 in\"   # how far the upper cill reaches in"
    );
    let _ = writeln!(w, "depth = \"4 ft 6 in\"  # water over the lower cill\n");
    let _ = writeln!(
        w,
        "[pound]              # every pound unless it says otherwise"
    );
    let _ = writeln!(w, "bed = \"5 m\"");
    let _ = writeln!(w, "depth = \"4 ft\"\n");
    let top = 100.0 + rise * a.locks as f64;
    let _ = writeln!(w, "[top]");
    let _ = writeln!(w, "name = \"Summit\"");
    let _ = writeln!(w, "length = \"5 km\"");
    let _ = writeln!(w, "level = \"{top:.2} m\"");
    let mut level = top;
    let stair_from = a.locks - a.staircase;
    for k in 1..=a.locks {
        level -= rise;
        let _ = writeln!(w, "\n[[lock]]");
        let _ = writeln!(w, "name = \"Lock {k}\"");
        if k > stair_from && k < a.locks {
            let _ = writeln!(
                w,
                "rise = \"{rise:.2} m\"  # a staircase chamber, straight into the next"
            );
            continue;
        }
        let (name, length) = if k == a.locks {
            ("Bottom".to_string(), "3 km".to_string())
        } else {
            (format!("Pound {k}"), a.pound.clone())
        };
        let _ = writeln!(
            w,
            "below = {{ name = {name:?}, length = {length:?}, level = \"{level:.2} m\" }}"
        );
    }
    if a.summit {
        let _ = writeln!(w, "\n[summit]");
        let _ = writeln!(w, "boats = 40          # crossing on a summer day");
        let _ = writeln!(
            w,
            "per_boat = 0.75     # lockfuls each takes from the summit"
        );
        let _ = writeln!(w, "\n[[reservoir]]");
        let _ = writeln!(w, "name = \"Reservoir\"");
        let _ = writeln!(w, "curve = [[\"200 m\", \"0 m3\"], [\"205 m\", \"300000 m3\"], [\"210 m\", \"800000 m3\"]]");
        let _ = writeln!(w, "draw_off = \"201 m\"");
        let _ = writeln!(w, "catchment = \"5 km2\"");
        let _ = writeln!(w, "runoff = 0.5");
        let _ = writeln!(w, "feeder = \"0.2 m3/s\"");
    }
    Ok(t)
}

pub(super) fn new(out: &mut dyn Write, a: &NewArgs) -> Result<i32> {
    let text = template(a)?;
    // a template that does not read back is a fault here, not the user's
    crate::spec::read(&text)?;
    super::emit(out, &text)?;
    Ok(OK)
}

/// The units each kind can be written in, base first.
const UNITS: [(Kind, &[&str]); 7] = [
    (
        Kind::Length,
        &["m", "mm", "cm", "km", "ft", "in", "yd", "mile"],
    ),
    (Kind::Area, &["m2", "ha", "km2", "ft2", "acre"]),
    (Kind::Volume, &["m3", "l", "Ml", "gal", "ft3"]),
    (
        Kind::Flow,
        &["m3/s", "l/s", "m3/h", "Ml/d", "ft3/s", "gal/min"],
    ),
    (Kind::Duration, &["s", "min", "h", "d"]),
    (Kind::Mass, &["kg", "t", "ton", "lb"]),
    (Kind::Force, &["N", "kN", "kgf", "lbf"]),
];

pub(super) fn convert(out: &mut dyn Write, value: &str, to: &str) -> Result<i32> {
    let (kind, base) = UNITS
        .iter()
        .find_map(|(k, _)| units::parse(value, *k).ok().map(|v| (*k, v)))
        .filter(|_| value.trim().parse::<f64>().is_err())
        .ok_or_else(|| Error::Unit {
            text: value.to_string(),
            kind: Kind::Length,
        })?;
    let one = units::parse(&format!("1 {to}"), kind)?;
    let v = base / one;
    say!(out, "{value} is {} {to}", tidy(v));
    Ok(OK)
}

/// A number to six significant figures, without trailing noughts.
fn tidy(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let digits = (6 - 1 - v.abs().log10().floor() as i32).max(0) as usize;
    let s = format!("{v:.digits$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}
