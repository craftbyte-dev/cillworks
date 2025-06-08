//! Quantities as they are written on a canal: "72 ft", "7ft 2in", "2.1 m", "86 m3",
//! "19,000 gal", "0.4 m3/s", "12 Ml/d", "8 min" or "25 t". Each kind has a base unit the
//! rest of the crate works in, and a bare number is taken in it.

use crate::error::{Error, Result};
use std::fmt;

/// Standard gravity, m/s2.
pub const GRAVITY: f64 = 9.806_65;

/// The density of canal water, kg/m3; fresh water, near enough at any temperature a
/// boat moves in.
pub const WATER: f64 = 1000.0;

/// An imperial gallon in cubic metres, the gallon British canal records are kept in.
pub const GALLON: f64 = 0.004_546_09;

/// What a quantity measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// metres
    Length,
    /// square metres
    Area,
    /// cubic metres
    Volume,
    /// cubic metres a second
    Flow,
    /// seconds
    Duration,
    /// kilograms
    Mass,
    /// newtons
    Force,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Length => "length",
            Kind::Area => "area",
            Kind::Volume => "volume",
            Kind::Flow => "flow",
            Kind::Duration => "duration",
            Kind::Mass => "mass",
            Kind::Force => "force",
        }
    }

    /// The factor that takes a unit into the base unit. Megalitres are written "Ml" or
    /// "ML" and are matched before the text is lowered, so a millilitre is never meant.
    fn factor(self, unit: &str) -> Option<f64> {
        if unit.is_empty() {
            return Some(1.0);
        }
        UNITS
            .iter()
            .find(|u| u.kind == self && u.spellings.contains(&unit))
            .map(|u| u.factor)
    }

    /// The units a quantity of this kind may be written in, as a reader would write
    /// them, the base unit first.
    pub fn units(self) -> Vec<&'static str> {
        UNITS
            .iter()
            .filter(|u| u.kind == self)
            .map(|u| u.shown)
            .collect()
    }
}

/// A unit: the kind it measures, how it is shown, the spellings read for it once the
/// text is lowered, and its factor to the base unit.
struct Unit {
    kind: Kind,
    shown: &'static str,
    spellings: &'static [&'static str],
    factor: f64,
}

const DAY: f64 = 86_400.0;
const FOOT: f64 = 0.3048;

const fn unit(
    kind: Kind,
    shown: &'static str,
    spellings: &'static [&'static str],
    factor: f64,
) -> Unit {
    Unit {
        kind,
        shown,
        spellings,
        factor,
    }
}

/// Every unit read, the base unit of each kind first.
const UNITS: &[Unit] = &[
    unit(Kind::Length, "m", &["m"], 1.0),
    unit(Kind::Length, "mm", &["mm"], 0.001),
    unit(Kind::Length, "cm", &["cm"], 0.01),
    unit(Kind::Length, "km", &["km"], 1000.0),
    unit(Kind::Length, "ft", &["ft", "'"], FOOT),
    unit(Kind::Length, "in", &["in", "\""], 0.0254),
    unit(Kind::Length, "yd", &["yd"], 0.9144),
    unit(Kind::Length, "mile", &["mi", "mile", "miles"], 1609.344),
    unit(Kind::Area, "m2", &["m2"], 1.0),
    unit(Kind::Area, "ha", &["ha"], 10_000.0),
    unit(Kind::Area, "km2", &["km2"], 1.0e6),
    unit(Kind::Area, "ft2", &["ft2"], FOOT * FOOT),
    unit(Kind::Area, "acre", &["acre", "acres"], 4_046.856_422_4),
    unit(Kind::Volume, "m3", &["m3"], 1.0),
    unit(Kind::Volume, "l", &["l"], 0.001),
    unit(Kind::Volume, "Ml", &["megalitre", "megalitres"], 1000.0),
    unit(Kind::Volume, "gal", &["gal"], GALLON),
    unit(Kind::Volume, "ft3", &["ft3"], FOOT * FOOT * FOOT),
    unit(Kind::Flow, "m3/s", &["m3/s", "cumec"], 1.0),
    unit(Kind::Flow, "l/s", &["l/s"], 0.001),
    unit(Kind::Flow, "m3/h", &["m3/h"], 1.0 / 3600.0),
    unit(Kind::Flow, "m3/d", &["m3/d"], 1.0 / DAY),
    unit(Kind::Flow, "Ml/d", &["megalitre/d"], 1000.0 / DAY),
    unit(Kind::Flow, "ft3/s", &["ft3/s", "cusec"], FOOT * FOOT * FOOT),
    unit(Kind::Flow, "gal/min", &["gal/min"], GALLON / 60.0),
    unit(Kind::Flow, "gal/d", &["gal/d"], GALLON / DAY),
    unit(Kind::Duration, "s", &["s"], 1.0),
    unit(Kind::Duration, "min", &["min"], 60.0),
    unit(Kind::Duration, "h", &["h"], 3600.0),
    unit(Kind::Duration, "d", &["d", "day", "days"], DAY),
    unit(Kind::Mass, "kg", &["kg"], 1.0),
    unit(Kind::Mass, "t", &["t", "tonne", "tonnes"], 1000.0),
    unit(Kind::Mass, "ton", &["ton", "tons"], 1_016.046_908_8),
    unit(Kind::Mass, "lb", &["lb"], 0.453_592_37),
    unit(Kind::Force, "N", &["n"], 1.0),
    unit(Kind::Force, "kN", &["kn"], 1000.0),
    unit(Kind::Force, "kgf", &["kgf"], GRAVITY),
    unit(Kind::Force, "lbf", &["lbf"], 0.453_592_37 * GRAVITY),
];

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Reads a quantity of the given kind into its base unit.
pub fn parse(text: &str, kind: Kind) -> Result<f64> {
    let fail = || Error::Unit {
        text: text.to_string(),
        kind,
    };
    let t = text.trim().replace(',', "");
    if t.is_empty() {
        return Err(fail());
    }
    // megalitres keep their capital so that "ml" is never read as one
    let t = t.replace("Ml", "megalitre").replace("ML", "megalitre");
    let t = t.to_lowercase();
    if kind == Kind::Length {
        if let Some(v) = feet_and_inches(&t) {
            return v.ok_or_else(fail);
        }
    }
    let (value, unit) = split(&t).ok_or_else(fail)?;
    let factor = kind.factor(unit).ok_or_else(fail)?;
    let v = value * factor;
    if v.is_finite() {
        Ok(v)
    } else {
        Err(fail())
    }
}

