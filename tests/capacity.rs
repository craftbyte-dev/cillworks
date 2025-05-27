mod common;

use cillworks::capacity;
use cillworks::cli::OK;
use cillworks::spec;
use cillworks::timing::Times;
use common::{flight_file, run};

#[test]
fn the_staircase_sets_the_pace() {
    let f = spec::parse(common::FLIGHT).unwrap();
    let places = capacity::places(&f, &Times::default()).unwrap();
    // three single locks and the staircase taken whole
    assert_eq!(places.len(), 4);
    assert_eq!(places[3].name, "Staircase top staircase of 2");
    let b = capacity::bottleneck(&places).unwrap();
    assert_eq!(b.name, places[3].name);
    for p in &places {
        // turning a lock for every boat costs a levelling and more
        assert!(p.one_way > p.turns);
        assert!((p.alternating() - 3600.0 / p.turns).abs() < 1e-9);
    }
    // the staircase holds a boat twice as long as a single lock
    assert!((places[3].turns - 2.0 * places[0].turns).abs() < 1.0);
    let (turns, one_way) = capacity::per_day(&places, 12.0);
    assert!(turns > one_way && one_way > 10.0, "{turns} {one_way}");
    assert_eq!(capacity::per_day(&[], 12.0), (0.0, 0.0));
}

#[test]
fn the_capacity_command() {
    let path = flight_file("capacity.toml");
    let r = run(&["capacity", &path, "--hours", "10"]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out.starts_with("Test flight over a 10 hour day\n"),
        "{}",
        r.out
    );
    assert!(r.out.contains("Staircase top staircase of 2"));
    let last = r.out.lines().last().unwrap();
    assert!(
        last.starts_with("Staircase top staircase of 2 sets the pace: "),
        "{last}"
    );
    assert!(last.ends_with(" all one way"));
}
