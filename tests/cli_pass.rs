mod common;

use cillworks::cli::{FINDINGS, OK, USAGE};
use common::{flight_file, run};

#[test]
fn down_the_test_flight() {
    let path = flight_file("pass-down.toml");
    let r = run(&["pass", &path, "--direction", "down", "--start", "full"]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "A narrowboat going down Test flight with the chambers full"
    );
    // the staircase's lower chamber is emptied before she goes in
    assert_eq!(lines[1], "  locks turned for her  0 of 5");
    assert!(
        lines[2].starts_with("  from the top pound    0 m3"),
        "{}",
        lines[2]
    );
    assert!(lines[6].starts_with("Summit "));
    // the pounds, then lock 3's side ponds
    assert_eq!(lines.len(), 6 + 5 + 2);
    assert!(r.out.contains("Short pound "));
}

#[test]
fn up_a_flight_left_empty() {
    let path = flight_file("pass-up.toml");
    let r = run(&[
        "pass",
        &path,
        "--direction",
        "up",
        "--boat",
        "60ft x 6ft 10in x 2ft",
    ]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    assert!(
        r.out
            .starts_with("A 60ft x 6ft 10in x 2ft going up Test flight with the chambers empty"),
        "{}",
        r.out
    );
    // she found every chamber ready; setting the staircase, its top filled from the pound
    // above, is not turning a lock, though it takes water
    assert!(r.out.contains("locks turned for her  0 of 5"), "{}", r.out);
    assert!(r.out.contains("from the top pound    1"), "{}", r.out);
}

#[test]
fn a_careless_crew_floods_the_staircase() {
    let path = flight_file("pass-careless.toml");
    let r = run(&[
        "pass",
        &path,
        "--direction",
        "down",
        "--start",
        "full",
        "--careless",
    ]);
    assert_eq!(r.code, FINDINGS, "{}", r.out);
    assert!(r.out.contains("! water went "), "{}", r.out);
    assert!(r.out.contains("over the side of Staircase bottom"));
}

#[test]
fn a_laden_boat_finds_the_short_pound_too_shallow() {
    let path = flight_file("pass-laden.toml");
    let r = run(&[
        "pass",
        &path,
        "--direction",
        "up",
        "--boat",
        "70ft x 7ft x 3ft",
    ]);
    assert_eq!(r.code, FINDINGS, "{}", r.out);
    assert!(r.out.contains("! Short pound fell to "), "{}", r.out);
    let r = run(&["pass", &path, "--direction", "sideways"]);
    assert_eq!(r.code, USAGE);
}

#[test]
fn the_side_ponds_after_a_boat_down() {
    let path = flight_file("pass-ponds.toml");
    let r = run(&["pass", &path, "--direction", "down", "--start", "full"]);
    assert_eq!(r.code, OK, "{}", r.out);
    // lock 3's two ponds took the top slices of its lockful as she went down: the top
    // pond floored at two quarters of the 2.2 m rise, the lower at one
    let line = r
        .out
        .lines()
        .find(|l| l.starts_with("Lock 3 side ponds"))
        .unwrap();
    assert_eq!(
        line,
        "Lock 3 side ponds stand at 1.65 m and 1.10 m above its lower water"
    );
    // and the water to the bottom is a lockful less what the ponds kept
    let to_bottom: f64 = r
        .out
        .lines()
        .find(|l| l.starts_with("  to the bottom pound"))
        .unwrap()
        .split_whitespace()
        .nth(4)
        .unwrap()
        .parse()
        .unwrap();
    assert!(to_bottom < 5.0 * 113.0, "{to_bottom}");
}

#[test]
fn a_flight_with_no_ponds_lists_none() {
    let text = common::FLIGHT.replace("ponds = 2\n", "");
    let path = common::file("pass-no-ponds.toml", &text);
    let r = run(&["pass", path.to_str().unwrap(), "--direction", "down"]);
    assert!(!r.out.contains("side ponds"), "{}", r.out);
}
