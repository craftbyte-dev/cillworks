//! The summit: the highest pound, which every boat crossing the canal draws on and
//! which only feeders, streams and pumps fill.
//!
//! Each end of the summit drops down a flight, and a boat going down or coming up takes
//! water from it at the top lock: a lockful for each boat when they all go one way, half
//! that when they take turns, less when they share. The top locks leak, the pound seeps
//! and the sun takes its share, and back pumps can lift some of it up again. Whatever is
//! left over is what the feeders must find.

use crate::error::{Error, Result};
use crate::losses::{self, Leak};
use crate::pound::Pound;
use crate::units::{GRAVITY, WATER};

/// An end of the summit: the top lock of the flight that falls away from it.
#[derive(Debug, Clone, PartialEq)]
pub struct End {
    pub name: String,
    pub lockful: f64,
    pub rise: f64,
    pub leak: Leak,
}

/// A back pump lifting water from below a flight to the summit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BackPump {
    pub flow: f64,
    /// the lift, from the pound below the flight to the summit, with the main's friction
    pub head: f64,
    pub efficiency: f64,
    /// hours it runs each day
    pub hours: f64,
}

impl BackPump {
    /// The water it lifts in a day, m3.
    pub fn daily(&self) -> f64 {
        self.flow * self.hours * 3600.0
    }

    /// The power it draws, kW.
    pub fn power(&self) -> f64 {
        WATER * GRAVITY * self.flow * self.head / self.efficiency / 1000.0
    }

    /// The energy it uses in a day, kWh.
    pub fn energy(&self) -> f64 {
        self.power() * self.hours
    }
}

/// A summit pound and its ends.
#[derive(Debug, Clone, PartialEq)]
pub struct Summit {
    pub pound: Pound,
    pub ends: Vec<End>,
    /// streams and drains running in of their own accord, m3/s
    pub streams: f64,
    /// the lining's seepage, metres a day
    pub lining: f64,
    pub pumps: Vec<BackPump>,
}

/// A day's water at the summit, m3, each way.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Balance {
    /// taken by the boats at each end
    pub lockage: Vec<f64>,
    pub leakage: f64,
    pub seepage: f64,
    pub evaporation: f64,
    pub streams: f64,
    pub pumped: f64,
    /// what the pumps used, kWh
    pub energy: f64,
}

impl Balance {
    /// Everything that leaves the summit in a day.
    pub fn out(&self) -> f64 {
        self.lockage.iter().sum::<f64>() + self.leakage + self.seepage + self.evaporation
    }

    /// Everything that comes in without the feeders.
    pub fn found(&self) -> f64 {
        self.streams + self.pumped
    }

    /// What the feeders must deliver to hold the summit at its level.
    pub fn wanted(&self) -> f64 {
        (self.out() - self.found()).max(0.0)
    }
}

impl Summit {
    /// Ok when the summit can be worked.
    pub fn check(&self) -> Result<()> {
        self.pound.check()?;
        if self.ends.is_empty() {
            return Err(Error::Summit("a summit has an end or two".into()));
        }
        for e in &self.ends {
            if !(e.lockful > 0.0 && e.rise > 0.0) {
                return Err(Error::Summit(format!(
                    "{} needs a lockful and a rise",
                    e.name
                )));
            }
        }
        for p in &self.pumps {
            let ok = p.flow >= 0.0 && p.head > 0.0 && p.efficiency > 0.0 && p.efficiency <= 1.0;
            if !ok || !(0.0..=24.0).contains(&p.hours) {
                return Err(Error::Summit(
                    "a pump needs a flow, a head, an efficiency up to one and up to 24 hours"
                        .into(),
                ));
            }
        }
        if !(self.streams >= 0.0 && self.lining >= 0.0) {
            return Err(Error::Summit(
                "streams and seepage cannot be below nought".into(),
            ));
        }
        Ok(())
    }

    /// A day's balance with `boats` boats through each end, taking `per_boat` lockfuls
    /// each, and `evaporation` mm off the summit.
    pub fn balance(&self, boats: &[f64], per_boat: f64, evaporation: f64) -> Result<Balance> {
        self.check()?;
        if boats.len() != self.ends.len() {
            return Err(Error::Summit(format!(
                "{} ends and {} counts of boats",
                self.ends.len(),
                boats.len()
            )));
        }
        const DAY: f64 = 86_400.0;
        let depth = self.pound.depth;
        Ok(Balance {
            lockage: self
                .ends
                .iter()
                .zip(boats)
                .map(|(e, &n)| e.lockful * per_boat * n.max(0.0))
                .collect(),
            leakage: self.ends.iter().map(|e| e.leak.at(e.rise) * DAY).sum(),
            seepage: losses::seepage(&self.pound, depth, self.lining) * DAY,
            evaporation: losses::evaporation(&self.pound, depth, evaporation) * DAY,
            streams: self.streams * DAY,
            pumped: self.pumps.iter().map(BackPump::daily).sum(),
            energy: self.pumps.iter().map(BackPump::energy).sum(),
        })
    }
}

/// The lockfuls a boat took from the top on a simulated day: the water drawn over the
/// lockful and the boats.
pub fn per_boat(drawn: f64, lockful: f64, boats: usize) -> f64 {
    if boats == 0 || lockful <= 0.0 {
        0.0
    } else {
        drawn / lockful / boats as f64
    }
}
