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

#[test]
fn the_water_as_json_and_csv() {
    let path = common::water_file("json-water.toml");
    let r = run(&["summit", &path, "--json"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v = parse(&r.out);
    assert_eq!(v["lockage_m3"][1][0], "Far top lock");
    assert!(v["wanted_m3"].as_f64().unwrap() > 0.0);
    let mut weather = String::from("day,rain,evaporation\n");
    for d in 1..=5 {
        weather.push_str(&format!("2025-07-0{d},0,3\n"));
    }
    let w = common::file("json-weather.csv", &weather);
    let r = run(&["season", &path, w.to_str().unwrap(), "--json"]);
    let days = parse(&r.out);
    assert_eq!(days.as_array().unwrap().len(), 5);
    assert_eq!(days[0]["restriction"], serde_json::Value::Null);
    let r = run(&["season", &path, w.to_str().unwrap(), "--csv"]);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "day,stored,restriction,boats,wanted_m3,delivered_m3,summit_down_m"
    );
    assert_eq!(lines.len(), 6);
    assert!(
        lines[1].starts_with("2025-07-01,1.0000,,50.0,"),
        "{}",
        lines[1]
    );
}

#[test]
fn a_day_as_csv_and_leaks_as_json() {
    let path = flight_file("csv-day.toml");
    let r = run(&["day", &path, "--boats", "6", "--csv"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "boat,direction,arrived,cleared,waited_s,shared");
    assert_eq!(lines.len(), 7);
    assert!(lines[1].starts_with("Boat "));
    let log = common::file(
        "json-leaks.csv",
        "time,pound,level\n2025-05-05 22:00,Pound 1,1.22 m\n2025-05-06 06:00,Pound 1,1.10 m\n",
    );
    let r = run(&["leaks", &path, log.to_str().unwrap(), "--json"]);
    assert_eq!(r.code, FINDINGS, "{}", r.out);
    let v = parse(&r.out);
    assert_eq!(v[1]["locks"], "Lock 2");
    assert!((v[1]["fall_m_per_hour"].as_f64().unwrap() - 0.015).abs() < 1e-9);
    assert_eq!(cillworks::report::csv_cell("a, \"b\""), "\"a, \"\"b\"\"\"");
}

#[test]
fn drawing_the_flight() {
    let path = flight_file("draw.toml");
    let r = run(&["draw", &path]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.starts_with("<svg "));
    let file = std::env::temp_dir().join(format!("cillworks-draw-{}.svg", std::process::id()));
    let r = run(&["draw", &path, "--output", file.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.starts_with("wrote "));
    assert!(std::fs::read_to_string(&file)
        .unwrap()
        .contains(">Short pound</text>"));
    let r = run(&["draw", &path, "--output", "/no/such/dir/x.svg"]);
    assert_eq!(r.code, cillworks::cli::FAILED);
    assert!(r.err.contains("writing: /no/such/dir/x.svg"), "{}", r.err);
}

#[test]
fn compare_soundings_and_a_fill_as_data() {
    let path = flight_file("data-more.toml");
    let r = run(&["compare", &path, "--boats", "8", "--json"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v = parse(&r.out);
    assert_eq!(v.as_array().unwrap().len(), 6);
    assert_eq!(v[0]["way"], "first come, no sharing");
    let survey = common::file(
        "data-survey.csv",
        "pound,chainage,depth\nShort pound,10 m,0.9 m\n",
    );
    let r = run(&["soundings", &path, survey.to_str().unwrap(), "--json"]);
    assert_eq!(r.code, FINDINGS);
    let v = parse(&r.out);
    assert_eq!(v[0]["pound"], "Short pound");
    assert_eq!(v[0]["from_m"], 10.0);
    let r = run(&["fill", &path, "--lock", "Lock 2", "--csv"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "t_s,level_m,flow_m3_per_s");
    assert!(lines[1].starts_with("0.0,0.0000,"), "{}", lines[1]);
    assert!(lines.len() > 400);
}

#[test]
fn capacity_boats_and_demand_as_json() {
    let path = flight_file("json-capacity.toml");
    let r = run(&["capacity", &path, "--json"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v = parse(&r.out);
    assert_eq!(v.as_array().unwrap().len(), 4);
    assert!(v[3]["one_way"].as_f64().unwrap() > v[3]["turns"].as_f64().unwrap());
    let r = run(&["boats", &path, "--json"]);
    assert_eq!(r.code, FINDINGS);
    let v = parse(&r.out);
    let wide = v
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["kind"] == "widebeam")
        .unwrap();
    assert_eq!(wide["stopped_going_up"], "Lock 1");
    assert_eq!(
        parse(&run(&["boats", "--json"]).out)[0]["stopped_going_up"],
        serde_json::Value::Null
    );
    let water = common::water_file("json-demand.toml");
    let months = common::file("json-months.csv", "month,boats\nJul,2000\n");
    let r = run(&["demand", &water, months.to_str().unwrap(), "--json"]);
    let v = parse(&r.out);
    assert_eq!(v.as_array().unwrap().len(), 12);
    assert_eq!(v[6]["month"], "Jul");
    assert!(v[6]["lockage"].as_f64().unwrap() > 0.0);
}
