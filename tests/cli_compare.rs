mod common;

use cillworks::cli::{FAILED, OK};
use common::{file, flight_file, run};

#[test]
fn six_ways_to_work_a_day() {
    let text = common::FLIGHT.replace("width = \"7 ft 6 in\"", "width = \"14 ft 3 in\"");
    let path = file("compare.toml", &text);
    let r = run(&[
        "compare",
        path.to_str().unwrap(),
        "--boats",
        "24",
        "--seed",
        "3",
    ]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "24 boats at Test flight, worked six ways");
    let rows: Vec<&&str> = lines
        .iter()
        .filter(|l| l.starts_with("first come") || l.starts_with("ready boat"))
        .collect();
    assert_eq!(rows.len(), 6);
    assert!(lines
        .last()
        .unwrap()
        .starts_with("Least water from the top: "));
    // in broad chambers, sharing takes less water than not
    let water = |name: &str| -> f64 {
        let row = rows.iter().find(|l| l.starts_with(name)).unwrap();
        row.split_whitespace()
            .rev()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap()
    };
    assert!(
        water("first come, sharing") < water("first come, no sharing"),
        "{}",
        r.out
    );
    assert!(
        water("first come, waiting 5 min to share") <= water("first come, sharing") + 1.0,
        "{}",
        r.out
    );
}

#[test]
fn compare_needs_its_boats() {
    let path = flight_file("compare-missing.toml");
    let r = run(&["compare", &path, "--arrivals", "nowhere.csv"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("nowhere.csv"));
}

#[test]
fn compare_takes_the_days_working_too() {
    let path = flight_file("compare-hours.toml");
    let r = run(&[
        "compare",
        &path,
        "--boats",
        "10",
        "--hours",
        "08:00-12:00",
        "--no-make-up",
        "--json",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    // with the flight shut at noon some boats wait for the next morning
    assert!(
        v.as_array()
            .unwrap()
            .iter()
            .all(|w| w["last_s"].as_f64().unwrap() > 86_400.0),
        "{}",
        r.out
    );
    let r = run(&["compare", &path, "--hours", "noon"]);
    assert_eq!(r.code, FAILED);
}