/// Splits a number from the unit after it, as "12.5" and "ft".
fn split(t: &str) -> Option<(f64, &str)> {
    let bytes = t.as_bytes();
    let mut end = 0;
    while end < bytes.len() {
        let c = bytes[end];
        let exponent = c == b'e'
            && end > 0
            && bytes
                .get(end + 1)
                .is_some_and(|n| n.is_ascii_digit() || *n == b'-' || *n == b'+');
        if c.is_ascii_digit()
            || c == b'.'
            || exponent
            || ((c == b'-' || c == b'+') && (end == 0 || bytes[end - 1] == b'e'))
        {
            end += 1;
        } else {
            break;
        }
    }
    let value: f64 = t[..end].parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some((value, t[end..].trim()))
}

/// Reads "7ft 2in" or "7' 2\"": feet and then inches. None when the text is not of
/// that form, Some(None) when it is and does not read.
fn feet_and_inches(t: &str) -> Option<Option<f64>> {
    let (feet, rest) = t.split_once("ft").or_else(|| t.split_once('\''))?;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    let inches = rest.strip_suffix("in").or_else(|| rest.strip_suffix('"'));
    let read = || {
        let inches = inches?.trim();
        let (f, fu) = split(feet.trim())?;
        let (i, iu) = split(inches)?;
        if !fu.is_empty() || !iu.is_empty() || inches.starts_with(['-', '+']) {
            return None;
        }
        let v = f.abs() * 0.3048 + i * 0.0254;
        Some(if f.is_sign_negative() { -v } else { v })
    };
    Some(read())
}

/// Rounds away a negative nought, which would print as "-0".
fn tidy(v: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    if (v * scale).round() == 0.0 {
        0.0
    } else {
        v
    }
}

/// A length to the centimetre.
pub fn metres(v: f64) -> String {
    format!("{:.2} m", tidy(v, 2))
}

/// A volume to the cubic metre.
pub fn cubic_metres(v: f64) -> String {
    format!("{:.0} m3", tidy(v, 0))
}

/// A flow to the litre a second.
pub fn litres_a_second(v: f64) -> String {
    format!("{:.0} l/s", tidy(v * 1000.0, 0))
}

/// A duration as minutes and seconds, "7 min 05 s", or seconds alone under a minute.
pub fn minutes(v: f64) -> String {
    let s = v.max(0.0).round() as i64;
    if s < 60 {
        format!("{s} s")
    } else {
        format!("{} min {:02} s", s / 60, s % 60)
    }
}

/// A force in newtons, or in kilonewtons from ten thousand up.
pub fn force(v: f64) -> String {
    if v.abs() >= 10_000.0 {
        format!("{:.1} kN", tidy(v / 1000.0, 1))
    } else {
        format!("{:.0} N", tidy(v, 0))
    }
}

/// A mass to a tenth of a tonne.
pub fn tonnes(v: f64) -> String {
    format!("{:.1} t", tidy(v / 1000.0, 1))
}

/// How a report writes its quantities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// metres and cubic metres
    #[default]
    Metric,
    /// feet and inches, and imperial gallons
    Imperial,
}

impl Style {
    /// A length, to the centimetre or the inch.
    pub fn length(self, v: f64) -> String {
        match self {
            Style::Metric => metres(v),
            Style::Imperial => feet_inches(v),
        }
    }

    /// A volume, to the cubic metre or the hundred gallons.
    pub fn volume(self, v: f64) -> String {
        match self {
            Style::Metric => cubic_metres(v),
            Style::Imperial => format!("{:.0} gal", tidy((v / GALLON / 100.0).round() * 100.0, 0)),
        }
    }
}

/// A length in feet and whole inches, "7 ft 2 in", or inches alone under a foot.
pub fn feet_inches(v: f64) -> String {
    let inches = (v.abs() / 0.0254).round() as i64;
    let sign = if v < 0.0 && inches > 0 { "-" } else { "" };
    let (ft, inch) = (inches / 12, inches % 12);
    match (ft, inch) {
        (0, i) => format!("{sign}{i} in"),
        (f, 0) => format!("{sign}{f} ft"),
        (f, i) => format!("{sign}{f} ft {i} in"),
    }
}

/// A count with its noun, "1 lock" or "5 locks".
pub fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}
