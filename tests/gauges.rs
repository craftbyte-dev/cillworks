use cillworks::chamber::Chamber;
use cillworks::flight::{Flight, Lock, Reach, Step};
use cillworks::gauges::{self, Reading};
use cillworks::pound::Pound;

fn reach(name: &str, length: f64, level: f64) -> Reach {
    Reach {
        pound: Pound::new(name, length, 5.0, 1.2),
        level,
    }
}

fn step(name: &str, below: Option<Reach>) -> Step {
    Step {
        lock: Lock::new(Chamber::new(name, 22.0, 2.3, 2.0)),
        below,
    }
}

fn flight() -> Flight {
    Flight {
        name: "Night".into(),
        top: reach("Summit", 10_000.0, 106.0),
        steps: vec![
            step("Lock 1", Some(reach("Pound 1", 200.0, 104.0))),
            step("Lock 2", Some(reach("Pound 2", 150.0, 102.0))),
            step("Lock 3", Some(reach("Bottom", 10_000.0, 100.0))),
        ],
    }
}

/// Readings every hour from 21:00 falling at `rate` m an hour.
fn night(pound: &str, start: f64, rate: f64) -> String {
    let mut out = String::new();
    for h in 0..10 {
        let hour = (21 + h) % 24;
        let day = if 21 + h >= 24 { 4 } else { 3 };
        let level = start - rate * h as f64;
        out.push_str(&format!(
            "2025-06-0{day} {hour:02}:00,{pound},{level:.4} m\n"
        ));
    }
    out
}

#[test]
fn dates_and_times() {
    let a = gauges::timestamp("2025-06-03 21:00").unwrap();
    let b = gauges::timestamp("2025-06-04T06:30").unwrap();
    assert_eq!(b - a, 9.5 * 3600.0);
    assert_eq!(gauges::timestamp("1970-01-01 00:00"), Some(0.0));
    // across the turn of a leap February
    let feb = gauges::timestamp("2024-02-28 12:00").unwrap();
    let mar = gauges::timestamp("2024-03-01 12:00").unwrap();
    assert_eq!(mar - feb, 2.0 * 86_400.0);
    for bad in [
        "2025-13-01 10:00",
        "2025-06-03",
        "June 3 21:00",
        "2025-06-03 25:00",
    ] {
        assert_eq!(gauges::timestamp(bad), None, "{bad}");
    }
}

#[test]
fn a_least_squares_fall() {
    let pts = [(0.0, 1.0), (1.0, 0.9), (2.0, 0.8), (3.0, 0.7)];
    assert!((gauges::slope(&pts).unwrap() + 0.1).abs() < 1e-12);
    assert_eq!(gauges::slope(&[(0.0, 1.0)]), None);
    assert_eq!(gauges::slope(&[(1.0, 1.0), (1.0, 2.0)]), None);
}

#[test]
fn a_falling_pound_points_at_the_gates_below_it() {
    let text = format!(
        "time,pound,level\n{}{}",
        night("Pound 1", 1.20, 0.010),
        night("Pound 2", 1.20, 0.0)
    );
    let readings = gauges::parse(&text).unwrap();
    assert_eq!(readings.len(), 20);
    let est = gauges::leaks(&flight(), &readings, 0.0).unwrap();
    assert_eq!(est.len(), 3);
    assert_eq!(est[1].locks, "Lock 2");
    // the summit holds, so lock 1 lets nothing by
    assert_eq!(est[0].leak, 0.0);
    assert_eq!(est[0].readings, 0);
    // pound 1 falls 10 mm an hour over 1720 m2: lock 2 leaks some 4.8 l/s
    let surface = 200.0 * 8.6;
    assert!(
        (est[1].leak - 0.010 / 3600.0 * surface).abs() < 1e-9,
        "{}",
        est[1].leak
    );
    // pound 2 holds, so lock 3 passes on what lock 2 lets in
    assert!((est[2].leak - est[1].leak).abs() < 1e-9);
    let worst = gauges::worst(&est, 0.001);
    assert_eq!(worst.len(), 2);
    assert!(worst.iter().all(|e| e.leak > 0.001));
}

#[test]
fn seepage_is_taken_off_before_the_gates_are_blamed() {
    let text = format!("time,pound,level\n{}", night("Pound 1", 1.20, 0.010));
    let readings = gauges::parse(&text).unwrap();
    let dry = gauges::leaks(&flight(), &readings, 0.0).unwrap();
    let leaky_bed = gauges::leaks(&flight(), &readings, 0.05).unwrap();
    assert!(leaky_bed[1].leak < dry[1].leak);
}

#[test]
fn logs_that_cannot_be_read() {
    let ok = "time,pound,level\n";
    for (text, want) in [
        ("when,where,what\n", "header"),
        (
            "time,pound,level\n2025-06-03 21:00,Pound 1\n",
            "line 2: wanted 3",
        ),
        (
            "time,pound,level\nyesterday,Pound 1,1.2 m\n",
            "\"yesterday\" is not a date",
        ),
        (
            "time,pound,level\n2025-06-03 21:00,Pound 1,deep\n",
            "\"deep\" is not a length",
        ),
    ] {
        let err = gauges::parse(text).unwrap_err().to_string();
        assert!(err.contains(want), "{err}");
    }
    let stray = vec![Reading {
        at: 0.0,
        pound: "Pound 9".into(),
        level: 1.2,
    }];
    let err = gauges::leaks(&flight(), &stray, 0.0)
        .unwrap_err()
        .to_string();
    assert!(err.contains("no pound called \"Pound 9\""), "{err}");
    assert!(gauges::parse(ok).unwrap().is_empty());
}
