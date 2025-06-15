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
/// The least height a pound's bank should stand over its top water level, m.
pub const FREEBOARD: f64 = 0.15;
/// The fastest a chamber should rise, m/s, before it is rough on a small boat.
pub const RISE_RATE: f64 = 1.0 / 60.0;

/// Something worth looking at in a flight, and where.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Finding {
    pub at: String,
    pub what: String,
}

/// Everything found in a flight with the usual times at its locks, in order down it.
pub fn flight(flight: &Flight) -> Result<Vec<Finding>> {
    flight_with(flight, &Times::default())
}

/// Everything found in a flight whose lock jobs take the given times.
pub fn flight_with(flight: &Flight, times: &Times) -> Result<Vec<Finding>> {
    flight.check()?;
    let mut out = Vec::new();
    let mut note = |at: &str, what: String| {
        out.push(Finding {
            at: at.to_string(),
            what,
        })
    };
    let nb = Boat::of_kind("narrowboat").expect("a known kind");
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
        if p.bank - p.depth < FREEBOARD {
            note(
                &p.name,
                format!(
                    "its bank stands only {:.0} mm over top water level",
                    (p.bank - p.depth) * 1000.0
                ),
            );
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
        if fill.peak_rate > RISE_RATE {
            note(
                name,
                format!(
                    "rises {:.1} m a minute at its fastest, rough on a small boat",
                    fill.peak_rate * 60.0
                ),
            );
        }
        let pull = filling::hawser(c, &fill, nb.mass());
        if pull > HAWSER_LIMIT * nb.mass() * GRAVITY {
            note(name, format!("filling pulls a narrowboat's ropes with {:.0} N, more than 1/{:.0} of her weight", pull, 1.0 / HAWSER_LIMIT));
        }
    }
    // a staircase's chambers pass their lockfuls one into the next, so they must match
    for group in flight.staircases() {
        for pair in group.windows(2) {
            let upper = &flight.steps[pair[0]].lock.chamber;
            let lower = &flight.steps[pair[1]].lock.chamber;
            let (lu, ll) = (upper.lockful(), lower.lockful());
            if lu > ll {
                // the surplus stands over the lower chamber's full level
                let over = (lu - ll) / lower.area_at(lower.rise);
                if over > crate::working::FREEBOARD {
                    out.push(Finding {
                        at: lower.name.clone(),
                        what: format!(
                            "{} empties {:.0} m3 more than it holds, {:.2} m over its full level",
                            upper.name,
                            lu - ll,
                            over
                        ),
                    });
                }
            } else if ll - lu > 0.05 * ll {
                // the two come level short of the lower chamber's full level
                let short = (ll - lu) / (upper.area_at(0.0) + lower.area_at(lower.rise));
                out.push(Finding {
                    at: lower.name.clone(),
                    what: format!(
                        "{} does not fill it; they meet {:.2} m short, so it wants water from above first",
                        upper.name, short
                    ),
                });
            }
        }
    }
    // the bywash round each lock must carry what the lock above sends when it empties
    for (i, step) in flight.steps.iter().enumerate() {
        let Some(below) = &step.below else { continue };
        let p = &below.pound;
        let Some(weir) = p.weir else { continue };
        if i + 1 >= flight.steps.len() || weir.crest >= p.bank {
            continue;
        }
        let lock = &step.lock;
        let empty = filling::empty(&lock.chamber, &lock.bottom_paddles, times.within, 0.5)?;
        let carries = p.spill(p.bank);
        if carries < empty.peak_flow {
            out.push(Finding {
                at: p.name.clone(),
                what: format!(
                    "its bywash carries {:.0} l/s with the water at the bank, under the {:.0} l/s {} sends emptying",
                    carries * 1000.0,
                    empty.peak_flow * 1000.0,
                    lock.name()
                ),
            });
        }
    }
    Ok(out)
}
