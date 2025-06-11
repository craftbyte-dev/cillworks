//! Properties that must hold for any chamber, pond, pound or day, tried on many made up
//! at random from a fixed seed so that a failure can be run again.

use cillworks::boat::Boat;
use cillworks::chamber::{Batter, Chamber};
use cillworks::flight::{Flight, Lock, Reach, Step};
use cillworks::passage::{pass, Direction, Leave, Level};
use cillworks::pound::Pound;
use cillworks::schedule::{self, Arrival, Settings};
use cillworks::sidepond::{self, Pond};
use cillworks::working::{Body, Works};

/// A small fixed generator.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }

    fn pick(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}

fn chamber(rng: &mut Rng) -> Chamber {
    let mut c = Chamber::new(
        "Random",
        rng.range(15.0, 40.0),
        rng.range(2.0, 6.0),
        rng.range(0.6, 5.0),
    );
    if rng.next() < 0.3 {
        c.batter = Some(Batter {
            from: rng.range(0.0, c.rise),
            slope: rng.range(0.2, 2.0),
        });
    }
    c
}

#[test]
fn every_passage_keeps_the_water() {
    let mut rng = Rng(1);
    for _ in 0..500 {
        let c = chamber(&mut rng);
        let d = rng.range(0.0, 0.5 * c.lockful());
        let dir = if rng.next() < 0.5 {
            Direction::Up
        } else {
            Direction::Down
        };
        let found = if rng.next() < 0.5 {
            Level::Full
        } else {
            Level::Empty
        };
        let leave = [Leave::AsFound, Leave::Empty, Leave::Full][rng.pick(3)];
        let x = pass(&c, dir, found, d, leave);
        let gain = match (found, x.after) {
            (Level::Empty, Level::Full) => c.lockful(),
            (Level::Full, Level::Empty) => -c.lockful(),
            _ => 0.0,
        };
        assert!(
            (x.upper + x.lower + gain).abs() < 1e-6 * c.lockful(),
            "{c:?} {x:?}"
        );
        // and a boat never takes less than her own volume less a lockful from above
        assert!(-x.upper <= 2.0 * c.lockful() + d + 1e-9);
    }
}

#[test]
fn ponds_keep_the_water_they_are_given() {
    let mut rng = Rng(2);
    for _ in 0..500 {
        let c = chamber(&mut rng);
        let floor = rng.range(0.0, c.rise * 0.9);
        let pond = Pond {
            area: rng.range(10.0, 300.0),
            floor,
            top: floor + rng.range(0.1, 2.0),
        };
        let z = rng.range(-0.2, c.rise);
        let y = rng.range(pond.floor, pond.top);
        let (nz, ny) = sidepond::meet(&c, z, &pond, y);
        let chamber_gain = if nz >= z {
            c.volume_between(z.max(0.0), nz.max(0.0))
                + c.length * c.width * (nz.min(0.0) - z.min(0.0)).max(0.0)
        } else {
            -(c.volume_between(nz.max(0.0), z.max(0.0))
                + c.length * c.width * (z.min(0.0) - nz.min(0.0)).max(0.0))
        };
        let pond_gain = pond.area * (ny - y);
        assert!(
            (chamber_gain + pond_gain).abs() < 1e-6 * c.lockful(),
            "{c:?} {pond:?} z {z} y {y}: {nz} {ny}"
        );
        assert!(ny >= pond.floor - 1e-9 && ny <= pond.top + 1e-9);
    }
}

#[test]
fn a_pounds_level_follows_its_water() {
    let mut rng = Rng(3);
    for _ in 0..500 {
        let mut p = Pound::new(
            "Random",
            rng.range(20.0, 5000.0),
            rng.range(0.0, 12.0),
            rng.range(0.6, 2.5),
        );
        p.batter = rng.range(0.0, 3.0);
        if p.bed + p.batter == 0.0 {
            continue;
        }
        p.extra = rng.range(0.0, 2000.0);
        let from = rng.range(0.0, 2.0 * p.depth);
        let v = rng.range(-500.0, 500.0);
        let d = p.depth_after(from, v);
        if d == 0.0 {
            assert!(p.volume_between(0.0, from) + v <= 1e-9);
            continue;
        }
        let moved = if d >= from {
            p.volume_between(from, d)
        } else {
            -p.volume_between(d, from)
        };
        assert!(
            (moved - v).abs() < 1e-6 * v.abs().max(1.0),
            "{p:?} {from} {v}: {d}"
        );
    }
}

