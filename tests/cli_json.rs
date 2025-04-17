mod common;

use cillworks::cli::{FINDINGS, OK};
use common::{flight_file, run};

fn parse(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

#[test]
fn the_flight_as_json() {
    let path = flight_file("json-info.toml");
    let r = run(&["info", &path, "--json"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v = parse(&r.out);
    assert_eq!(v["name"], "Test flight");
    assert!((v["fall_m"].as_f64().unwrap() - 11.0).abs() < 1e-9);
    assert_eq!(v["locks"].as_array().unwrap().len(), 5);
    assert_eq!(v["locks"][2]["side_ponds"], 2);
    assert_eq!(v["locks"][3]["below"], serde_json::Value::Null);
    assert_eq!(v["pounds"][2]["name"], "Short pound");
    assert_eq!(v["staircases"][0][1], "Staircase bottom");
    assert!(r.out.ends_with("}\n"));
}

#[test]
fn a_passage_as_json() {
    let path = flight_file("json-pass.toml");
    let r = run(&[
        "pass",
        &path,
        "--direction",
        "down",
        "--start",
        "full",
        "--json",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v = parse(&r.out);
    assert_eq!(v["direction"], "down");
    assert_eq!(v["turned"], 0);
    assert_eq!(v["pounds"].as_array().unwrap().len(), 5);
    assert!(v["pounds"][0]["lowest_m"].as_f64().unwrap() > 1.0);
    let careless = run(&[
        "pass",
        &path,
        "--direction",
        "down",
        "--start",
        "full",
        "--careless",
        "--json",
    ]);
    assert_eq!(careless.code, FINDINGS);
    assert!(!parse(&careless.out)["warnings"]
        .as_array()
        .unwrap()
        .is_empty());
}

#[test]
fn a_day_as_json() {
    let path = flight_file("json-day.toml");
    let r = run(&["day", &path, "--boats", "12", "--json"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v = parse(&r.out);
    let boats = v["boats"].as_array().unwrap();
    assert_eq!(boats.len(), 12);
    assert!(boats
        .iter()
        .all(|b| b["finished_s"].as_f64().unwrap() > b["arrived_s"].as_f64().unwrap()));
    assert_eq!(v["locks"][0]["name"], "Lock 1");
    assert!(v["from_top_m3"].as_f64().unwrap() > 0.0);
    // the log and the JSON do not go together
    assert_eq!(
        run(&["day", &path, "--json", "--log"]).code,
        cillworks::cli::USAGE
    );
}
