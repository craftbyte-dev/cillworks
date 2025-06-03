use cillworks::boat::Boat;
use cillworks::chamber::Chamber;
use cillworks::flight::{Flight, Lock, Reach, Step};
use cillworks::passage::{Direction, Level};
use cillworks::pound::Pound;
use cillworks::working::{Body, Works};

fn reach(name: &str, length: f64, level: f64) -> Reach {
    Reach {
        pound: Pound::new(name, length, 5.0, 1.2),
        level,
    }
}

fn step(name: &str, rise: f64, below: Option<Reach>) -> Step {
    Step {
        lock: Lock::new(Chamber::new(name, 22.0, 2.3, rise)),
        below,
    }
}

/// Three narrow locks with long pounds between: nothing much moves the levels.
fn long_flight() -> Flight {
    Flight {
        name: "Long".into(),
        top: reach("Summit", 50_000.0, 100.0),
        steps: vec![
            step("Lock 1", 2.0, Some(reach("Pound 1", 20_000.0, 98.0))),
            step("Lock 2", 2.0, Some(reach("Pound 2", 20_000.0, 96.0))),
            step("Lock 3", 2.0, Some(reach("Bottom", 50_000.0, 94.0))),
        ],
    }
}

fn boat() -> Boat {
    Boat::of_kind("narrowboat").unwrap()
}

#[test]
fn a_boat_down_a_flight_set_for_her_takes_nothing_from_the_top() {
    let mut w = Works::new(&long_flight(), Level::Full).unwrap();
    let p = w.pass(&boat(), Direction::Down);
    assert_eq!(p.turned, 0);
    assert!(p.from_top.abs() < 0.5, "{}", p.from_top);
    // each lock passed its lockful down, and the two between ran over the bywashes, so
    // the bottom has all three
    let lockful = 22.0 * 2.3 * 2.0;
    assert!(
        (p.to_bottom - 3.0 * lockful).abs() < 1.0,
        "{} {lockful}",
        p.to_bottom
    );
    // the second pound passes on the first's surplus with its own
    assert!((p.spilt[1] - lockful).abs() < 1.0, "{:?}", p.spilt);
    assert!((p.spilt[2] - 2.0 * lockful).abs() < 1.0, "{:?}", p.spilt);
    assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    // and the chambers are left empty behind her, within what the bywash took off the
    // pound below after she left
    for i in 0..3 {
        assert!((w.level(Body::Chamber(i)) - w.level(w.below(i))).abs() < 0.01);
    }
}

#[test]
fn coming_up_against_the_flight_takes_a_lockful_from_the_top() {
    let mut w = Works::new(&long_flight(), Level::Full).unwrap();
    let p = w.pass(&boat(), Direction::Up);
    assert_eq!(p.turned, 3);
    let lockful = 22.0 * 2.3 * 2.0;
    assert!((p.from_top - lockful).abs() < 1.0, "{}", p.from_top);
    // the bottom took a lockful from each chamber she emptied to come in
    assert!((p.to_bottom - lockful).abs() < 1.0, "{}", p.to_bottom);
    // a down boat after her finds the flight set and takes nothing more
    let p2 = w.pass(&boat(), Direction::Down);
    assert_eq!(p2.turned, 0);
    assert!(p2.from_top.abs() < 0.5);
}

#[test]
fn a_short_pound_falls_and_spills() {
    let mut f = long_flight();
    f.steps[0].below = Some(reach("Short", 25.0, 98.0));
    // coming up, the chamber below the short pound fills from it
    // the pound and the chamber meet some 0.4 m down: enough for a narrowboat, not for
    // a laden boat drawing 0.8 m
    let laden = Boat::new("Laden", 21.0, 2.1, 0.8, 0.85);
    let mut w = Works::new(&f, Level::Empty).unwrap();
    let p = w.pass(&boat(), Direction::Up);
    let short = 1;
    assert!(
        p.lowest[short] < 0.85 && p.lowest[short] > 0.75,
        "{:?}",
        p.lowest
    );
    assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    let mut w = Works::new(&f, Level::Empty).unwrap();
    let p = w.pass(&laden, Direction::Up);
    assert_eq!(p.warnings.len(), 1, "{:?}", p.warnings);
    assert!(
        p.warnings.iter().any(|m| m.starts_with("Short fell to")),
        "{:?}",
        p.warnings
    );
    // going down, the chamber above empties into it and the bywash takes the surplus
    let mut w = Works::new(&f, Level::Full).unwrap();
    let p = w.pass(&boat(), Direction::Down);
    assert!(p.spilt[short] > 0.0, "{:?}", p.spilt);
    assert!(w.depth(short) <= 1.2 + 1e-6);
}

#[test]
fn equalising_keeps_the_content() {
    let mut w = Works::new(&long_flight(), Level::Empty).unwrap();
    let a = Body::Chamber(1);
    let b = Body::Reach(1);
    let total = w.content(a) + w.content(b);
    let moved = w.equalise(a, b);
    assert!(
        moved < 0.0,
        "the chamber took water from the pound above: {moved}"
    );
    assert!((w.content(a) + w.content(b) - total).abs() < 1e-6);
    assert!((w.level(a) - w.level(b)).abs() < 1e-6);
    assert_eq!(w.above(0), Body::Reach(0));
    assert_eq!(w.below(2), Body::Reach(3));
}

