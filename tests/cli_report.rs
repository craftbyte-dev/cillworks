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
