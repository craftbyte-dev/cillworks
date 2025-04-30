//! Looking over a flight for what a keeper would want to know before the season.

use crate::boat::Boat;
use crate::error::Result;
use crate::filling::{self, HAWSER_LIMIT};
use crate::flight::Flight;
use crate::timing::Times;
use crate::units::GRAVITY;

/// How far a lockful may drop a pound before it is called short, m.
pub const SHORT_POUND: f64 = 0.15;
/// A leak worth mending, m3/s.
pub const LEAKY: f64 = 0.005;

/// Something worth looking at in a flight, and where.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Finding {
    pub at: String,
    pub what: String,
}

/// Everything found in a flight, in order down it.
pub fn flight(flight: &Flight) -> Result<Vec<Finding>> {
    flight.check()?;
    let mut out = Vec::new();
    let mut note = |at: &str, what: String| {
        out.push(Finding {
            at: at.to_string(),
            what,
        })
    };
    let nb = Boat::of_kind("narrowboat").expect("a known kind");
    let times = Times::default();
    let reaches = flight.reaches();
    let last = reaches.len() - 1;
    for reach in reaches.iter().take(last).skip(1) {
        let p = &reach.pound;
        let biggest = flight.largest_lockful();
        let drop = p.drop_for(biggest);
        if drop > SHORT_POUND {
            note(
                &p.name,
                format!(
                    "a lockful drops it {:.2} m, so boats will want water run down",
                    drop
                ),
            );
        }
        let rise = p.depth_after(p.depth, biggest) - p.depth;
        if p.depth + rise > p.bank {
            note(&p.name, format!("a lockful let into it stands {:.2} m over its bank before the weir can take it", p.depth + rise - p.bank));
        }
        if p.weir.is_none() {
            note(
                &p.name,
                "has no bywash, so water let down from above has nowhere to go".into(),
            );
        }
    }
    for lock in flight.locks() {
        let c = &lock.chamber;
        let name = lock.name();
        if !nb.misfits(c, true).is_empty() && nb.misfits(c, false).is_empty() {
            note(
                name,
                format!(
                    "a 70 ft boat comes up but not down: {:.2} m clear of the cill",
                    c.usable_length()
                ),
            );
        }
        if lock.leak.flow > LEAKY {
            note(
                name,
                format!("its gates let by {:.0} l/s", lock.leak.flow * 1000.0),
            );
        }
        let fill = filling::fill(c, &lock.top_paddles, times.within, 0.5)?;
        for w in &fill.warnings {
            note(name, w.clone());
        }
        let pull = filling::hawser(c, &fill, nb.mass());
        if pull > HAWSER_LIMIT * nb.mass() * GRAVITY {
            note(name, format!("filling pulls a narrowboat's ropes with {:.0} N, more than 1/{:.0} of her weight", pull, 1.0 / HAWSER_LIMIT));
        }
    }
    Ok(out)
}
