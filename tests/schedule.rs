use cillworks::boat::Boat;
use cillworks::chamber::Chamber;
use cillworks::flight::{Flight, Lock, Reach, Step};
use cillworks::passage::{Direction, Level};
use cillworks::pound::Pound;
use cillworks::schedule::{self, Arrival, Policy, Settings};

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

/// Three narrow locks 300 m apart.
fn flight() -> Flight {
    Flight {
        name: "Three".into(),
        top: reach("Summit", 20_000.0, 106.0),
        steps: vec![
            step("Lock 1", Some(reach("Pound 1", 300.0, 104.0))),
            step("Lock 2", Some(reach("Pound 2", 300.0, 102.0))),
            step("Lock 3", Some(reach("Bottom", 20_000.0, 100.0))),
        ],
    }
}

fn nb(name: &str) -> Boat {
    Boat::new(name, 18.0, 2.08, 0.6, 0.8)
}

fn arrive(name: &str, direction: Direction, at: f64) -> Arrival {
    Arrival {
        boat: nb(name),
        direction,
        at,
    }
}

#[test]
fn one_boat_down() {
    let s = Settings {
        start: Level::Full,
        ..Settings::default()
    };
    let day = schedule::run(&flight(), &[arrive("Ada", Direction::Down, 0.0)], s).unwrap();
    assert_eq!(day.logs.len(), 1);
    let log = &day.logs[0];
    assert_eq!(log.waited, 0.0);
    assert_eq!(day.lockages, vec![1, 1, 1]);
    assert_eq!(day.turned, vec![0, 0, 0]);
    // three passages and two pounds of 300 m at 0.9 m/s
    assert!(
        log.through() > 2.0 * 300.0 / 0.9 + 3.0 * 400.0,
        "{}",
        log.through()
    );
    assert!(
        log.through() < 2.0 * 300.0 / 0.9 + 3.0 * 900.0,
        "{}",
        log.through()
    );
    assert!(day.from_top.abs() < 1.0);
    assert!((day.last() - log.finished).abs() < 1e-9);
}

#[test]
fn the_second_boat_waits_her_turn() {
    let s = Settings {
        start: Level::Full,
        share: 0,
        ..Settings::default()
    };
    let arrivals = [
        arrive("Ada", Direction::Down, 0.0),
        arrive("Bea", Direction::Down, 60.0),
    ];
    let day = schedule::run(&flight(), &arrivals, s).unwrap();
    assert_eq!(day.logs[0].waited, 0.0);
    assert!(day.logs[1].waited > 0.0);
    // the locks Ada left empty must be filled again for Bea
    assert_eq!(day.turned, vec![1, 1, 1]);
    assert_eq!(day.lockages, vec![2, 2, 2]);
    assert!(day.logs[1].finished > day.logs[0].finished);
    assert!(day.mean_wait() > 0.0);
}

#[test]
fn boats_going_the_same_way_share() {
    let s = Settings {
        start: Level::Full,
        hold: 120.0,
        ..Settings::default()
    };
    let broad = |mut f: Flight| {
        for st in &mut f.steps {
            st.lock.chamber.width = 4.4;
        }
        f
    };
    let arrivals = [
        arrive("Ada", Direction::Down, 0.0),
        arrive("Bea", Direction::Down, 30.0),
    ];
    let day = schedule::run(&broad(flight()), &arrivals, s).unwrap();
    // Ada waits for Bea, seen coming, and they go down together
    assert!(day.logs.iter().all(|l| l.shared == 3), "{:?}", day.logs);
    assert_eq!(day.lockages, vec![1, 1, 1]);
    assert!((day.logs[0].waited - 30.0).abs() < 1e-9);
    // with nobody coming the hold is time lost
    let alone = schedule::run(&broad(flight()), &arrivals[..1], s).unwrap();
    assert!((alone.logs[0].waited - 3.0 * 120.0).abs() < 1e-9);
    let unheld = Settings { hold: 0.0, ..s };
    let day = schedule::run(&broad(flight()), &arrivals, unheld).unwrap();
    assert_eq!(day.lockages, vec![2, 2, 2]);
}

