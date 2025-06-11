//! A day at a flight: boats arriving at either end, waiting their turn, working through
//! lock by lock and moving down the pounds between, with the water following them.
//!
//! Each single lock is a place to queue, and so is each staircase, which a boat must
//! have to herself from end to end. When a lock comes free the keeper takes the next
//! boat as the policy says: the first to come, or the first the lock is already set for,
//! which saves turning it. Boats going the same way can share a chamber when they fit.

use crate::boat::Boat;
use crate::error::{Error, Result};
use crate::flight::Flight;
use crate::packing;
use crate::passage::{Direction, Level};
use crate::timing::{self, Times};
use crate::working::Works;

/// How the next boat at a lock is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// the boat that has waited longest
    FirstCome,
    /// the boat that has waited longest of those the lock is set for, or the longest
    /// waiting of all when it is set for none
    Ready,
}

/// A boat coming to the flight.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrival {
    pub boat: Boat,
    pub direction: Direction,
    /// seconds after the start of the day that she reaches the first lock
    pub at: f64,
}

/// How the day is worked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub times: Times,
    /// a boat's speed along the pounds, m/s
    pub speed: f64,
    pub policy: Policy,
    /// how many boats behind the first the keeper looks for one to share with; nought
    /// for no sharing
    pub share: usize,
    /// how long a lone boat at a free lock waits for another to share with, s
    pub hold: f64,
    /// how the chambers stand at the start
    pub start: Level,
    /// how far a pound may fall below top water level before the keeper runs water
    /// down to it from the top; None to leave the pounds to themselves
    pub make_up: Option<f64>,
    /// the times of day, s after midnight, between which a boat may be started through
    /// a lock; None for a flight open all hours
    pub hours: Option<(f64, f64)>,
    /// whether the gates leak as the day goes on
    pub leaks: bool,
    /// a back pump lifting this flow from the bottom pound to the top all day, m3/s
    pub pump: f64,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            times: Times::default(),
            speed: 0.9,
            policy: Policy::FirstCome,
            share: 3,
            hold: 0.0,
            start: Level::Empty,
            make_up: Some(0.15),
            hours: None,
            leaks: true,
            pump: 0.0,
        }
    }
}

/// One boat's day.
#[derive(Debug, Clone, PartialEq)]
pub struct Log {
    pub boat: String,
    pub direction: Direction,
    pub arrived: f64,
    pub finished: f64,
    /// time spent waiting for locks
    pub waited: f64,
    /// the chambers she shared with another boat
    pub shared: usize,
    /// at each lock or staircase on her way: which, when she reached it, when it was
    /// started for her and when she left it
    pub trail: Vec<Visit>,
}

/// A boat at one lock or staircase.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Visit {
    pub unit: usize,
    pub reached: f64,
    pub started: f64,
    pub left: f64,
}

impl Log {
    /// From the first lock to clear of the last.
    pub fn through(&self) -> f64 {
        self.finished - self.arrived
    }
}

/// What the day came to.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    pub logs: Vec<Log>,
    /// times each lock was worked
    pub lockages: Vec<usize>,
    /// of those, the times it had to be turned first
    pub turned: Vec<usize>,
    pub from_top: f64,
    pub to_bottom: f64,
    pub spilt: Vec<f64>,
    pub lowest: Vec<f64>,
    /// water the keeper ran down from the top to pounds that fell too far
    pub run_down: f64,
    /// water that leaked past each lock
    pub leaked: Vec<f64>,
    /// water the back pump lifted to the top
    pub pumped: f64,
    pub warnings: Vec<String>,
}

impl Day {
    /// The time the last boat cleared the flight.
    pub fn last(&self) -> f64 {
        self.logs.iter().map(|l| l.finished).fold(0.0, f64::max)
    }

