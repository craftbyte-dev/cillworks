//! `cillworks ponds`: what side ponds would save on a chamber.

use super::OK;
use crate::chamber::Chamber;
use crate::error::{Error, Result};
use crate::sidepond;
use crate::units::{self, Kind};
use std::io::Write;

pub(super) struct Args {
    pub length: String,
    pub width: String,
    pub rise: String,
    pub count: usize,
    pub area: Option<String>,
}

pub(super) fn run(out: &mut dyn Write, a: &Args) -> Result<i32> {
    let c = Chamber::new(
        "chamber",
        units::parse(&a.length, Kind::Length)?,
        units::parse(&a.width, Kind::Length)?,
        units::parse(&a.rise, Kind::Length)?,
    );
    c.check()?;
    if !(1..=8).contains(&a.count) {
        return Err(Error::Ponds("ask for from 1 to 8 ponds".into()));
    }
    let area = match &a.area {
        Some(t) => Some(units::parse(t, Kind::Area)?),
        None => None,
    };
    let l = c.lockful();
    say!(
        out,
        "A lockful of {} rising {}{}",
        units::cubic_metres(l),
        units::metres(c.rise),
        match area {
            Some(v) => format!(", ponds of {v:.0} m2 each"),
            None => ", ponds the size of the chamber".to_string(),
        }
    );
    say!(out, "");
    say!(
        out,
        "ponds  from above  saving  ideal   floors, top pond first"
    );
    for n in 1..=a.count {
        let mut ponds = sidepond::ideal(&c, n);
        if let Some(v) = area {
            for p in &mut ponds {
                p.area = v;
            }
        }
        let s = sidepond::steady(&c, &ponds)?;
        let floors: Vec<String> = ponds.iter().map(|p| format!("{:.2}", p.floor)).collect();
        say!(
            out,
            "{n:>5}  {:>10}  {:>5.1}%  {:>5.1}%  {} m",
            units::cubic_metres(s.from_upper),
            100.0 * s.saving,
            100.0 * sidepond::ideal_saving(n),
            floors.join(", ")
        );
    }
    Ok(OK)
}
