mod common;

use cillworks::cli::OK;
use common::{flight_file, run, water_file};

#[test]
fn the_report_in_markdown() {
    let path = flight_file("report.toml");
    let r = run(&["report", &path, "--boats", "10"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let md = &r.out;
    assert!(
        md.starts_with("# Test flight\n\n5 locks falling 11.00 m"),
        "{md}"
    );
    for heading in [
        "## Locks",
        "## Pounds",
        "## Worth looking at",
        "## A summer day of 10 boats",
    ] {
        assert!(md.contains(heading), "{heading}");
    }
    assert!(
        md.contains("| Lock 3 | 22.56 m | 2.29 m | 2.20 m | 113 m3 |"),
        "{md}"
    );
    assert!(md.contains("| Staircase top |") && md.contains("| staircase |"));
    assert!(md.contains("| Short pound | 45 m | 115.60 m | 3"), "{md}");
    assert!(md.contains("- **Lock 1**: its gates let by 6 l/s"));
    assert!(!md.contains("## The summit"));
    // every table row has as many cells as its header
    for table in md.split("\n\n").filter(|b| b.starts_with('|')) {
        let cells: Vec<usize> = table.lines().map(|l| l.matches('|').count()).collect();
        assert!(cells.iter().all(|&n| n == cells[0]), "{table}");
    }
}

#[test]
fn the_report_with_its_summit_to_a_file() {
    let path = water_file("report-water.toml");
    let md = std::env::temp_dir().join(format!("cillworks-report-{}.md", std::process::id()));
    let r = run(&[
        "report",
        &path,
        "--boats",
        "6",
        "--output",
        md.to_str().unwrap(),
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let text = std::fs::read_to_string(&md).unwrap();
    assert!(text.contains("## The summit"));
    assert!(
        text.contains("- Moor: 460000 m3 usable, feeder 150 l/s"),
        "{text}"
    );
}

#[test]
fn the_report_says_what_the_flight_can_take() {
    let path = flight_file("report-capacity.toml");
    let r = run(&["report", &path, "--boats", "6"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let md = &r.out;
    assert!(md.contains("## Capacity"), "{md}");
    assert!(
        md.contains("Staircase top staircase of 2 sets the pace"),
        "{md}"
    );
    assert!(md.contains("## Boats"));
    assert!(md.contains("| narrowboat | yes | yes |"), "{md}");
    assert!(
        md.contains("| widebeam | not past Lock 1 | not past Lock 1 |"),
        "{md}"
    );
    assert!(
        md.contains("| working narrowboat | yes | not past Lock 1 |"),
        "{md}"
    );
    // the boats table has its header, its rule and a row for every kind
    let rows = md
        .lines()
        .filter(|l| l.starts_with("| ") && l.ends_with(" |") && l.matches('|').count() == 4)
        .count();
    assert_eq!(rows, cillworks::boat::KINDS.len() + 2);
}

#[test]
fn the_report_says_what_the_reservoirs_bear() {
    let path = water_file("report-bears.toml");
    let r = run(&["report", &path, "--boats", "6"]);
    assert_eq!(r.code, OK, "{}", r.err);
    let line = r
        .out
        .lines()
        .find(|l| l.starts_with("Through ninety dry days"))
        .unwrap();
    let n: f64 = line.split_whitespace().nth(8).unwrap().parse().unwrap();
    assert!(n > 0.0 && n < 400.0, "{line}");
    assert!(
        line.ends_with("boats a day before the first restriction."),
        "{line}"
    );
}
