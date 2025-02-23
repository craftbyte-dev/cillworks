use cillworks::chamber::Chamber;
use cillworks::passage::{pass, run, Direction, Leave, Level};

const UP: Direction = Direction::Up;
const DOWN: Direction = Direction::Down;

fn lock() -> Chamber {
    // 20 m by 2 m rising 2.5 m: a lockful of 100 m3
    Chamber::new("Test", 20.0, 2.0, 2.5)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn the_four_passages() {
    let c = lock();
    let d = 20.0;
    // up, ready: a lockful and the boat's own volume from above, her volume below
    let x = pass(&c, UP, Level::Empty, d, Leave::AsFound);
    assert!(close(x.upper, -120.0) && close(x.lower, 20.0) && !x.turned);
    assert_eq!(x.after, Level::Full);
    // up, against her: the same and a lockful wasted below first
    let x = pass(&c, UP, Level::Full, d, Leave::AsFound);
    assert!(close(x.upper, -120.0) && close(x.lower, 120.0) && x.turned);
    // down, ready: her volume back above, a lockful less her volume below
    let x = pass(&c, DOWN, Level::Full, d, Leave::AsFound);
    assert!(close(x.upper, 20.0) && close(x.lower, 80.0) && !x.turned);
    assert_eq!(x.after, Level::Empty);
    // down, against her: a lockful from above to fill it first
    let x = pass(&c, DOWN, Level::Empty, d, Leave::AsFound);
    assert!(close(x.upper, -80.0) && close(x.lower, 80.0) && x.turned);
}

#[test]
fn water_is_neither_made_nor_lost() {
    let c = lock();
    for dir in [UP, DOWN] {
        for found in [Level::Full, Level::Empty] {
            for leave in [Leave::AsFound, Leave::Empty, Leave::Full] {
                let x = pass(&c, dir, found, 13.0, leave);
                let chamber_gain = match (found, x.after) {
                    (Level::Empty, Level::Full) => c.lockful(),
                    (Level::Full, Level::Empty) => -c.lockful(),
                    _ => 0.0,
                };
                assert!(
                    close(x.upper + x.lower + chamber_gain, 0.0),
                    "{dir:?} {found:?} {leave:?}: {x:?}"
                );
            }
        }
    }
}

#[test]
fn boats_taking_turns_share_a_lockful() {
    let c = lock();
    let turns: Vec<_> = (0..10)
        .map(|i| (if i % 2 == 0 { UP } else { DOWN }, 20.0))
        .collect();
    let (t, after) = run(&c, Level::Empty, &turns, Leave::AsFound);
    assert_eq!(t.boats, 10);
    assert_eq!(t.turned, 0);
    // five ups take 120 each and five downs give 20 back: five lockfuls for ten boats
    assert!(close(t.from_upper, 500.0), "{}", t.from_upper);
    assert!(close(t.per_boat(&c), 0.5));
    assert_eq!(after, Level::Empty);

    // the same ten all going up take a lockful each and turn the lock every time
    let ups = vec![(UP, 20.0); 10];
    let (t, _) = run(&c, Level::Empty, &ups, Leave::AsFound);
    assert_eq!(t.turned, 9);
    assert!(close(t.from_upper, 1200.0));
    assert!(t.per_boat(&c) > 1.0);
}

#[test]
fn leaving_the_lock_empty_wastes_the_down_boats_turn() {
    let c = lock();
    let turns: Vec<_> = (0..4)
        .map(|i| (if i % 2 == 0 { DOWN } else { UP }, 0.0))
        .collect();
    let (polite, _) = run(&c, Level::Full, &turns, Leave::AsFound);
    let (emptied, after) = run(&c, Level::Full, &turns, Leave::Empty);
    assert_eq!(after, Level::Empty);
    assert!(close(polite.from_upper, 200.0));
    // each down boat now finds the chamber empty and must fill it
    assert!(close(emptied.from_upper, 300.0), "{}", emptied.from_upper);
    assert_eq!(emptied.turned, 1);
    assert_eq!(run(&c, Level::Empty, &[], Leave::Full).0.per_boat(&c), 0.0);
}
