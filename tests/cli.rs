mod common;

use cillworks::cli::{FAILED, OK, USAGE};
use common::{flight_file, run};

#[test]
fn help_and_version() {
    let r = run(&["--help"]);
    assert_eq!(r.code, OK);
    assert!(r.out.contains("canal lock flights"));
    assert!(r.out.contains("lockful"));
    let r = run(&["--version"]);
    assert_eq!(r.code, OK);
    assert!(r.out.starts_with("cillworks "));
    let r = run(&["sail"]);
    assert_eq!(r.code, USAGE);
    assert!(r.err.contains("unrecognized subcommand"));
}

#[test]
fn info_lays_out_the_flight() {
    let path = flight_file("info.toml");
    let r = run(&["info", &path]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines[0], "Test flight: 5 locks falling 11.00 m over 0.7 km");
    assert!(lines[2].starts_with("lock "));
    assert!(r.out.contains("Lock 3               22.56   2.29   2.20   113 m3  Pound 3, 250 m long at 113.40 m (2 side ponds)"), "{}", r.out);
    assert!(r.out.contains(
        "Staircase top        22.56   2.29   2.20   113 m3  the next chamber of the staircase"
    ));
    assert!(r
        .out
        .contains("Staircase of 2: Staircase top to Staircase bottom"));
    assert!(
        r.out
            .contains("Lockfuls together 567 m3; the largest 113 m3"),
        "{}",
        r.out
    );
}

#[test]
fn a_flight_that_will_not_read() {
    let r = run(&["info", "no/such/flight.toml"]);
    assert_eq!(r.code, FAILED);
    assert!(
        r.err.starts_with("cillworks: no/such/flight.toml: "),
        "{}",
        r.err
    );
    let bad = common::file("bad.toml", "name = \"x\"\n[top]\nlength = \"3 km\"\n");
    let r = run(&["info", bad.to_str().unwrap()]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("no bed given"), "{}", r.err);
}

#[test]
fn a_lockful_and_a_boat_through_it() {
    let r = run(&[
        "lockful",
        "--length",
        "72ft",
        "--width",
        "7ft 6in",
        "--rise",
        "7ft",
        "--boat",
        "narrowboat",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out
            .starts_with("A lockful is 107 m3 (23545 gallons), 50.2 m2 of water rising 2.13 m"),
        "{}",
        r.out
    );
    assert!(r.out.contains("A narrowboat displaces 22 m3"));
    assert!(
        r.out.contains(
            "going up   with the lock set for her: takes 129 m3 from above, 22 m3 to the pound below"
        ),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("going down with the lock set for her: gives 22 m3 back above, 85 m3 to the pound below"),
        "{}",
        r.out
    );
}

#[test]
fn a_turf_sided_lockful() {
    let plain = run(&[
        "lockful", "--length", "24m", "--width", "4.3m", "--rise", "2.4m",
    ]);
    let turf = run(&[
        "lockful",
        "--length",
        "24m",
        "--width",
        "4.3m",
        "--rise",
        "2.4m",
        "--batter-from",
        "0.9m",
        "--batter",
        "1.5",
    ]);
    assert_eq!(turf.code, OK);
    assert!(
        plain.out.starts_with("A lockful is 248 m3"),
        "{}",
        plain.out
    );
    assert!(turf.out.starts_with("A lockful is 329 m3"), "{}", turf.out);
    // a batter needs both halves
    assert_eq!(
        run(&[
            "lockful", "--length", "24m", "--width", "4.3m", "--rise", "2.4m", "--batter", "1.5"
        ])
        .code,
        USAGE
    );
    let r = run(&[
        "lockful",
        "--length",
        "24 furlongs",
        "--width",
        "4.3m",
        "--rise",
        "2.4m",
    ]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("is not a length"));
    let r = run(&[
        "lockful", "--length", "24m", "--width", "4.3m", "--rise", "2.4m", "--boat", "galleon",
    ]);
    assert!(
        r.err.contains("\"galleon\" is not a kind of boat"),
        "{}",
        r.err
    );
}

#[test]
fn feet_and_gallons() {
    let r = run(&[
        "lockful",
        "--length",
        "72ft",
        "--width",
        "7ft 6in",
        "--rise",
        "7ft",
        "--imperial",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out
            .starts_with("A lockful is 23500 gal, 50.2 m2 of water rising 7 ft"),
        "{}",
        r.out
    );
    let path = flight_file("info-imperial.toml");
    let r = run(&["--imperial", "info", &path]);
    assert!(
        r.out
            .starts_with("Test flight: 5 locks falling 36 ft 1 in over 0.7 km"),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("Lockfuls together 124800 gal; the largest 25000 gal"),
        "{}",
        r.out
    );
    let r = run(&["pass", &path, "--direction", "down", "--imperial"]);
    assert!(
        r.out
            .contains("Summit                   4 ft       4 ft      0 gal"),
        "{}",
        r.out
    );
}

#[test]
fn info_says_when_a_flight_keeps_its_own_times() {
    let path = flight_file("info-usual.toml");
    assert!(!run(&["info", &path]).out.contains("Here gates swing"));
    let slow = common::file(
        "info-slow.toml",
        &format!(
            "{}\n[times]\ngates = \"70 s\"\nwalk = \"30 s\"\n",
            common::FLIGHT
        ),
    );
    let r = run(&["info", slow.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out.contains("Here gates swing in 70 s, boats come in in 90 s and go out in 60 s, with 30 s walking between"),
        "{}",
        r.out
    );
}
