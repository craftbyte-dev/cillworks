mod common;

use cillworks::boat::KINDS;
use cillworks::cli::{FINDINGS, OK};
use common::{file, flight_file, run};

#[test]
fn the_kinds_of_boat() {
    let r = run(&["boats"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(lines.len(), 1 + KINDS.len());
    assert!(lines[0].starts_with("kind "));
    assert!(!lines[0].contains("through the flight"));
    assert!(
        r.out
            .contains("narrowboat               21.34 m      2.08 m      0.60 m    21.8 t"),
        "{}",
        r.out
    );
    let r = run(&["boats", "--imperial"]);
    assert!(r.out.contains("70 ft"), "{}", r.out);
}

#[test]
fn which_boats_a_narrow_flight_takes() {
    let path = flight_file("boats.toml");
    let r = run(&["boats", &path]);
    assert_eq!(r.code, FINDINGS, "{}", r.err);
    let row = |kind: &str| {
        r.out
            .lines()
            .find(|l| l.starts_with(&format!("{kind} ")))
            .unwrap()
            .to_string()
    };
    assert!(row("narrowboat").ends_with("both ways"), "{}", r.out);
    assert!(row("widebeam").ends_with("not past Lock 1"), "{}", r.out);
    assert!(
        row("working narrowboat").ends_with("up only, not down Lock 1"),
        "{}",
        r.out
    );
    // a broad flight with no cill takes every kind but the barge, which is too deep
    let text = common::FLIGHT
        .replace("width = \"7 ft 6 in\"", "width = \"14 ft 3 in\"")
        .replace("cill = \"2 ft 6 in\"", "cill = \"0 ft 6 in\"");
    let broad = file("boats-broad.toml", &text);
    let r = run(&["boats", broad.to_str().unwrap()]);
    assert!(
        r.out
            .lines()
            .find(|l| l.starts_with("widebeam "))
            .unwrap()
            .ends_with("both ways"),
        "{}",
        r.out
    );
}
