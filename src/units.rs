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
        const DAY: f64 = 86_400.0;
        let f = match (self, unit) {
            (Kind::Length, "" | "m") => 1.0,
            (Kind::Length, "mm") => 0.001,
            (Kind::Length, "cm") => 0.01,
            (Kind::Length, "km") => 1000.0,
            (Kind::Length, "ft" | "'") => 0.3048,
            (Kind::Length, "in" | "\"") => 0.0254,
            (Kind::Length, "yd") => 0.9144,
            (Kind::Length, "mi" | "mile" | "miles") => 1609.344,
            (Kind::Area, "" | "m2") => 1.0,
            (Kind::Area, "ha") => 10_000.0,
            (Kind::Area, "km2") => 1.0e6,
            (Kind::Area, "ft2") => 0.3048 * 0.3048,
            (Kind::Area, "acre" | "acres") => 4_046.856_422_4,
            (Kind::Volume, "" | "m3") => 1.0,
            (Kind::Volume, "l") => 0.001,
            (Kind::Volume, "megalitre" | "megalitres") => 1000.0,
            (Kind::Volume, "gal") => GALLON,
            (Kind::Volume, "ft3") => 0.3048 * 0.3048 * 0.3048,
            (Kind::Flow, "" | "m3/s" | "cumec") => 1.0,
            (Kind::Flow, "l/s") => 0.001,
            (Kind::Flow, "m3/h") => 1.0 / 3600.0,
            (Kind::Flow, "m3/d") => 1.0 / DAY,
            (Kind::Flow, "megalitre/d") => 1000.0 / DAY,
            (Kind::Flow, "ft3/s" | "cusec") => 0.3048 * 0.3048 * 0.3048,
            (Kind::Flow, "gal/min") => GALLON / 60.0,
            (Kind::Flow, "gal/d") => GALLON / DAY,
            (Kind::Duration, "" | "s") => 1.0,
            (Kind::Duration, "min") => 60.0,
            (Kind::Duration, "h") => 3600.0,
            (Kind::Duration, "d" | "day" | "days") => DAY,
            (Kind::Mass, "" | "kg") => 1.0,
            (Kind::Mass, "t" | "tonne" | "tonnes") => 1000.0,
            (Kind::Mass, "ton" | "tons") => 1_016.046_908_8,
            (Kind::Mass, "lb") => 0.453_592_37,
            (Kind::Force, "" | "n") => 1.0,
            (Kind::Force, "kn") => 1000.0,
            (Kind::Force, "kgf") => GRAVITY,
            (Kind::Force, "lbf") => 0.453_592_37 * GRAVITY,
            _ => return None,
        };
        Some(f)
    }
}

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