#[test]
fn one_lock_at_a_time() {
    let mut w = Works::new(&long_flight(), Level::Full).unwrap();
    // a full chamber stands against a boat coming up and ready for one going down
    assert!(w.against(2, Direction::Up));
    assert!(!w.against(2, Direction::Down));
    assert_eq!(w.sides(1, Direction::Up), (Body::Reach(2), Body::Reach(1)));
    let mut warnings = Vec::new();
    assert!(w.work(2, Direction::Up, true, &mut warnings));
    // she leaves it full, ready for a boat down and against one up
    assert!(!w.against(2, Direction::Down));
    assert!(w.against(2, Direction::Up));
    assert!(!w.work(2, Direction::Down, true, &mut warnings));
    assert!(warnings.is_empty());
    assert_eq!(w.depths().len(), 4);
}

#[test]
fn a_bank_overtopped_is_reported() {
    let mut f = long_flight();
    let mut tiny = reach("Tiny", 12.0, 98.0);
    tiny.pound.weir = None;
    tiny.pound.bank = 1.3;
    f.steps[0].below = Some(tiny);
    let mut w = Works::new(&f, Level::Full).unwrap();
    let p = w.pass(&boat(), Direction::Down);
    assert!(
        p.warnings
            .iter()
            .any(|m| m == "Tiny rose over the bank at Lock 1"),
        "{:?}",
        p.warnings
    );
}

#[test]
fn running_water_down_to_a_short_pound() {
    let mut f = long_flight();
    f.steps[0].below = Some(reach("Short", 25.0, 98.0));
    let mut w = Works::new(&f, Level::Empty).unwrap();
    w.pass(&boat(), Direction::Up);
    let low = w.depth(1);
    assert!(low < 1.0, "{low}");
    let top = w.content(Body::Reach(0));
    // within the margin nothing is done
    assert_eq!(w.make_up(0.5), 0.0);
    let given = w.make_up(0.1);
    assert!(given > 0.0);
    assert!((w.depth(1) - 1.2).abs() < 1e-6);
    assert!((top - w.content(Body::Reach(0)) - given).abs() < 1e-6);
    // the long pounds were never short
    assert!((w.depth(2) - 1.2).abs() < 0.01);
}

#[test]
fn side_ponds_save_water_in_a_flight() {
    let mut f = long_flight();
    let ponds = cillworks::sidepond::ideal(&f.steps[0].lock.chamber, 2);
    let plain = f.clone();
    f.steps[0].lock.ponds = ponds;
    let drawn = |flight: &cillworks::flight::Flight| {
        let mut w = Works::new(flight, Level::Empty).unwrap();
        // settle the ponds, then count what ten boats all going up draw from the top
        for _ in 0..4 {
            w.pass(&boat(), Direction::Up);
        }
        (0..10)
            .map(|_| w.pass(&boat(), Direction::Up).from_top)
            .sum::<f64>()
    };
    let with = drawn(&f);
    let without = drawn(&plain);
    // two ponds save half of each fill
    let ratio = with / without;
    assert!((ratio - 0.5).abs() < 0.03, "{with} {without} {ratio}");
    let w = Works::new(&f, Level::Empty).unwrap();
    assert_eq!(w.pond_levels(0).len(), 2);
    assert!(w.pond_levels(1).is_empty());
}

#[test]
fn leaking_gates_pass_water_down() {
    let mut f = long_flight();
    f.steps[0].lock.leak = cillworks::losses::Leak {
        flow: 0.02,
        head: 2.0,
    };
    let mut w = Works::new(&f, Level::Empty).unwrap();
    let top = w.content(Body::Reach(0));
    let went = w.leak(3600.0);
    assert!((went[0] - 72.0).abs() < 0.5, "{went:?}");
    assert_eq!(went[1], 0.0);
    assert!((top - w.content(Body::Reach(0)) - went[0]).abs() < 1e-9);
    assert!(w.leak(0.0).iter().all(|&v| v == 0.0));
}

#[test]
fn the_model_keeps_its_own_copy_of_the_flight() {
    let mut f = long_flight();
    let mut w = Works::new(&f, Level::Full).unwrap();
    // every pound starts at its own top water level, whatever its bed
    for (r, d) in w.depths().iter().enumerate() {
        assert!((d - f.reaches()[r].pound.depth).abs() < 1e-9, "{r}");
    }
    // changing the flight afterwards changes nothing in the model
    f.steps[0].below.as_mut().unwrap().pound.length = 10.0;
    let p = w.pass(&boat(), Direction::Down);
    assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    assert_eq!(w.below(0), Body::Reach(1));
    assert_eq!(w.above(1), Body::Reach(1));
    assert_eq!(w.below(2), Body::Reach(3));
}
