mod common;

use cillworks::cli::{FAILED, FINDINGS, OK};
use common::{file, flight_file, run};

fn night(pound: &str, rate_mm: f64) -> String {
    let mut out = String::new();
    for h in 0..9 {
        let (day, hour) = if 22 + h >= 24 {
            (6, 22 + h - 24)
        } else {
            (5, 22 + h)
        };
        let level = 1.2 - rate_mm / 1000.0 * h as f64;
        out.push_str(&format!(
            "2025-05-0{day} {hour:02}:00,{pound},{level:.4} m\n"
        ));
    }
    out
}

#[test]
fn the_short_pound_gives_its_lock_away() {
    let path = flight_file("leaks.toml");
    let log = format!(
        "time,pound,level\n{}{}",
        night("Short pound", 30.0),
        night("Pound 1", 0.0)
    );
    let log = file("night.csv", &log);
    let r = run(&[
        "leaks",
        &path,
        log.to_str().unwrap(),
        "--lining",
        "concrete",
    ]);
    assert_eq!(r.code, FINDINGS, "{}{}", r.out, r.err);
    assert!(
        r.out
            .starts_with("Leaks in Test flight from 18 readings, seepage taken at 1 mm a day"),
        "{}",
        r.out
    );
    // 30 mm an hour off 387 m2 of short pound is 3.2 l/s past lock 3
    let lock3 = r.out.lines().find(|l| l.starts_with("Lock 3 ")).unwrap();
    assert!(lock3.contains(" 30.0 mm/h "), "{lock3}");
    assert!(lock3.contains("   3.2 l/s"), "{lock3}");
    assert!(
        r.out.contains("! Lock 3 let by 3.2 l/s, more than 3.0 l/s"),
        "{}",
        r.out
    );
    // the pound below has no readings, so it held, so the staircase passes the same on
    assert!(
        r.out
            .contains("! Staircase top, Staircase bottom let by 3.2 l/s"),
        "{}",
        r.out
    );
    // the staircase is counted as one
    assert!(r.out.contains("Staircase top, Staircase bottom"));
}

#[test]
fn a_sound_flight() {
    let path = flight_file("leaks-sound.toml");
    let log = file(
        "still.csv",
        &format!("time,pound,level\n{}", night("Pound 1", 0.0)),
    );
    let r = run(&["leaks", &path, log.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}{}", r.out, r.err);
    assert!(r.out.contains("No gates leak more than 3.0 l/s"));
    let r = run(&["leaks", &path, log.to_str().unwrap(), "--lining", "bitumen"]);
    assert_eq!(r.code, FAILED);
    assert!(r.err.contains("\"bitumen\" is not a length"), "{}", r.err);
    let r = run(&["leaks", &path, "nowhere.csv"]);
    assert_eq!(r.code, FAILED);
}
