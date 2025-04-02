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
    assert_eq!(lines.len(), 6 + 5);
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
