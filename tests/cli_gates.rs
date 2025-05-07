mod common;

use cillworks::cli::{FAILED, OK};
use common::run;

#[test]
fn the_loads_on_a_broad_locks_gates() {
    let r = run(&[
        "gates", "--width", "4.27m", "--high", "3.6m", "--low", "1.2m",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let lines: Vec<&str> = r.out.lines().collect();
    assert_eq!(
        lines[0],
        "Mitre gates 4.27 m wide at 18.4 deg, 3.60 m of water above and 1.20 m below"
    );
    assert_eq!(lines[1], "  each leaf          2.25 m");
    assert_eq!(lines[2], "  water on a leaf    127.1 kN");
    assert!(
        lines[3].starts_with("  at the mitre       201."),
        "{}",
        lines[3]
    );
    assert!(
        lines[6].starts_with("A push of 250 N on a 4.00 m beam starts a leaf with the levels "),
        "{}",
        lines[6]
    );
    assert!(lines[6].ends_with(" mm apart"));
    // a steeper mitre presses less
    let steep = run(&[
        "gates", "--width", "4.27m", "--high", "3.6m", "--low", "1.2m", "--angle", "30",
    ]);
    assert!(steep.out.contains("at the mitre       1"), "{}", steep.out);
    let r = run(&["gates", "--width", "4.27m", "--high", "1m", "--low", "3m"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("deeper"), "{}", r.err);
    let r = run(&[
        "gates", "--width", "4.27m", "--high", "3m", "--push", "40 kg",
    ]);
    assert!(r.err.contains("is not a force"), "{}", r.err);
}

#[test]
fn winding_a_paddle() {
    let r = run(&[
        "paddle", "--width", "0.45m", "--height", "0.45m", "--head", "2.4m", "--ratio", "4",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.contains("  lift on the rack    2783 N"), "{}", r.out);
    assert!(r.out.contains("  push on the handle  159 N"), "{}", r.out);
    assert!(r.out.contains("  turns to draw it    7.2"), "{}", r.out);
    assert!(!r.out.contains("Heavy"));
    let heavy = run(&[
        "paddle", "--width", "0.45m", "--height", "0.45m", "--head", "2.4m", "--ratio", "1",
    ]);
    assert!(
        heavy
            .out
            .contains("Heavy: more than 180 N at the handle. A 4.0 to 1 gear would bring it down"),
        "{}",
        heavy.out
    );
    let r = run(&[
        "paddle", "--width", "0.45m", "--height", "0.45m", "--head", "2.4m", "--ratio", "0",
    ]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.starts_with("cillworks: paddle gear: "), "{}", r.err);
}

#[test]
fn a_culverts_losses() {
    let r = run(&[
        "culvert", "--length", "8m", "--width", "0.6m", "--height", "0.6m", "--bends", "1",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(
        r.out
            .starts_with("A culvert 8.00 m long, 0.60 m by 0.60 m, with 1 bend\n"),
        "{}",
        r.out
    );
    assert!(r.out.contains("  friction            0.40\n"), "{}", r.out);
    assert!(r.out.contains("Coefficient 0."), "{}", r.out);
    let rounded = run(&[
        "culvert",
        "--length",
        "8m",
        "--width",
        "0.6m",
        "--height",
        "0.6m",
        "--rounded",
    ]);
    assert!(
        rounded.out.contains("  entry               0.10\n"),
        "{}",
        rounded.out
    );
    assert_eq!(
        run(&["culvert", "--length", "0m", "--width", "0.6m", "--height", "0.6m"]).code,
        FAILED
    );
}
