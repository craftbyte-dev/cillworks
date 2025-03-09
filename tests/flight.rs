use cillworks::chamber::Chamber;
use cillworks::flight::{Flight, Lock, Reach, Step};
use cillworks::pound::Pound;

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

/// Four locks: two singles, then a staircase pair, falling 9.6 m.
fn flight() -> Flight {
    Flight {
        name: "Test flight".into(),
        top: reach("Summit", 4000.0, 100.0),
        steps: vec![
            step("Lock 1", 2.4, Some(reach("Pound 1", 120.0, 97.6))),
            step("Lock 2", 2.4, Some(reach("Pound 2", 80.0, 95.2))),
            step("Lock 3", 2.4, None),
            step("Lock 4", 2.4, Some(reach("Bottom", 6000.0, 90.4))),
        ],
    }
}

#[test]
fn a_flight_that_can_be_worked() {
    let f = flight();
    f.check().unwrap();
    assert_eq!(f.locks().count(), 4);
    assert_eq!(f.reaches().len(), 4);
    assert_eq!(f.reaches()[3].pound.name, "Bottom");
    assert!((f.fall() - 9.6).abs() < 1e-12);
    let one = 22.0 * 2.3 * 2.4;
    assert!((f.lockfuls() - 4.0 * one).abs() < 1e-9);
    assert!((f.largest_lockful() - one).abs() < 1e-12);
    assert_eq!(f.staircases(), vec![vec![2, 3]]);
    assert_eq!(f.locks().nth(2).unwrap().name(), "Lock 3");
}

#[test]
fn chainage_counts_chambers_and_pounds() {
    let c = flight().chainage();
    assert_eq!(c[0], 0.0);
    assert!((c[1] - 142.0).abs() < 1e-12);
    assert!((c[2] - 244.0).abs() < 1e-12);
    // the staircase's second chamber follows straight on
    assert!((c[3] - 266.0).abs() < 1e-12);
}

#[test]
fn rises_must_meet_the_levels() {
    let mut f = flight();
    f.steps[1].lock.chamber.rise = 2.0;
    let err = f.check().unwrap_err().to_string();
    assert_eq!(
        err,
        "flight Test flight: Lock 2 rise 2.00 m between pounds 2.40 m apart"
    );
    // within the slack is fine
    f.steps[1].lock.chamber.rise = 2.43;
    f.check().unwrap();
    // a staircase's chambers are counted together
    let mut f = flight();
    f.steps[2].lock.chamber.rise = 3.0;
    let err = f.check().unwrap_err().to_string();
    assert!(err.contains("Lock 3, Lock 4 rise 5.40 m"), "{err}");
}

#[test]
fn flights_that_cannot_be_worked() {
    let mut f = flight();
    f.steps.clear();
    assert!(f.check().unwrap_err().to_string().contains("no locks"));
    let mut f = flight();
    f.steps[3].below = None;
    assert!(f
        .check()
        .unwrap_err()
        .to_string()
        .contains("no pound below"));
    let mut f = flight();
    f.steps[0].lock.chamber.width = 0.0;
    assert!(f
        .check()
        .unwrap_err()
        .to_string()
        .starts_with("chamber Lock 1"));
    let mut f = flight();
    f.steps[0].below.as_mut().unwrap().pound.length = -3.0;
    assert!(f
        .check()
        .unwrap_err()
        .to_string()
        .starts_with("pound Pound 1"));
}
