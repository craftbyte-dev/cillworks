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

fn chamber(name: &str) -> Lock {
    Lock::new(Chamber::new(name, 20.0, 4.5, 2.0))
}

/// A three rise staircase between two long pounds.
fn three_rise() -> Flight {
    Flight {
        name: "Three rise".into(),
        top: reach("Top", 30_000.0, 106.0),
        steps: vec![
            Step {
                lock: chamber("Top chamber"),
                below: None,
            },
            Step {
                lock: chamber("Middle chamber"),
                below: None,
            },
            Step {
                lock: chamber("Bottom chamber"),
                below: Some(reach("Bottom", 30_000.0, 100.0)),
            },
        ],
    }
}

fn boat() -> Boat {
    Boat::of_kind("widebeam").unwrap()
}

#[test]
fn down_a_set_staircase() {
    let f = three_rise();
    assert_eq!(f.staircases(), vec![vec![0, 1, 2]]);
    let mut w = Works::new(&f, Level::Empty).unwrap();
    let p = w.pass(&boat(), Direction::Down);
    assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    // the top chamber is filled for her and its lockful goes down the stairs
    let lockful = 20.0 * 4.5 * 2.0;
    assert!((p.from_top - lockful).abs() < 1.0, "{}", p.from_top);
    assert!((p.to_bottom - lockful).abs() < 1.0, "{}", p.to_bottom);
    assert_eq!(p.turned, 1);
    for i in 0..3 {
        assert!(
            (w.level(Body::Chamber(i)) - (w.top(i) - 2.0)).abs() < 0.01,
            "{i}"
        );
    }
}

#[test]
fn down_a_full_staircase_carelessly_floods() {
    let f = three_rise();
    let mut careless = Works::new(&f, Level::Full).unwrap();
    let p = careless.pass_with(&boat(), Direction::Down, false);
    assert!(!p.warnings.is_empty());
    assert!(
        p.warnings[0].starts_with("water went 1."),
        "{:?}",
        p.warnings
    );
    assert!(p.warnings[0].ends_with("over the side of Middle chamber"));
    // set first, the lower chambers are emptied and nothing goes over
    let mut careful = Works::new(&f, Level::Full).unwrap();
    let p = careful.pass_with(&boat(), Direction::Down, true);
    assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    // emptying them sent two lockfuls down, and her own a third
    let lockful = 20.0 * 4.5 * 2.0;
    assert!((p.to_bottom - 3.0 * lockful).abs() < 1.0, "{}", p.to_bottom);
}

#[test]
fn up_a_staircase() {
    let f = three_rise();
    let mut w = Works::new(&f, Level::Empty).unwrap();
    let p = w.pass(&boat(), Direction::Up);
    assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    // two lockfuls to fill the upper chambers before she starts, and the top's own
    let lockful = 20.0 * 4.5 * 2.0;
    assert!((p.from_top - 3.0 * lockful).abs() < 1.0, "{}", p.from_top);
    // she leaves the staircase full behind her, with the top chamber level with the top
    assert!((w.level(Body::Chamber(0)) - 106.0).abs() < 0.01);
    // and the next boat up must empty it all again
    let again = w.pass(&boat(), Direction::Up);
    assert!(again.from_top > 2.5 * lockful);
    // while a boat down after her finds it nearly right
    let mut w = Works::new(&f, Level::Empty).unwrap();
    w.pass(&boat(), Direction::Up);
    let down = w.pass(&boat(), Direction::Down);
    assert!(down.warnings.is_empty());
    assert!(down.from_top.abs() < 1.0, "{}", down.from_top);
}
