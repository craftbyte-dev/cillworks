//! `cillworks draw`: drawings of a flight as SVG.

use super::OK;
use crate::error::{Error, Result};
use crate::flight::Flight;
use crate::svg;
use std::io::Write;
use std::path::Path;

/// Writes a drawing to a file when one is named, or to the output.
pub(super) fn deliver(out: &mut dyn Write, drawing: &str, file: Option<&Path>) -> Result<i32> {
    match file {
        Some(path) => {
            std::fs::write(path, drawing)
                .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
            say!(out, "wrote {}", path.display());
        }
        None => super::emit(out, drawing)?,
    }
    Ok(OK)
}

pub(super) fn long_section(
    out: &mut dyn Write,
    flight: &Flight,
    file: Option<&Path>,
) -> Result<i32> {
    deliver(out, &svg::long_section(flight), file)
}