fn random_flight(rng: &mut Rng) -> Flight {
    let n = 2 + rng.pick(5);
    let mut level = 100.0;
    let mut steps = Vec::new();
    for k in 0..n {
        let rise = rng.range(1.0, 3.5);
        level -= rise;
        let mut lock = Lock::new(Chamber::new(
            &format!("Lock {k}"),
            22.0,
            rng.range(2.3, 4.5),
            rise,
        ));
        if rng.next() < 0.3 {
            lock.ponds = sidepond::ideal(&lock.chamber, 1 + rng.pick(2));
        }
        let stair = k + 1 < n && rng.next() < 0.25;
        let below = if stair {
            None
        } else {
            let length = if k + 1 == n {
                20_000.0
            } else {
                rng.range(40.0, 800.0)
            };
            Some(Reach {
                pound: Pound::new(&format!("Pound {k}"), length, 5.0, 1.3),
                level,
            })
        };
        steps.push(Step { lock, below });
    }
    Flight {
        name: "Random".into(),
        top: Reach {
            pound: Pound::new("Top", 20_000.0, 5.0, 1.3),
            level: 100.0,
        },
        steps,
    }
}

#[test]
fn a_flight_keeps_its_water_however_it_is_worked() {
    let mut rng = Rng(4);
    let boat = Boat::of_kind("short narrowboat").unwrap();
    for _ in 0..60 {
        let f = random_flight(&mut rng);
        let start = if rng.next() < 0.5 {
            Level::Full
        } else {
            Level::Empty
        };
        let mut w = Works::new(&f, start).unwrap();
        let held = |w: &Works| -> f64 {
            let reaches: f64 = (0..f.reaches().len())
                .map(|r| w.content(Body::Reach(r)))
                .sum();
            let chambers: f64 = (0..f.steps.len())
                .map(|i| w.content(Body::Chamber(i)))
                .sum();
            let ponds: f64 = f
                .locks()
                .enumerate()
                .map(|(i, l)| {
                    l.ponds
                        .iter()
                        .zip(w.pond_levels(i))
                        .map(|(p, y)| p.area * (y - p.floor))
                        .sum::<f64>()
                })
                .sum();
            reaches + chambers + ponds
        };
        let before = held(&w);
        let mut gone = 0.0;
        for _ in 0..6 {
            let dir = if rng.next() < 0.5 {
                Direction::Up
            } else {
                Direction::Down
            };
            let p = w.pass(&boat, dir);
            // only the bottom pound's spill leaves the flight
            gone += p.spilt.last().copied().unwrap_or(0.0);
        }
        let after = held(&w);
        assert!(
            (before - after - gone).abs() < 1e-3,
            "{before} {after} {gone}"
        );
    }
}

#[test]
fn every_boat_finishes_a_random_day() {
    let mut rng = Rng(5);
    for round in 0..15 {
        let f = random_flight(&mut rng);
        let boat = Boat::of_kind("short narrowboat").unwrap();
        let arrivals: Vec<Arrival> = (0..12)
            .map(|_| Arrival {
                boat: boat.clone(),
                direction: if rng.next() < 0.5 {
                    Direction::Up
                } else {
                    Direction::Down
                },
                at: rng.range(8.0, 16.0) * 3600.0,
            })
            .collect();
        let s = Settings {
            share: rng.pick(4),
            hold: if rng.next() < 0.5 { 300.0 } else { 0.0 },
            hours: if rng.next() < 0.5 {
                Some((rng.range(7.0, 9.0) * 3600.0, rng.range(11.0, 18.0) * 3600.0))
            } else {
                None
            },
            ..Settings::default()
        };
        let day = schedule::run(&f, &arrivals, s).unwrap();
        assert_eq!(day.logs.len(), 12, "round {round}");
        // random staircases of unlike chambers may flood, but no boat may be lost
        assert!(
            !day.warnings
                .iter()
                .any(|w| w.ends_with("never got through the flight")),
            "round {round}: {:?}",
            day.warnings
        );
        for log in &day.logs {
            assert!(
                log.finished.is_finite() && log.finished > log.arrived,
                "round {round}: {log:?}"
            );
            assert!(log.waited >= 0.0);
            let units = schedule::units(&f).len();
            assert_eq!(log.trail.len(), units);
        }
        let worked: usize = day.lockages.iter().sum();
        assert!(worked <= 12 * f.steps.len());
    }
}
