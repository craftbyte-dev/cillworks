//! Every example file read and every command run on it, from the repository root, with
//! the exit code each should give.

mod common;

use cillworks::cli::{FINDINGS, OK};
use common::run;

fn ex(name: &str) -> String {
    format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn every_example_flight_reads() {
    for name in ["hollins-edge.toml", "marrowby-rise.toml"] {
        let f = cillworks::spec::load_file(std::path::Path::new(&ex(name))).unwrap();
        assert!(f.flight.steps.len() >= 6, "{name}");
    }
    let hollins =
        cillworks::spec::load_file(std::path::Path::new(&ex("hollins-edge.toml"))).unwrap();
    assert_eq!(hollins.flight.staircases().len(), 1);
    assert_eq!(hollins.water.unwrap().reservoirs.len(), 1);
}

#[test]
fn the_commands_on_the_examples() {
    let hollins = ex("hollins-edge.toml");
    let marrowby = ex("marrowby-rise.toml");
    let cases: Vec<(Vec<String>, i32)> = vec![
        (vec!["info".into(), hollins.clone()], OK),
        (vec!["check".into(), hollins.clone()], FINDINGS),
        (
            vec![
                "pass".into(),
                marrowby.clone(),
                "--direction".into(),
                "up".into(),
                "--boat".into(),
                "widebeam".into(),
            ],
            OK,
        ),
        (
            vec![
                "pass".into(),
                hollins.clone(),
                "--direction".into(),
                "down".into(),
                "--start".into(),
                "full".into(),
            ],
            OK,
        ),
        (vec!["summit".into(), hollins.clone()], OK),
        (
            vec!["season".into(), hollins.clone(), ex("july-weather.csv")],
            OK,
        ),
        (
            vec!["leaks".into(), hollins.clone(), ex("night-levels.csv")],
            FINDINGS,
        ),
        (
            vec![
                "soundings".into(),
                hollins.clone(),
                ex("dredging-survey.csv"),
            ],
            FINDINGS,
        ),
        (
            vec![
                "report".into(),
                marrowby.clone(),
                "--boats".into(),
                "12".into(),
            ],
            OK,
        ),
        (
            vec![
                "fill".into(),
                marrowby.clone(),
                "--lock".into(),
                "Rise 3".into(),
            ],
            OK,
        ),
    ];
    for (args, want) in cases {
        let argv: Vec<&str> = args.iter().map(String::as_str).collect();
        let r = run(&argv);
        assert_eq!(r.code, want, "{argv:?}\n{}{}", r.out, r.err);
    }
}

#[test]
fn a_june_saturday_at_hollins_edge() {
    let r = run(&[
        "day",
        &ex("hollins-edge.toml"),
        "--arrivals",
        &ex("june-saturday.csv"),
        "--hours",
        "08:00-19:00",
    ]);
    // the 72 ft working boat cannot come down past the cill
    assert_eq!(r.code, FINDINGS, "{}", r.out);
    assert!(
        r.out.contains("A day at Hollins Edge flight: 15 boats"),
        "{}",
        r.out
    );
    assert!(r.out.contains("! turned away: Ganger is 21.95 m long"));
}

#[test]
fn marrowbys_side_ponds_save_half_its_water() {
    let r = run(&["day", &ex("marrowby-rise.toml"), "--boats", "30", "--json"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let v: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    let ponds = v["from_top_m3"].as_f64().unwrap();
    let text = std::fs::read_to_string(ex("marrowby-rise.toml"))
        .unwrap()
        .replace("ponds = 2\n", "");
    let path = common::file("marrowby-no-ponds.toml", &text);
    let r = run(&["day", path.to_str().unwrap(), "--boats", "30", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    let plain = v["from_top_m3"].as_f64().unwrap();
    assert!(ponds < 0.75 * plain, "{ponds} {plain}");
}

#[test]
fn the_newer_commands_on_the_examples() {
    let hollins = ex("hollins-edge.toml");
    let marrowby = ex("marrowby-rise.toml");
    let cases: Vec<(Vec<String>, i32)> = vec![
        (vec!["capacity".into(), hollins.clone()], OK),
        (
            vec![
                "capacity".into(),
                marrowby.clone(),
                "--hours".into(),
                "10".into(),
            ],
            OK,
        ),
        (
            vec!["demand".into(), hollins.clone(), ex("hollins-months.csv")],
            OK,
        ),
        (
            vec!["yield".into(), hollins.clone(), ex("july-weather.csv")],
            OK,
        ),
        (vec!["boats".into(), hollins.clone()], FINDINGS),
        (
            vec![
                "compare".into(),
                marrowby.clone(),
                "--boats".into(),
                "16".into(),
            ],
            OK,
        ),
        (
            vec!["info".into(), hollins.clone(), "--imperial".into()],
            OK,
        ),
    ];
    for (args, want) in cases {
        let argv: Vec<&str> = args.iter().map(String::as_str).collect();
        let r = run(&argv);
        assert_eq!(r.code, want, "{argv:?}\n{}{}", r.out, r.err);
    }
}

#[test]
fn hollins_edge_keeps_its_own_times_and_its_year() {
    let r = run(&["info", &ex("hollins-edge.toml")]);
    assert!(r.out.contains("Here gates swing in 50 s"), "{}", r.out);
    let r = run(&[
        "demand",
        &ex("hollins-edge.toml"),
        &ex("hollins-months.csv"),
    ]);
    // August is the busiest month on the summit
    assert!(
        r.out.contains("The feeders work hardest in Aug"),
        "{}",
        r.out
    );
    let year = r.out.lines().find(|l| l.starts_with("year ")).unwrap();
    assert!(year.contains(" 11168 "), "{year}");
    let r = run(&["capacity", &ex("hollins-edge.toml")]);
    // the staircase at the foot sets the pace
    assert!(
        r.out
            .lines()
            .last()
            .unwrap()
            .starts_with("Staircase top staircase of 2 sets the pace"),
        "{}",
        r.out
    );
}

#[test]
fn marrowbys_report_in_full() {
    let r = run(&["report", &ex("marrowby-rise.toml"), "--boats", "20"]);
    assert_eq!(r.code, OK, "{}", r.err);
    for heading in [
        "## Locks",
        "## Pounds",
        "## Worth looking at",
        "## Capacity",
        "## Boats",
        "## A summer day of 20 boats",
    ] {
        assert!(r.out.contains(heading), "{heading}");
    }
    // a broad flight takes a widebeam both ways
    assert!(r.out.contains("| widebeam | yes | yes |"), "{}", r.out);
}