#[test]
fn a_keeper_who_takes_the_ready_boat_turns_fewer_locks() {
    let mut arrivals = Vec::new();
    for k in 0..6 {
        let t = k as f64 * 400.0;
        arrivals.push(arrive(&format!("Down {k}"), Direction::Down, t));
        arrivals.push(arrive(&format!("Up {k}"), Direction::Up, t + 50.0));
    }
    let fifo = Settings {
        share: 0,
        ..Settings::default()
    };
    let ready = Settings {
        policy: Policy::Ready,
        ..fifo
    };
    let a = schedule::run(&flight(), &arrivals, fifo).unwrap();
    let b = schedule::run(&flight(), &arrivals, ready).unwrap();
    let turns = |d: &schedule::Day| d.turned.iter().sum::<usize>();
    assert!(turns(&b) <= turns(&a), "{} {}", turns(&b), turns(&a));
    assert!(
        b.from_top <= a.from_top + 1.0,
        "{} {}",
        b.from_top,
        a.from_top
    );
    assert_eq!(a.logs.len(), 12);
    assert!(a.logs.iter().all(|l| l.finished.is_finite()));
}

#[test]
fn boats_that_cannot_use_the_flight() {
    let wide = Arrival {
        boat: Boat::of_kind("widebeam").unwrap(),
        direction: Direction::Up,
        at: 0.0,
    };
    let day = schedule::run(&flight(), &[wide], Settings::default()).unwrap();
    assert!(day.logs.is_empty());
    assert!(day.warnings[0].starts_with("turned away: widebeam is 3.66 m in the beam"));
    let still = Settings {
        speed: 0.0,
        ..Settings::default()
    };
    assert!(schedule::run(&flight(), &[], still)
        .unwrap_err()
        .to_string()
        .starts_with("schedule: "));
}

#[test]
fn the_keeper_keeps_the_pounds_up() {
    let mut f = flight();
    f.steps[0].below = Some(reach("Short", 40.0, 104.0));
    let mut arrivals = Vec::new();
    for k in 0..8 {
        arrivals.push(arrive(&format!("Up {k}"), Direction::Up, k as f64 * 300.0));
    }
    let left = Settings {
        make_up: None,
        ..Settings::default()
    };
    let kept = Settings::default();
    let a = schedule::run(&f, &arrivals, left).unwrap();
    let b = schedule::run(&f, &arrivals, kept).unwrap();
    assert_eq!(a.run_down, 0.0);
    assert!(b.run_down > 0.0);
    // left alone the short pound falls to under half its depth; kept, it dips by the
    // margin and a little more
    assert!(a.lowest[1] < 0.5, "{:?}", a.lowest);
    assert!(b.lowest[1] > 0.85, "{:?}", b.lowest);
    assert!(b.from_top > a.from_top);
}

#[test]
fn every_boat_leaves_a_trail() {
    let s = Settings {
        start: Level::Full,
        share: 0,
        ..Settings::default()
    };
    let arrivals = [
        arrive("Ada", Direction::Down, 0.0),
        arrive("Bea", Direction::Up, 100.0),
    ];
    let day = schedule::run(&flight(), &arrivals, s).unwrap();
    for log in &day.logs {
        assert_eq!(log.trail.len(), 3);
        assert!(log
            .trail
            .iter()
            .all(|v| v.reached <= v.started && v.started < v.left));
        assert!(log.trail.windows(2).all(|w| w[0].left < w[1].reached));
        assert!((log.trail[2].left - log.finished).abs() < 1e-9);
    }
    // down from the top lock, up from the bottom
    assert_eq!(day.logs[0].trail[0].unit, 0);
    assert_eq!(day.logs[1].trail[0].unit, 2);
}

#[test]
fn a_flight_with_opening_hours() {
    let s = Settings {
        start: Level::Full,
        hours: Some((8.0 * 3600.0, 18.0 * 3600.0)),
        ..Settings::default()
    };
    // early: she waits for the keeper
    let early = schedule::run(
        &flight(),
        &[arrive("Lark", Direction::Down, 7.0 * 3600.0)],
        s,
    )
    .unwrap();
    assert!(
        (early.logs[0].waited - 3600.0).abs() < 1e-6,
        "{}",
        early.logs[0].waited
    );
    // late: she waits for the morning
    let late = schedule::run(
        &flight(),
        &[arrive("Owl", Direction::Down, 18.5 * 3600.0)],
        s,
    )
    .unwrap();
    let log = &late.logs[0];
    assert!((log.trail[0].started - (86_400.0 + 8.0 * 3600.0)).abs() < 1e-6);
    assert!(log.finished > 86_400.0);
    // within the hours nothing changes
    let day = schedule::run(
        &flight(),
        &[arrive("Day", Direction::Down, 10.0 * 3600.0)],
        s,
    )
    .unwrap();
    assert_eq!(day.logs[0].waited, 0.0);
    let bad = Settings {
        hours: Some((18.0 * 3600.0, 8.0 * 3600.0)),
        ..s
    };
    assert!(schedule::run(&flight(), &[], bad)
        .unwrap_err()
        .to_string()
        .contains("open before it closes"));
}

