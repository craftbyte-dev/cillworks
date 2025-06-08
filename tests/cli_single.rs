//! A flight of one lock: the smallest a flight can be, run through every command.

mod common;

use cillworks::cli::{FINDINGS, OK};
use common::{file, run};

const ONE: &str = r#"
name = "Mill lock"

[chamber]
length = "74 ft"
width = "7 ft 6 in"
cill = "2 ft"

[pound]
bed = "5 m"
depth = "4 ft"

[top]
name = "Above the mill"
length = "3 km"
level = "40 m"

[[lock]]
name = "Mill lock"
below = { name = "Below the mill", length = "3 km", level = "38.2 m" }
"#;

/// The flight in a file of the test's own, so that tests running together never read
/// each other's half written files.
fn path(test: &str) -> String {
    file(&format!("one-{test}.toml"), ONE).display().to_string()
}

#[test]
fn one_lock_through_the_reports() {
    let p = path("reports");
    for (args, want) in [
        (vec!["info", p.as_str()], OK),
        (vec!["check", p.as_str()], OK),
        (
            vec!["pass", p.as_str(), "--direction", "down", "--locks"],
            OK,
        ),
        (vec!["pass", p.as_str(), "--direction", "up", "--json"], OK),
        (vec!["capacity", p.as_str()], OK),
        (vec!["fill", p.as_str(), "--lock", "Mill lock"], OK),
        (vec!["boats", p.as_str()], FINDINGS),
        (vec!["compare", p.as_str(), "--boats", "6"], OK),
    ] {
        let r = run(&args);
        assert_eq!(r.code, want, "{args:?}\n{}{}", r.out, r.err);
    }
    let r = run(&["info", &p]);
    assert!(
        r.out.starts_with("Mill lock: 1 lock falling 1.80 m"),
        "{}",
        r.out
    );
    let r = run(&["new", "--locks", "1"]);
    assert!(r.out.starts_with("# 1 lock, narrow."), "{}", r.out);
    let r = run(&["report", &p, "--boats", "2"]);
    assert!(r.out.contains("\n1 lock falling 1.80 m"), "{}", r.out);
}

#[test]
fn one_lock_drawn_and_written_up() {
    let p = path("drawn");
    let r = run(&["draw", &p]);
    assert_eq!(r.code, OK);
    assert!(r.out.contains(">Above the mill</text>") && r.out.contains(">Below the mill</text>"));
    let svg = std::env::temp_dir().join(format!("cillworks-one-{}.svg", std::process::id()));
    let r = run(&["day", &p, "--boats", "10", "--svg", svg.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    let doc = std::fs::read_to_string(&svg).unwrap();
    assert_eq!(doc.matches("<polyline").count(), 10);
    let r = run(&["report", &p, "--boats", "5"]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.contains("| Mill lock | 22.56 m |"), "{}", r.out);
    assert!(r.out.contains("Mill lock sets the pace"), "{}", r.out);
}

#[test]
fn a_day_with_no_boats() {
    let p = path("empty");
    let empty = file("none.csv", "time,name,boat,direction\n");
    let r = run(&["day", &p, "--arrivals", empty.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out
            .starts_with("A day at Mill lock: 0 boats, the last clear at 00:00"),
        "{}",
        r.out
    );
    assert!(r
        .out
        .contains("  waiting         0 s on average, 0 s at the longest"));
    let svg = std::env::temp_dir().join(format!("cillworks-none-{}.svg", std::process::id()));
    let r = run(&[
        "day",
        &p,
        "--arrivals",
        empty.to_str().unwrap(),
        "--svg",
        svg.to_str().unwrap(),
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(!std::fs::read_to_string(&svg).unwrap().contains("NaN"));
}
