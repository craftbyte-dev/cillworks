//! `cillworks check`: a flight looked over before the season.

use super::{FINDINGS, OK};
use crate::check;
use crate::error::Result;
use crate::spec::File;
use std::io::Write;

pub(super) fn run(out: &mut dyn Write, file: &File, json: bool) -> Result<i32> {
    let flight = &file.flight;
    let found = check::flight_with(flight, &file.times)?;
    let code = if found.is_empty() { OK } else { FINDINGS };
    if json {
        super::emit(out, &crate::report::json(&found))?;
        return Ok(code);
    }
    if found.is_empty() {
        say!(out, "{}: nothing to look at", flight.name);
        return Ok(code);
    }
    say!(out, "{}: {} things to look at", flight.name, found.len());
    for f in &found {
        say!(out, "  {}: {}", f.at, f.what);
    }
    Ok(code)
}