#[test]
fn a_boat_already_in_the_flight_is_seen_through_after_closing() {
    let s = Settings {
        start: Level::Full,
        hours: Some((8.0 * 3600.0, 18.0 * 3600.0)),
        ..Settings::default()
    };
    // in at the top just before six, she is still worked down after it
    let day = schedule::run(
        &flight(),
        &[arrive("Last", Direction::Down, 17.9 * 3600.0)],
        s,
    )
    .unwrap();
    let log = &day.logs[0];
    assert_eq!(log.waited, 0.0);
    assert!(log.trail[2].started > 18.0 * 3600.0);
    assert!(log.finished < 86_400.0);
}

#[test]
fn the_gates_leak_through_the_day() {
    let mut f = flight();
    f.steps[1].lock.leak = cillworks::losses::Leak {
        flow: 0.01,
        head: 2.0,
    };
    let arrivals = [
        arrive("Morning", Direction::Down, 0.0),
        arrive("Evening", Direction::Down, 36_000.0),
    ];
    let s = Settings {
        start: Level::Full,
        ..Settings::default()
    };
    let day = schedule::run(&f, &arrivals, s).unwrap();
    // ten hours and more at 10 l/s past lock 2 alone
    assert!(day.leaked[1] > 360.0, "{:?}", day.leaked);
    assert_eq!(day.leaked[0], 0.0);
    let dry = schedule::run(&f, &arrivals, Settings { leaks: false, ..s }).unwrap();
    assert!(dry.leaked.iter().all(|&v| v == 0.0));
}

#[test]
fn a_back_pump_returns_water_to_the_top() {
    let arrivals = [
        arrive("Ada", Direction::Down, 0.0),
        arrive("Bea", Direction::Down, 7200.0),
    ];
    let without = schedule::run(&flight(), &arrivals, Settings::default()).unwrap();
    let with = schedule::run(
        &flight(),
        &arrivals,
        Settings {
            pump: 0.02,
            ..Settings::default()
        },
    )
    .unwrap();
    // twenty litres a second over the two hours and more of the day
    assert!(with.pumped > 0.02 * 7200.0, "{}", with.pumped);
    assert!(
        (without.from_top - with.from_top - with.pumped).abs() < 1.0,
        "{} {} {}",
        without.from_top,
        with.from_top,
        with.pumped
    );
    assert_eq!(without.pumped, 0.0);
}

#[test]
fn a_boat_held_for_a_partner_at_closing_is_not_forgotten() {
    let s = Settings {
        start: Level::Full,
        hold: 300.0,
        hours: Some((8.0 * 3600.0, 12.0 * 3600.0)),
        ..Settings::default()
    };
    // she comes alone just before noon, is held for a partner, and the flight shuts
    let day = schedule::run(
        &flight(),
        &[arrive("Lone", Direction::Down, 11.95 * 3600.0)],
        s,
    )
    .unwrap();
    let log = &day.logs[0];
    assert!(log.finished.is_finite(), "{log:?}");
    assert!(log.trail[0].started >= 86_400.0 + 8.0 * 3600.0, "{log:?}");
    assert!(day.warnings.is_empty(), "{:?}", day.warnings);
}

#[test]
fn an_awkward_opening_time_still_opens() {
    // an opening time that does not survive adding a day and taking it off again exactly
    let open = 27_659.554_201_419_57;
    let s = Settings {
        start: Level::Full,
        hold: 300.0,
        hours: Some((open, 50_643.420_528_031_376)),
        ..Settings::default()
    };
    let late = [
        arrive("Late", Direction::Down, 56_386.8),
        arrive("Later", Direction::Up, 57_000.0),
    ];
    let day = schedule::run(&flight(), &late, s).unwrap();
    assert!(
        day.logs.iter().all(|l| l.finished.is_finite()),
        "{:?}",
        day.logs
    );
    assert!(day
        .logs
        .iter()
        .all(|l| l.trail[0].started >= 86_400.0 + open - 1e-3));
}
