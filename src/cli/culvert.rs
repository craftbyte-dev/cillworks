//! `cillworks culvert`: what a culvert's parts cost it.

use super::OK;
use crate::culvert::{self, Culvert};
use crate::error::Result;
use crate::units::{self, Kind, GRAVITY};
use std::io::Write;

pub(super) struct Args {
    pub length: String,
    pub width: String,
    pub height: String,
    pub bends: usize,
    pub rounded: bool,
    pub head: String,
}

pub(super) fn run(out: &mut dyn Write, a: &Args) -> Result<i32> {
    let mut c = Culvert::new(
        units::parse(&a.length, Kind::Length)?,
        units::parse(&a.width, Kind::Length)?,
        units::parse(&a.height, Kind::Length)?,
        a.bends,
    );
    if a.rounded {
        c.entry = culvert::ROUNDED_ENTRY;
    }
    c.check()?;
    let head = units::parse(&a.head, Kind::Length)?;
    let l = c.losses();
    say!(
        out,
        "A culvert {} long, {} by {}, with {} bend{}",
        units::metres(c.length),
        units::metres(c.width),
        units::metres(c.height),
        c.bends,
        if c.bends == 1 { "" } else { "s" }
    );
    for (name, k) in [
        ("entry", l.entry),
        ("friction", l.friction),
        ("bends", l.bends),
        ("paddle drawn", l.paddle),
        ("into the chamber", l.exit),
    ] {
        say!(out, "  {name:<18} {k:>5.2}");
    }
    say!(out, "  {:<18} {:>5.2}", "together", l.total());
    let q = c.area() * c.coefficient() * (2.0 * GRAVITY * head).sqrt();
    say!(
        out,
        "Coefficient {:.3}: under {} it passes {}",
        c.coefficient(),
        units::metres(head),
        units::litres_a_second(q)
    );
    Ok(OK)
}
