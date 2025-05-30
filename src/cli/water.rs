//! `cillworks summit` and `cillworks season`: the summit's water for a day and for a
//! season of weather.

use super::{Form, FINDINGS, OK};
use crate::error::{Error, Result};
use crate::report::{self, SeasonDay, SummitRecord};
use crate::season;
use crate::spec::{File, Water};
use crate::units;
use std::io::Write;

fn water(file: &File) -> Result<&Water> {
    file.water
        .as_ref()
        .ok_or_else(|| Error::File(format!("{} has no [summit] in its file", file.flight.name)))
}

pub(super) fn summit(
    out: &mut dyn Write,
    file: &File,
    boats: Option<f64>,
    evaporation: f64,
    json: bool,
) -> Result<i32> {
    let w = water(file)?;
    let boats = boats.unwrap_or(w.plan.boats);
    let at_ends: Vec<f64> = w.plan.ends.iter().map(|s| s * boats).collect();
    let b = w.summit.balance(&at_ends, w.plan.per_boat, evaporation)?;
    let can: f64 = w
        .reservoirs
        .iter()
        .map(|r| r.feeder * (1.0 - r.feeder_loss) * 86_400.0)
        .sum();
    let short = !w.reservoirs.is_empty() && can < b.wanted();
    let code = if short { FINDINGS } else { OK };
    if json {
        let record = SummitRecord {
            flight: file.flight.name.clone(),
            boats,
            lockage_m3: w
                .summit
                .ends
                .iter()
                .map(|e| e.name.clone())
                .zip(b.lockage.iter().copied())
                .collect(),
            leakage_m3: b.leakage,
            seepage_m3: b.seepage,
            evaporation_m3: b.evaporation,
            streams_m3: b.streams,
            pumped_m3: b.pumped,
            pump_energy_kwh: b.energy,
            wanted_m3: b.wanted(),
        };
        super::emit(out, &report::json(&record))?;
        return Ok(code);
    }
    say!(
        out,
        "A day at the summit of {} with {boats:.0} boats taking {:.2} lockfuls each",
        file.flight.name,
        w.plan.per_boat
    );
    say!(out, "");
    say!(out, "out");
    let row = |out: &mut dyn Write, label: &str, v: f64| -> Result<()> {
        say!(out, "  {label:<31} {:>10}", units::cubic_metres(v));
        Ok(())
    };
    for (e, v) in w.summit.ends.iter().zip(&b.lockage) {
        row(out, &format!("boats at {}", e.name), *v)?;
    }
    row(out, "leaking past the top locks", b.leakage)?;
    row(out, "seepage", b.seepage)?;
    row(out, "evaporation", b.evaporation)?;
    say!(out, "in");
    row(out, "streams", b.streams)?;
    if b.pumped > 0.0 {
        row(out, &format!("back pumps, {:.0} kWh", b.energy), b.pumped)?;
    }
    say!(out, "");
    say!(
        out,
        "The feeders must find {} a day, {:.1} l/s",
        units::cubic_metres(b.wanted()),
        b.wanted() / 86.4
    );
    if short {
        say!(
            out,
            "! the feeders can bring only {} a day to the summit",
            units::cubic_metres(can)
        );
    }
    Ok(code)
}

pub(super) fn run_season(
    out: &mut dyn Write,
    file: &File,
    weather: &str,
    daily: bool,
    form: Form,
    svg: Option<&std::path::Path>,
    stoppages: &[(String, String)],
) -> Result<i32> {
    let w = water(file)?;
    let days = season::parse_weather(weather)?;
    let mut plan = w.plan.clone();
    plan.stoppages.extend_from_slice(stoppages);
    let run = season::run(&w.summit, &w.reservoirs, &w.start, &days, &plan)?;
    // a stoppage for works is planned; a closure for want of water is a finding
    let closed = run.iter().any(|d| {
        d.boats == 0.0
            && d.restriction
                .as_deref()
                .is_some_and(|r| r != season::STOPPAGE)
    });
    let code = if closed { FINDINGS } else { OK };
    let records: Vec<SeasonDay> = run.iter().map(SeasonDay::of).collect();
    if let Some(path) = svg {
        let title = format!("{}: the reservoirs through the season", file.flight.name);
        let doc = crate::svg::season_chart(&title, &run, &w.plan.restrictions);
        std::fs::write(path, doc).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    }
    match form {
        Form::Json => {
            super::emit(out, &report::json(&records))?;
            return Ok(code);
        }
        Form::Csv => {
            super::emit(out, &report::season_csv(&records))?;
            return Ok(code);
        }
        Form::Text => {}
    }
    let lowest = run.iter().map(|d| d.stored).fold(f64::INFINITY, f64::min);
    say!(
        out,
        "A season of {} days at the summit of {}",
        run.len(),
        file.flight.name
    );
    say!(
        out,
        "  stored at the start {:.0}%, at the lowest {:.0}%",
        100.0 * run.first().map_or(0.0, |d| d.stored),
        100.0 * if lowest.is_finite() { lowest } else { 0.0 }
    );
    let delivered: f64 = run.iter().map(|d| d.delivered).sum();
    say!(
        out,
        "  sent to the summit  {}",
        units::cubic_metres(delivered)
    );
    let tally = season::tally(&run);
    if tally.is_empty() {
        say!(out, "  no restrictions");
    }
    for (name, n) in &tally {
        let first = run
            .iter()
            .find(|d| d.restriction.as_deref() == Some(name.as_str()))
            .map_or("", |d| d.day.as_str());
        say!(out, "  {name}: {n} days from {first}");
    }
    if daily {
        say!(out, "");
        say!(
            out,
            "{:<12} {:>7} {:>6} {:>10} {:>10}  restriction",
            "day",
            "stored",
            "boats",
            "wanted",
            "sent"
        );
        for d in &run {
            say!(
                out,
                "{:<12} {:>6.1}% {:>6.0} {:>10} {:>10}  {}",
                d.day,
                100.0 * d.stored,
                d.boats,
                units::cubic_metres(d.wanted),
                units::cubic_metres(d.delivered),
                d.restriction.as_deref().unwrap_or("")
            );
        }
    }
    Ok(code)
}
