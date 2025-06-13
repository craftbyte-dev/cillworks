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

#[test]
fn heavy_gates_cut_what_a_flight_passes() {
    let quick = common::file("capacity-quick.toml", common::FLIGHT);
    let slow = common::file(
        "capacity-slow.toml",
        &format!(
            "{}\n[times]\ngates = \"2 min\"\nwalk = \"45 s\"\n",
            common::FLIGHT
        ),
    );
    let last = |path: &std::path::Path| -> f64 {
        let r = run(&["capacity", path.to_str().unwrap(), "--json"]);
        let v: serde_json::Value = serde_json::from_str(&r.out).unwrap();
        v[3]["one_way"].as_f64().unwrap()
    };
    assert!(last(&slow) > last(&quick) + 300.0);
    let r = run(&["day", slow.to_str().unwrap(), "--boats", "6", "--json"]);
    let s: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    let r = run(&["day", quick.to_str().unwrap(), "--boats", "6", "--json"]);
    let q: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    let wait = |v: &serde_json::Value| -> f64 {
        v["boats"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["finished_s"].as_f64().unwrap() - b["arrived_s"].as_f64().unwrap())
            .sum()
    };
    assert!(wait(&s) > wait(&q));
}
