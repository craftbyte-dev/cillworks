mod common;

use cillworks::cli::{FAILED, OK};
use common::{flight_file, run};

#[test]
fn side_ponds_on_a_broad_chamber() {
    let r = run(&[
        "ponds", "--length", "22m", "--width", "4.4m", "--rise", "3m", "--count", "4",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "A lockful of 290 m3 rising 3.00 m, ponds the size of the chamber"
    );
    assert_eq!(lines.len(), 3 + 4);
    // one pond saves a third, two a half
    assert!(
        lines[3].starts_with("    1      194 m3   33.3%   33.3%  1.00 m"),
        "{}",
        lines[3]
    );
    assert!(
        lines[4].starts_with("    2      145 m3   50.0%   50.0%  1.50, 0.75 m"),
        "{}",
        lines[4]
    );
    // smaller ponds fall short of the ideal
    let r = run(&[
        "ponds", "--length", "22m", "--width", "4.4m", "--rise", "3m", "--count", "2", "--area",
        "50m2",
    ]);
    assert!(r.out.contains("ponds of 50 m2 each"));
    let two = r.out.lines().nth(4).unwrap();
    // ponds of 50 m2 beside a 97 m2 chamber save 36 per cent of the ideal 50
    assert!(two.contains("185 m3   36.4%   50.0%"), "{two}");
    let r = run(&[
        "ponds", "--length", "22m", "--width", "4.4m", "--rise", "3m", "--count", "0",
    ]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("from 1 to 8"));
}

#[test]
fn filling_every_lock() {
    let path = flight_file("fill.toml");
    let r = run(&["fill", &path]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines.len(), 6);
    assert!(lines[0].starts_with("lock "));
    assert!(lines[1].starts_with("Lock 1 "));
    // every chamber here is alike and fills in about five minutes
    assert!(lines[1].contains(" min "), "{}", lines[1]);
    assert!(lines[1].ends_with("m/min"));
}

#[test]
fn following_one_lock_fill() {
    let path = flight_file("fill-one.toml");
    let r = run(&["fill", &path, "--lock", "lock 2", "--every", "60"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert!(
        lines[0].starts_with("Lock 2 filling through 2 paddles: full in "),
        "{}",
        lines[0]
    );
    assert_eq!(
        lines[1].split_whitespace().collect::<Vec<_>>(),
        ["time", "level", "flow"]
    );
    assert!(
        lines[2].trim_start().starts_with("0 s   0.00 m"),
        "{}",
        lines[2]
    );
    assert!(
        lines[3].trim_start().starts_with("1 min 00 s"),
        "{}",
        lines[3]
    );
    // the last line is the chamber all but full
    assert!(
        lines.last().unwrap().contains("2.17 m") || lines.last().unwrap().contains("2.18 m"),
        "{}",
        r.out
    );
    let r = run(&["fill", &path, "--lock", "Lock 9"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("no lock called \"Lock 9\""), "{}", r.err);
}

#[test]
fn the_pull_on_the_ropes_of_a_laden_boat() {
    let path = flight_file("fill-ropes.toml");
    let r = run(&["fill", &path, "--boat", "narrowboat"]);
    assert!(
        r.out
            .contains("narrowboat weighs 21.8 t; ropes are asked to hold no more than 1/600 of it"),
        "{}",
        r.out
    );
    // the default paddles, wound in twenty seconds, pull some 255 N, about 1/840 of her
    // weight, inside the guide
    assert_eq!(r.code, cillworks::cli::OK, "{}", r.out);
    assert!(!r.out.contains(" ! "), "{}", r.out);
    let r = run(&["fill", &path, "--boat", "canoe"]);
    assert!(r.out.contains("canoe weighs 0.2 t"), "{}", r.out);
}

#[test]
fn paddles_dropped_open_pull_too_hard() {
    let text = common::FLIGHT.replace("[pound]", "winding = \"2 s\"\n\n[pound]");
    let path = common::file("fill-quick.toml", &text);
    let r = run(&["fill", path.to_str().unwrap(), "--boat", "narrowboat"]);
    assert_eq!(r.code, cillworks::cli::FINDINGS, "{}", r.out);
    assert!(r.out.contains("  ! Lock 1 pulls "), "{}", r.out);
    assert!(r.out.contains("on narrowboat's ropes, 1/"));
}

#[test]
fn a_fill_charted() {
    let path = flight_file("fill-svg.toml");
    let svg = std::env::temp_dir().join(format!("cillworks-fill-{}.svg", std::process::id()));
    let r = run(&[
        "fill",
        &path,
        "--lock",
        "Lock 1",
        "--svg",
        svg.to_str().unwrap(),
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(std::fs::read_to_string(&svg)
        .unwrap()
        .contains("<title>Lock 1 filling</title>"));
    // a chart wants one lock
    assert_eq!(
        run(&["fill", &path, "--svg", "x.svg"]).code,
        cillworks::cli::USAGE
    );
}

#[test]
fn a_flight_that_calls_a_chamber_full_sooner() {
    let path = flight_file("fill-usual.toml");
    let near = common::file(
        "fill-near.toml",
        &format!("{}\n[times]\nwithin = \"15 cm\"\n", common::FLIGHT),
    );
    let fill_of = |out: &str| -> String {
        out.lines()
            .find(|l| l.starts_with("Lock 1 "))
            .unwrap()
            .split_whitespace()
            .nth(2)
            .unwrap()
            .to_string()
    };
    let usual = run(&["fill", &path]);
    let sooner = run(&["fill", near.to_str().unwrap()]);
    assert_eq!(sooner.code, OK, "{}", sooner.err);
    // the minutes column: called full 15 cm short, the chamber is full sooner
    let minutes = |s: String| -> u32 { s.parse().unwrap() };
    assert!(
        minutes(fill_of(&sooner.out)) < minutes(fill_of(&usual.out)),
        "{}\n{}",
        usual.out,
        sooner.out
    );
    let r = run(&["check", near.to_str().unwrap()]);
    assert_eq!(r.code, cillworks::cli::FINDINGS);
    let r = run(&["report", near.to_str().unwrap(), "--boats", "4"]);
    assert_eq!(r.code, OK, "{}", r.err);
}