    /// The mean wait of the boats.
    pub fn mean_wait(&self) -> f64 {
        if self.logs.is_empty() {
            0.0
        } else {
            self.logs.iter().map(|l| l.waited).sum::<f64>() / self.logs.len() as f64
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Event {
    Arrive { boat: usize, unit: usize },
    Free { unit: usize },
    Hold { unit: usize },
    Reopen { unit: usize },
}

/// The places to queue: single locks and whole staircases, top first.
pub fn units(flight: &Flight) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut run = Vec::new();
    for (i, step) in flight.steps.iter().enumerate() {
        run.push(i);
        if step.below.is_some() {
            out.push(std::mem::take(&mut run));
        }
    }
    out
}

struct Sim<'a> {
    flight: &'a Flight,
    arrivals: &'a [Arrival],
    settings: Settings,
    units: Vec<Vec<usize>>,
    levelling: Vec<(f64, f64)>,
    works: Works,
    queues: Vec<Vec<(usize, f64)>>,
    busy: Vec<bool>,
    holding: Vec<bool>,
    reopening: Vec<bool>,
    events: Vec<(f64, usize, Event)>,
    seq: usize,
    logs: Vec<Option<Log>>,
    day: Day,
}

impl Sim<'_> {
    fn push(&mut self, t: f64, e: Event) {
        self.seq += 1;
        self.events.push((t, self.seq, e));
    }

    fn pop(&mut self) -> Option<(f64, Event)> {
        let i = (0..self.events.len()).min_by(|&a, &b| {
            let (x, y) = (&self.events[a], &self.events[b]);
            x.0.total_cmp(&y.0).then(x.1.cmp(&y.1))
        })?;
        let (t, _, e) = self.events.swap_remove(i);
        Some((t, e))
    }

    /// When the flight next opens, if it is shut at `t`.
    fn closed_until(&self, t: f64) -> Option<f64> {
        let (open, close) = self.settings.hours?;
        // a microsecond's grace, so that the reopening, reached by adding the day back,
        // is never taken for a moment before it
        const GRACE: f64 = 1e-6;
        let day = ((t + GRACE) / 86_400.0).floor() * 86_400.0;
        let tod = t - day;
        if tod + GRACE < open {
            Some(day + open)
        } else if tod >= close {
            Some(day + 86_400.0 + open)
        } else {
            None
        }
    }

    fn route(&self, direction: Direction) -> Vec<usize> {
        match direction {
            Direction::Down => (0..self.units.len()).collect(),
            Direction::Up => (0..self.units.len()).rev().collect(),
        }
    }

    /// The pound's length between a unit and the next on a boat's way.
    fn travel(&self, unit: usize, direction: Direction) -> f64 {
        let reaches = self.flight.reaches();
        let pound = match direction {
            Direction::Down => &reaches[unit + 1].pound,
            Direction::Up => &reaches[unit].pound,
        };
        pound.length / self.settings.speed
    }

    fn first_lock(&self, unit: usize, direction: Direction) -> usize {
        let u = &self.units[unit];
        match direction {
            Direction::Down => u[0],
            Direction::Up => u[u.len() - 1],
        }
    }

