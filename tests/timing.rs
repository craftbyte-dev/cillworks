use cillworks::chamber::Chamber;
use cillworks::flight::Lock;
use cillworks::passage::Direction;
use cillworks::timing::{self, Times};

fn narrow() -> Lock {
    Lock::new(Chamber::new("Narrow", 21.95, 2.29, 2.1))
}

#[test]
fn the_default_paddles_fill_in_about_five_minutes() {
    let lock = narrow();
    assert_eq!(lock.top_paddles.len(), 2);
    assert_eq!(lock.bottom_paddles[1].name, "bottom right");
    let (fill, empty) = timing::levelling(&lock, &Times::default()).unwrap();
    assert!(fill > 200.0 && fill < 400.0, "{fill}");
    // the ends are alike, so filling and emptying take as long
    assert!((fill - empty).abs() < 1.0, "{fill} {empty}");
    // a deep lock with the same paddles takes longer
    let deep = Lock {
        chamber: Chamber::new("Deep", 21.95, 2.29, 4.0),
        ..narrow()
    };
    assert!(timing::levelling(&deep, &Times::default()).unwrap().0 > fill);
}

#[test]
fn a_passage_set_for_her() {
    let t = Times::default();
    let s = timing::stages(Direction::Up, false, 300.0, 280.0, &t);
    assert_eq!(s.len(), 8);
    assert_eq!(s[0].job, "open the gates");
    assert_eq!(s[4].job, "level the chamber");
    // going up she waits for the fill
    assert_eq!(s[4].seconds, 300.0);
    assert!((timing::total(&s) - (4.0 * 40.0 + 90.0 + 60.0 + 20.0 + 300.0)).abs() < 1e-9);
    // the next boat may come in while the gates shut behind her
    assert!((timing::total(&s) - timing::occupied(&s) - 40.0).abs() < 1e-9);
    let down = timing::stages(Direction::Down, false, 300.0, 280.0, &t);
    assert_eq!(down[4].seconds, 280.0);
}

#[test]
fn a_lock_against_her_costs_a_levelling_and_more() {
    let t = Times::default();
    let ready = timing::stages(Direction::Down, false, 300.0, 280.0, &t);
    let against = timing::stages(Direction::Down, true, 300.0, 280.0, &t);
    assert_eq!(against.len(), 12);
    assert_eq!(against[2].job, "turn the lock round");
    // turning it for a boat going down means filling it first
    assert_eq!(against[2].seconds, 300.0);
    let extra = timing::total(&against) - timing::total(&ready);
    assert!((extra - (40.0 + 20.0 + 300.0 + 20.0)).abs() < 1e-9);
    assert_eq!(timing::occupied(&[]), 0.0);
}
