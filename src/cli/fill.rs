//! `cillworks fill`: how long each chamber takes to fill and empty.

use super::{cell, FINDINGS, OK};
use crate::boat::Boat;
use crate::error::{Error, Result};
use crate::filling::{self, HAWSER_LIMIT};
use crate::flight::Flight;
use crate::timing::Times;
use crate::units::{self, GRAVITY};
use std::io::Write;

pub(super) fn run(
    out: &mut dyn Write,
    flight: &Flight,
    lock: Option<&str>,
    every: f64,
    boat: Option<&Boat>,
    svg: Option<&std::path::Path>,
    csv: bool,
) -> Result<i32> {
    let times = Times::default();
    let mut heavy = 0;
    match lock {
        None => {
            say!(
                out,
                "{} {:>14} {:>14} {:>10} {:>12}",
                cell("lock", 18),
                "fill",
                "empty",
                "peak flow",
                "fastest rise"
            );
            for l in flight.locks() {
                let f = filling::fill(&l.chamber, &l.top_paddles, times.within, 0.5)?;
                let e = filling::empty(&l.chamber, &l.bottom_paddles, times.within, 0.5)?;
                say!(
                    out,
                    "{} {:>14} {:>14} {:>10} {:>8.2} m/min",
                    cell(l.name(), 18),
                    units::minutes(f.time),
                    units::minutes(e.time),
                    units::litres_a_second(f.peak_flow.max(e.peak_flow)),
                    60.0 * f.peak_rate
                );
                for w in &f.warnings {
                    say!(out, "  {}: {w}", l.name());
                }
                if let Some(b) = boat {
                    let pull = filling::hawser(&l.chamber, &f, b.mass());
                    let share = pull / (b.mass() * GRAVITY);
                    if share > HAWSER_LIMIT {
                        heavy += 1;
                        say!(
                            out,
                            "  ! {} pulls {} on {}'s ropes, 1/{:.0} of her weight",
                            l.name(),
                            units::force(pull),
                            b.name,
                            1.0 / share
                        );
                    }
                }
            }
            if let Some(b) = boat {
                say!(
                    out,
                    "{} weighs {}; ropes are asked to hold no more than 1/{:.0} of it",
                    b.name,
                    units::tonnes(b.mass()),
                    1.0 / HAWSER_LIMIT
                );
            }
        }
        Some(name) => {
            let l = flight
                .locks()
                .find(|l| l.name().eq_ignore_ascii_case(name))
                .ok_or_else(|| {
                    Error::Flight(format!("{}: there is no lock called {name:?}", flight.name))
                })?;
            let f = filling::fill(&l.chamber, &l.top_paddles, times.within, 0.5)?;
            if csv {
                let rows: Vec<Vec<String>> = f
                    .samples
                    .iter()
                    .map(|x| {
                        vec![
                            format!("{:.1}", x.t),
                            format!("{:.4}", x.level),
                            format!("{:.5}", x.flow),
                        ]
                    })
                    .collect();
                super::emit(
                    out,
                    &crate::report::csv(&["t_s", "level_m", "flow_m3_per_s"], &rows),
                )?;
                return Ok(OK);
            }
            if let Some(path) = svg {
                let doc = crate::svg::fill_chart(l.name(), &f, l.chamber.rise);
                std::fs::write(path, doc)
                    .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
            }
            say!(
                out,
                "{} filling through {} paddles: full in {}",
                l.name(),
                l.top_paddles.len(),
                units::minutes(f.time)
            );
            say!(out, "{:>8} {:>8} {:>9}", "time", "level", "flow");
            let mut next = 0.0;
            for s in &f.samples {
                if s.t + 1e-9 >= next
                    || std::ptr::eq(s, f.samples.last().expect("a run has samples"))
                {
                    say!(
                        out,
                        "{:>8} {:>6.2} m {:>9}",
                        units::minutes(s.t),
                        s.level,
                        units::litres_a_second(s.flow)
                    );
                    next += every;
                    while next <= s.t {
                        next += every;
                    }
                }
            }
        }
    }
    Ok(if heavy > 0 { FINDINGS } else { OK })
}
