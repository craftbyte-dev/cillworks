mod common;

use cillworks::cli::{FAILED, FINDINGS, OK};
use common::{file, flight_file, run};

#[test]
fn a_made_up_summer_day() {
    let path = flight_file("day.toml");
    let r = run(&["day", &path, "--boats", "30", "--seed", "4"]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert!(
        lines[0].starts_with("A day at Test flight: 30 boats, the last clear at "),
        "{}",
        lines[0]
    );
    assert!(lines[1].starts_with("  waiting "));
    assert!(lines[4].starts_with("  from the top "), "{}", lines[4]);
    assert!(lines[4].ends_with("lockfuls a boat"));
    assert!(
        r.out.contains("lock                worked  turned"),
        "{}",
        r.out
    );
    // every boat works every lock unless she shares
    let worked: Vec<usize> = lines
        .iter()
        .filter(|l| l.starts_with("Lock ") || l.starts_with("Staircase "))
        .map(|l| l.split_whitespace().rev().nth(1).unwrap().parse().unwrap())
        .collect();
    assert_eq!(worked.len(), 5);
    assert!(worked.iter().all(|&w| (15..=30).contains(&w)), "{worked:?}");
    // lock 1 leaks 6 l/s all day
    let leaked = lines.iter().find(|l| l.starts_with("  leaked ")).unwrap();
    assert!(leaked.ends_with("m3 past the gates"), "{leaked}");
    // the short pound needed water run down to it
    assert!(r.out.contains("  run down "), "{}", r.out);
    let left = run(&["day", &path, "--boats", "30", "--seed", "4", "--no-make-up"]);
    assert!(!left.out.contains("run down"));
    let short = |out: &str| -> f64 {
        let line = out.lines().find(|l| l.starts_with("Short pound")).unwrap();
        line.split_whitespace().nth(2).unwrap().parse().unwrap()
    };
    assert!(short(&r.out) > short(&left.out), "{} {}", r.out, left.out);
}

#[test]
fn a_logged_day_from_a_file() {
    let path = flight_file("day-log.toml");
    let arrivals = file(
        "arrivals.csv",
        "time,name,boat,direction\n08:00,Ada,narrowboat,down\n08:05,Bea,narrowboat,up\n08:20,Cal,short narrowboat,down\n",
    );
    let r = run(&[
        "day",
        &path,
        "--arrivals",
        arrivals.to_str().unwrap(),
        "--log",
        "--policy",
        "ready",
        "--start",
        "full",
    ]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    assert!(r.out.contains("A day at Test flight: 3 boats"));
    assert!(
        r.out
            .contains("boat                 way   came  cleared         waited"),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("Ada                 down  08:00 "),
        "{}",
        r.out
    );
    assert!(
        r.out.contains("Bea                   up  08:05 "),
        "{}",
        r.out
    );
}

#[test]
fn a_widebeam_is_turned_away() {
    let path = flight_file("day-wide.toml");
    let arrivals = file(
        "wide.csv",
        "time,name,boat,direction\n09:00,Big,widebeam,down\n",
    );
    let r = run(&["day", &path, "--arrivals", arrivals.to_str().unwrap()]);
    assert_eq!(r.code, FINDINGS);
    assert!(
        r.out.contains("! turned away: Big is 3.66 m in the beam"),
        "{}",
        r.out
    );
    let r = run(&["day", &path, "--arrivals", "nowhere.csv"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("nowhere.csv"));
    let r = run(&["day", &path, "--hold", "a while"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("is not a duration"), "{}", r.err);
}

#[test]
fn a_day_drawn() {
    let path = flight_file("day-svg.toml");
    let svg = std::env::temp_dir().join(format!("cillworks-day-{}.svg", std::process::id()));
    let r = run(&["day", &path, "--boats", "8", "--svg", svg.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert_eq!(doc.matches("<polyline").count(), 8);
}

#[test]
fn a_day_inside_opening_hours() {
    let path = flight_file("day-hours.toml");
    let arrivals = file(
        "late.csv",
        "time,name,boat,direction\n17:50,Late,narrowboat,down\n19:00,Later,narrowboat,down\n",
    );
    let r = run(&[
        "day",
        &path,
        "--arrivals",
        arrivals.to_str().unwrap(),
        "--hours",
        "08:00-18:00",
        "--log",
    ]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    // the second boat ties up for the night and clears the next day
    let later = r.out.lines().find(|l| l.starts_with("Later")).unwrap();
    assert!(later.contains("+1 "), "{later}");
    for bad in ["8-18", "18:00-08:00", "08:00"] {
        let r = run(&["day", &path, "--hours", bad]);
        assert_eq!(r.code, FAILED, "{bad}");
    }
    let all_day = run(&["day", &path, "--boats", "4", "--hours", "00:00-24:00"]);
    assert_eq!(all_day.code, OK, "{}", all_day.err);
}

#[test]
fn a_day_with_a_back_pump() {
    let path = flight_file("day-pump.toml");
    let r = run(&["day", &path, "--boats", "10", "--pump", "25 l/s"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let line = r
        .out
        .lines()
        .find(|l| l.starts_with("  pumped back"))
        .unwrap();
    assert!(
        line.contains("m3 to the top, ") && line.ends_with(" kWh"),
        "{line}"
    );
    let r = run(&["day", &path, "--pump", "25 l"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("is not a flow"));
}

#[test]
fn a_days_low_water_drawn() {
    let path = flight_file("day-section.toml");
    let svg =
        std::env::temp_dir().join(format!("cillworks-day-section-{}.svg", std::process::id()));
    let r = run(&[
        "day",
        &path,
        "--boats",
        "10",
        "--section",
        svg.to_str().unwrap(),
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert!(doc.contains("stroke-dasharray=\"5 3\""));
    assert!(doc.contains(">Short pound</text>"));
}
