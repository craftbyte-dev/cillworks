mod common;

use cillworks::cli::{FAILED, OK};
use common::{file, run};

#[test]
fn a_new_flight_reads_back() {
    let r = run(&[
        "new",
        "--name",
        "Hill flight",
        "--locks",
        "5",
        "--rise",
        "7 ft",
        "--staircase",
        "2",
        "--summit",
    ]);
    assert_eq!(r.code, OK, "{}", r.err);
    let f = cillworks::spec::read(&r.out).unwrap();
    assert_eq!(f.flight.name, "Hill flight");
    assert_eq!(f.flight.steps.len(), 5);
    assert_eq!(f.flight.staircases(), vec![vec![3, 4]]);
    assert!(
        (f.flight.fall() - 5.0 * 2.1336).abs() < 0.05,
        "{}",
        f.flight.fall()
    );
    assert!(f.water.is_some());
    // and the other commands take it
    let path = file("new.toml", &r.out);
    assert_eq!(run(&["info", path.to_str().unwrap()]).code, OK);
    assert_eq!(run(&["summit", path.to_str().unwrap()]).code, OK);
}

#[test]
fn a_new_broad_flight() {
    let r = run(&["new", "--broad", "--locks", "2"]);
    let f = cillworks::spec::parse(&r.out).unwrap();
    assert!((f.steps[0].lock.chamber.width - 4.3434).abs() < 1e-9);
    assert!(r.out.contains("# 2 locks, broad."));
    for bad in [
        &["new", "--locks", "0"][..],
        &["new", "--staircase", "1"],
        &["new", "--locks", "3", "--staircase", "4"],
        &["new", "--rise", "tall"],
    ] {
        assert_eq!(run(bad).code, FAILED, "{bad:?}");
    }
}

#[test]
fn converting_quantities() {
    let r = run(&["convert", "19000 gal", "m3"]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert_eq!(r.out, "19000 gal is 86.3757 m3\n");
    assert_eq!(
        run(&["convert", "7ft 6in", "m"]).out,
        "7ft 6in is 2.286 m\n"
    );
    assert_eq!(
        run(&["convert", "1 Ml/d", "l/s"]).out,
        "1 Ml/d is 11.5741 l/s\n"
    );
    assert_eq!(
        run(&["convert", "250 N", "kgf"]).out,
        "250 N is 25.4929 kgf\n"
    );
    assert_eq!(run(&["convert", "0 m", "ft"]).out, "0 m is 0 ft\n");
    let r = run(&["convert", "19000 gal", "m"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("\"1 m\" is not a volume"), "{}", r.err);
    assert_eq!(run(&["convert", "12", "m"]).code, FAILED);
}