    fn start(&mut self, unit: usize, t: f64) {
        if self.busy[unit] || self.queues[unit].is_empty() {
            return;
        }
        // once the flight has shut no boat may start down it, but those already on their
        // way are seen through
        let closed = self.closed_until(t);
        let queue: Vec<(usize, f64)> = self.queues[unit]
            .iter()
            .copied()
            .filter(|&(b, _)| closed.is_none() || self.route(self.arrivals[b].direction)[0] != unit)
            .collect();
        if queue.is_empty() {
            // shut for the night: come back at opening, once, whatever else is waiting
            if let (Some(next), false) = (closed, self.reopening[unit]) {
                self.reopening[unit] = true;
                self.push(next, Event::Reopen { unit });
            }
            return;
        }
        self.holding[unit] = false;
        let pick = match self.settings.policy {
            Policy::FirstCome => 0,
            Policy::Ready => queue
                .iter()
                .position(|&(b, _)| {
                    let d = self.arrivals[b].direction;
                    !self.works.against(self.first_lock(unit, d), d)
                })
                .unwrap_or(0),
        };
        let direction = self.arrivals[queue[pick].0].direction;
        let same: Vec<usize> = std::iter::once(pick)
            .chain(
                (0..queue.len())
                    .filter(|&k| k != pick && self.arrivals[queue[k].0].direction == direction),
            )
            .collect();
        let smallest = self.units[unit]
            .iter()
            .map(|&i| &self.flight.steps[i].lock.chamber)
            .min_by(|a, b| a.lockful().total_cmp(&b.lockful()))
            .expect("a unit has a lock");
        let boats: Vec<Boat> = same
            .iter()
            .map(|&k| self.arrivals[queue[k].0].boat.clone())
            .collect();
        let chosen = packing::from_queue(
            smallest,
            &boats,
            direction == Direction::Down,
            self.settings.share,
        );
        let chosen: Vec<usize> = if chosen.is_empty() { vec![0] } else { chosen };
        let group: Vec<(usize, f64)> = chosen.iter().map(|&c| queue[same[c]]).collect();
        self.queues[unit].retain(|q| !group.contains(q));

        // work the locks of the unit in her direction
        let mut locks = self.units[unit].clone();
        if direction == Direction::Up {
            locks.reverse();
        }
        let mut stages = Vec::new();
        for &i in &locks {
            let turned = self.works.work(i, direction, true, &mut self.day.warnings);
            self.day.lockages[i] += 1;
            self.day.turned[i] += usize::from(turned);
            let (fill, empty) = self.levelling[i];
            stages.extend(timing::stages(
                direction,
                turned,
                fill,
                empty,
                &self.settings.times,
            ));
        }
        for (s, now) in self.day.spilt.iter_mut().zip(self.works.spill()) {
            *s += now;
        }
        for (low, now) in self.day.lowest.iter_mut().zip(self.works.depths()) {
            *low = low.min(now);
        }
        if let Some(margin) = self.settings.make_up {
            self.day.run_down += self.works.make_up(margin);
        }
        let held = timing::occupied(&stages);
        self.busy[unit] = true;
        self.push(t + held, Event::Free { unit });
        let route = self.route(direction);
        let at = route.iter().position(|&u| u == unit).expect("on her route");
        for &(b, arrived) in &group {
            let log = self.logs[b].as_mut().expect("a boat on the move has a log");
            log.waited += t - arrived;
            log.trail.push(Visit {
                unit,
                reached: arrived,
                started: t,
                left: t + held,
            });
            log.shared += usize::from(group.len() > 1);
            match route.get(at + 1) {
                Some(&next) => {
                    let when = t + held + self.travel(unit, direction);
                    self.push(
                        when,
                        Event::Arrive {
                            boat: b,
                            unit: next,
                        },
                    );
                }
                None => log.finished = t + held,
            }
        }
    }
}

