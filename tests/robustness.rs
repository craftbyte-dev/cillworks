//! Every reader given thousands of mangled inputs: each must say yes or no, never panic.

mod common;

use cillworks::units::{self, Kind};
use cillworks::{demand, gauges, season, soundings, spec, traffic};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n.max(1)
    }
}

const NOISE: &[&str] = &[
    "",
    "0",
    "-",
    "e",
    "9e99",
    "NaN",
    ",",
    "\"",
    "[",
    "]",
    "=",
    "\n",
    "..",
    "x",
    " ",
    "#",
    "m",
    "ft",
    "\u{e9}",
    "\u{1f6a3}",
];

/// The text mangled: a piece cut, a piece put in, a line doubled, or the end lost.
fn mangle(text: &str, rng: &mut Rng) -> String {
    let chars: Vec<char> = text.chars().collect();
    let at = rng.below(chars.len() + 1);
    let mut out: String;
    match rng.below(5) {
        0 => {
            let len = 1 + rng.below(6);
            out = chars[..at].iter().collect();
            out.extend(chars.iter().skip(at + len));
        }
        1 => {
            out = chars[..at].iter().collect();
            out.push_str(NOISE[rng.below(NOISE.len())]);
            out.extend(chars.iter().skip(at));
        }
        2 => {
            let lines: Vec<&str> = text.lines().collect();
            let k = rng.below(lines.len());
            let mut l = lines.clone();
            l.insert(k, lines.get(k).copied().unwrap_or(""));
            out = l.join("\n");
        }
        3 => out = chars[..at].iter().collect(),
        _ => {
            let lines: Vec<&str> = text.lines().collect();
            let (a, b) = (rng.below(lines.len()), rng.below(lines.len()));
            let mut l = lines.clone();
            if !l.is_empty() {
                l.swap(a, b);
            }
            out = l.join("\n");
        }
    }
    out
}

fn shake(seed: u64, base: &str, rounds: usize, read: impl Fn(&str)) {
    let mut rng = Rng(seed);
    let mut text = base.to_string();
    for k in 0..rounds {
        // now and then start again from the good text, so the damage stays small
        if k % 7 == 0 {
            text = base.to_string();
        }
        text = mangle(&text, &mut rng);
        read(&text);
    }
}

#[test]
fn flight_files() {
    let base = format!("{}{}", common::FLIGHT, common::WATER);
    shake(11, &base, 3000, |t| {
        let _ = spec::read(t);
    });
}

#[test]
fn arrivals_weather_levels_surveys_and_months() {
    let arrivals =
        "time,name,boat,direction\n08:10,A,narrowboat,down\n08:30,B,57ft x 6ft 10in x 2ft,up\n";
    shake(12, arrivals, 2000, |t| {
        let _ = traffic::parse(t);
    });
    let weather = "day,rain,evaporation,boats\n2025-07-01,0.0,3.8,74\n2025-07-02,6.5,2.0,51\n";
    shake(13, weather, 2000, |t| {
        let _ = season::parse_weather(t);
    });
    let levels =
        "time,pound,level\n2025-06-03 21:00,Pound 1,1.21 m\n2025-06-04 06:00,Pound 1,1.10 m\n";
    shake(14, levels, 2000, |t| {
        let _ = gauges::parse(t);
    });
    let survey = "pound,chainage,depth\nPound 1,0 m,1.2 m\nPound 1,50 m,0.8 m\n";
    shake(15, survey, 2000, |t| {
        let _ = soundings::parse(t);
    });
    let months = "month,boats\nJan,40\nAug,2600\n";
    shake(16, months, 2000, |t| {
        let _ = demand::parse(t);
    });
}

#[test]
fn quantities() {
    let kinds = [
        Kind::Length,
        Kind::Area,
        Kind::Volume,
        Kind::Flow,
        Kind::Duration,
        Kind::Mass,
        Kind::Force,
    ];
    for (seed, base) in [
        "7ft 6in",
        "19,000 gal",
        "8.64 Ml/d",
        "2.2 m",
        "1e3 l/s",
        "-1ft 6in",
    ]
    .iter()
    .enumerate()
    {
        shake(20 + seed as u64, base, 500, |t| {
            for k in kinds {
                if let Ok(v) = units::parse(t, k) {
                    assert!(v.is_finite(), "{t:?} read as {v}");
                }
            }
            let _ = traffic::clock(t);
            let _ = gauges::timestamp(t);
        });
    }
}

#[test]
fn whatever_reads_can_be_worked() {
    // a mangled flight that still reads must still be workable by every model
    let mut rng = Rng(30);
    let base = common::FLIGHT.to_string();
    let mut worked = 0;
    for _ in 0..400 {
        let text = mangle(&base, &mut rng);
        if let Ok(f) = spec::parse(&text) {
            worked += 1;
            let _ = cillworks::check::flight(&f);
            let mut w =
                cillworks::working::Works::new(&f, cillworks::passage::Level::Empty).unwrap();
            let boat = cillworks::boat::Boat::of_kind("short narrowboat").unwrap();
            let _ = w.pass(&boat, cillworks::passage::Direction::Up);
            let _ = cillworks::svg::long_section(&f);
        }
    }
    assert!(worked > 50, "only {worked} mangled flights read");
}
