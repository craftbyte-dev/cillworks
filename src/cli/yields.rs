//! `cillworks yield`: what the summit's water will bear through a season.

use super::OK;
use crate::error::{Error, Result};
use crate::season;
use crate::spec::File;
use crate::units;
use std::io::Write;

pub(super) fn run(out: &mut dyn Write, file: &File, weather: &str) -> Result<i32> {
    let w = file
        .water
        .as_ref()
        .ok_or_else(|| Error::File(format!("{} has no [summit] in its file", file.flight.name)))?;
    let days = season::parse_weather(weather)?;
    let boats = season::sustainable(&w.summit, &w.reservoirs, &w.start, &days, &w.plan)?;
    say!(
        out,
        "Through {} days at {}, the summit bears {boats:.0} boats a day before the first restriction",
        days.len(),
        file.flight.name
    );
    // the season's own demand against the reservoirs' inflow, day by day
    let mut inflows = Vec::new();
    let mut demands = Vec::new();
    for d in &days {
        let n = d.boats.unwrap_or(w.plan.boats);
        let at: Vec<f64> = w.plan.ends.iter().map(|s| s * n).collect();
        let b = w.summit.balance(&at, w.plan.per_boat, d.evaporation)?;
        let inflow: f64 = w
            .reservoirs
            .iter()
            .map(|r| r.catchment * d.rain / 1000.0 * r.runoff - r.compensation * 86_400.0)
            .sum();
        let loss = w.reservoirs.first().map_or(0.0, |r| r.feeder_loss);
        inflows.push(inflow);
        demands.push(b.wanted() / (1.0 - loss));
    }
    let need = season::sequent_peak(&inflows, &demands);
    let usable: f64 = w.reservoirs.iter().map(|r| r.capacity() - r.dead()).sum();
    say!(
        out,
        "Its own boats would want {} of storage; the reservoirs hold {} usable",
        units::cubic_metres(need),
        units::cubic_metres(usable)
    );
    Ok(OK)
}
