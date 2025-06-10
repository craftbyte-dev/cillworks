//! How many boats a flight can pass in a day.
//!
//! Each lock, and each staircase taken whole, is held by a boat for a cycle of jobs.
//! Boats taking turns up and down each find it set and need no turning; boats all going
//! one way must have it turned for every one. The slowest place in the flight sets how
//! many boats an hour the flight can take, and a staircase, which a boat must have to
//! herself, is often it.

use crate::error::Result;
use crate::flight::Flight;
use crate::passage::Direction;
use crate::schedule;
use crate::timing::{self, Times};

/// One place in the flight and the boats an hour it passes.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Place {
    pub name: String,
    /// seconds a boat holds it when boats take turns
    pub turns: f64,
    /// seconds a boat holds it when boats all go one way
    pub one_way: f64,
}

impl Place {
    /// Boats an hour when they take turns.
    pub fn alternating(&self) -> f64 {
        3600.0 / self.turns
    }

    /// Boats an hour when they all go one way.
    pub fn same_way(&self) -> f64 {
        3600.0 / self.one_way
    }
}

/// Every place in a flight, top first.
pub fn places(flight: &Flight, times: &Times) -> Result<Vec<Place>> {
    flight.check()?;
    let mut out = Vec::new();
    for unit in schedule::units(flight) {
        let mut turns = 0.0;
        let mut one_way = 0.0;
        for &i in &unit {
            let (fill, empty) = timing::levelling(&flight.steps[i].lock, times)?;
            let set = timing::stages(Direction::Down, false, fill, empty, times);
            let against = timing::stages(Direction::Down, true, fill, empty, times);
            turns += timing::occupied(&set);
            one_way += timing::occupied(&against);
        }
        let first = flight.steps[unit[0]].lock.name();
        let name = if unit.len() > 1 {
            format!("{first} staircase of {}", unit.len())
        } else {
            first.to_string()
        };
        out.push(Place {
            name,
            turns,
            one_way,
        });
    }
    Ok(out)
}

/// The slowest place, which sets what the flight can take.
pub fn bottleneck(places: &[Place]) -> Option<&Place> {
    places.iter().max_by(|a, b| a.one_way.total_cmp(&b.one_way))
}

/// Boats a day the flight can pass in `hours` of working, taking turns and all one way.
pub fn per_day(places: &[Place], hours: f64) -> (f64, f64) {
    match bottleneck(places) {
        Some(p) => {
            let turns = places.iter().map(|p| p.turns).fold(0.0, f64::max);
            (hours * 3600.0 / turns, hours * 3600.0 / p.one_way)
        }
        None => (0.0, 0.0),
    }
}