/// Works a day's arrivals through a flight.
pub fn run(flight: &Flight, arrivals: &[Arrival], settings: Settings) -> Result<Day> {
    if !(settings.speed > 0.0 && settings.speed.is_finite()) {
        return Err(Error::Schedule("boats must move along the pounds".into()));
    }
    if let Some((open, close)) = settings.hours {
        if !(0.0 <= open && open < close && close <= 86_400.0) {
            return Err(Error::Schedule(
                "the flight must open before it closes, within the day".into(),
            ));
        }
    }
    let works = Works::new(flight, settings.start)?;
    let levelling = flight
        .locks()
        .map(|l| timing::levelling(l, &settings.times))
        .collect::<Result<Vec<_>>>()?;
    let n = flight.steps.len();
    let units = units(flight);
    let reaches = flight.reaches().len();
    let mut sim = Sim {
        flight,
        arrivals,
        settings,
        queues: vec![Vec::new(); units.len()],
        busy: vec![false; units.len()],
        holding: vec![false; units.len()],
        reopening: vec![false; units.len()],
        units,
        levelling,
        works,
        events: Vec::new(),
        seq: 0,
        logs: vec![None; arrivals.len()],
        day: Day {
            logs: Vec::new(),
            lockages: vec![0; n],
            turned: vec![0; n],
            from_top: 0.0,
            to_bottom: 0.0,
            spilt: vec![0.0; reaches],
            lowest: Vec::new(),
            run_down: 0.0,
            leaked: vec![0.0; n],
            pumped: 0.0,
            warnings: Vec::new(),
        },
    };
    sim.day.lowest = sim.works.depths();
    let top = sim.works.content(crate::working::Body::Reach(0));
    let bottom = sim.works.content(crate::working::Body::Reach(reaches - 1));
    for (b, a) in arrivals.iter().enumerate() {
        let misfit: Vec<String> = flight
            .locks()
            .flat_map(|l| a.boat.misfits(&l.chamber, a.direction == Direction::Down))
            .collect();
        if let Some(why) = misfit.first() {
            sim.day.warnings.push(format!("turned away: {why}"));
            continue;
        }
        sim.logs[b] = Some(Log {
            boat: a.boat.name.clone(),
            direction: a.direction,
            arrived: a.at,
            finished: f64::NAN,
            waited: 0.0,
            shared: 0,
            trail: Vec::new(),
        });
        let first = sim.route(a.direction)[0];
        sim.push(
            a.at,
            Event::Arrive {
                boat: b,
                unit: first,
            },
        );
    }
    let mut clock = arrivals.iter().map(|a| a.at).fold(f64::INFINITY, f64::min);
    // a day's events are a few for each boat at each lock; ten thousand times that means
    // the day can never end, which is a fault to report rather than hang on
    let limit = 10_000 * (arrivals.len() + 1) * (sim.units.len() + 1);
    let mut events = 0;
    while let Some((t, e)) = sim.pop() {
        events += 1;
        if events > limit {
            return Err(Error::Schedule(format!(
                "the day does not end: {e:?} at {t:.0} s"
            )));
        }
        if sim.settings.leaks && t > clock {
            for (total, v) in sim.day.leaked.iter_mut().zip(sim.works.leak(t - clock)) {
                *total += v;
            }
        }
        if sim.settings.pump > 0.0 && t > clock {
            sim.day.pumped += sim.works.pump(sim.settings.pump, t - clock);
        }
        clock = clock.max(t);
        match e {
            Event::Arrive { boat, unit } => {
                sim.queues[unit].push((boat, t));
                let lone = sim.queues[unit].len() == 1;
                let wait = sim.settings.hold > 0.0 && sim.settings.share > 0;
                if wait && lone && !sim.busy[unit] && !sim.holding[unit] {
                    sim.holding[unit] = true;
                    sim.push(t + sim.settings.hold, Event::Hold { unit });
                } else {
                    sim.start(unit, t);
                }
            }
            Event::Hold { unit } => {
                if sim.holding[unit] {
                    sim.start(unit, t);
                }
            }
            Event::Reopen { unit } => {
                sim.reopening[unit] = false;
                sim.holding[unit] = false;
                sim.start(unit, t);
            }
            Event::Free { unit } => {
                sim.busy[unit] = false;
                sim.start(unit, t);
            }
        }
    }
    sim.day.from_top = top - sim.works.content(crate::working::Body::Reach(0));
    sim.day.to_bottom = sim.works.content(crate::working::Body::Reach(reaches - 1)) - bottom
        + sim.day.spilt[reaches - 1];
    sim.day.logs = sim.logs.into_iter().flatten().collect();
    for log in sim.day.logs.iter().filter(|l| !l.finished.is_finite()) {
        sim.day
            .warnings
            .push(format!("{} never got through the flight", log.boat));
    }
    Ok(sim.day)
}
