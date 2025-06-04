mod common;

use cillworks::cli::{FAILED, FINDINGS, OK};
use common::{file, flight_file, run, water_file};

#[test]
fn a_day_at_the_summit() {
    let path = water_file("summit.toml");
    let r = run(&["summit", &path]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    assert!(
        r.out.starts_with(
            "A day at the summit of Test flight with 50 boats taking 0.60 lockfuls each"
        ),
        "{}",
        r.out
    );
    // 25 boats at each end, 0.6 of a 113 m3 lockful at the near end
    assert!(
        r.out
            .contains("  boats at Lock 1                    1702 m3"),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("  boats at Far top lock              1650 m3"),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("  streams                             259 m3"),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("  leaking past the top locks          864 m3"),
        "{}",
        r.out
    );
    assert!(r.out.contains("The feeders must find "));
    // a summit far busier than the feeder can carry
    let r = run(&["summit", &path, "--boats", "400"]);
    assert_eq!(r.code, FINDINGS);
    assert!(
        r.out
            .contains("! the feeders can bring only 11664 m3 a day"),
        "{}",
        r.out
    );
}

#[test]
fn a_flight_with_no_summit_says_so() {
    let path = flight_file("no-summit.toml");
    let r = run(&["summit", &path]);
    assert_eq!(r.code, FAILED);
    assert!(
        r.err.contains("Test flight has no [summit] in its file"),
        "{}",
        r.err
    );
}

#[test]
fn a_dry_season() {
    let path = water_file("season.toml");
    let mut weather = String::from("day,rain,evaporation,boats\n");
    for d in 1..=90 {
        weather.push_str(&format!("d{d:02},0,4,70\n"));
    }
    let w = file("dry.csv", &weather);
    let r = run(&["season", &path, w.to_str().unwrap()]);
    assert!(
        r.out
            .starts_with("A season of 90 days at the summit of Test flight"),
        "{}",
        r.out
    );
    assert!(r.out.contains("  stored at the start 100%"));
    assert!(r.out.contains("  restricted hours: "), "{}", r.out);
    assert_eq!(r.code, FINDINGS, "{}", r.out);
    assert!(r.out.contains("closed"));
    let daily = run(&["season", &path, w.to_str().unwrap(), "--daily"]);
    let days = daily
        .out
        .lines()
        .filter(|l| l.starts_with('d') && l.as_bytes()[1].is_ascii_digit());
    assert_eq!(days.count(), 90);
}

#[test]
fn a_wet_season() {
    let path = water_file("season-wet.toml");
    let mut weather = String::from("day,rain,evaporation\n");
    for d in 1..=30 {
        weather.push_str(&format!("d{d:02},{},2\n", if d % 2 == 0 { 15 } else { 0 }));
    }
    let w = file("wet.csv", &weather);
    let r = run(&["season", &path, w.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.out);
    assert!(r.out.contains("  no restrictions"));
    let r = run(&["season", &path, "missing.csv"]);
    assert_eq!(r.code, FAILED);
}

#[test]
fn a_season_charted() {
    let path = water_file("season-svg.toml");
    let w = file(
        "season-svg.csv",
        "day,rain,evaporation\nd1,0,3\nd2,0,3\nd3,0,3\n",
    );
    let svg = std::env::temp_dir().join(format!("cillworks-season-{}.svg", std::process::id()));
    let r = run(&[
        "season",
        &path,
        w.to_str().unwrap(),
        "--svg",
        svg.to_str().unwrap(),
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(std::fs::read_to_string(&svg)
        .unwrap()
        .contains("the reservoirs through the season"));
}

#[test]
fn what_the_summit_bears() {
    let path = water_file("yield.toml");
    let mut weather = String::from("day,rain,evaporation,boats\n");
    for d in 1..=60 {
        weather.push_str(&format!(
            "d{d:02},{},4,60\n",
            if d % 10 == 0 { 8 } else { 0 }
        ));
    }
    let w = file("yield.csv", &weather);
    let r = run(&["yield", &path, w.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    assert!(
        r.out
            .starts_with("Through 60 days at Test flight, the summit bears "),
        "{}",
        r.out
    );
    assert!(r.out.contains("boats a day before the first restriction"));
    assert!(
        r.out
            .contains("of storage; the reservoirs hold 460000 m3 usable"),
        "{}",
        r.out
    );
}

#[test]
fn a_season_with_a_stoppage() {
    let path = water_file("season-stoppage.toml");
    let mut weather = String::from("day,rain,evaporation\n");
    for d in 1..=20 {
        weather.push_str(&format!("2025-03-{d:02},2,1\n"));
    }
    let w = file("stoppage.csv", &weather);
    let r = run(&[
        "season",
        &path,
        w.to_str().unwrap(),
        "--stoppage",
        "2025-03-05..2025-03-09",
    ]);
    // a planned stoppage is no finding
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    assert!(
        r.out
            .contains("  stoppage for works: 5 days from 2025-03-05"),
        "{}",
        r.out
    );
    let r = run(&["season", &path, w.to_str().unwrap(), "--stoppage", "March"]);
    assert_eq!(r.code, cillworks::cli::FAILED);
    assert!(r.err.contains("is not a stoppage"), "{}", r.err);
}

#[test]
fn a_season_under_the_canals_own_rules() {
    let text = format!("{}{}", common::FLIGHT, common::WATER).replace(
        "[[reservoir]]",
        "[[summit.restriction]]\nname = \"boaters asked to share\"\nbelow = 0.97\nboats = 1.0\nper_boat = 0.6\n\n[[reservoir]]",
    );
    let path = file("season-rules.toml", &text);
    let mut weather = String::from("day,rain,evaporation\n");
    for d in 1..=15 {
        weather.push_str(&format!("d{d:02},0,4\n"));
    }
    let w = file("season-rules.csv", &weather);
    let r = run(&["season", path.to_str().unwrap(), w.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    assert!(r.out.contains("  boaters asked to share: "), "{}", r.out);
    assert!(!r.out.contains("restricted hours"));
}
