mod common;

use cillworks::boat::Boat;
use cillworks::cli::{FAILED, FINDINGS, OK};
use cillworks::soundings;
use cillworks::spec;
use common::{file, flight_file, run};

const SURVEY: &str = "pound,chainage,depth\n\
Pound 1,0 m,1.20 m\n\
Pound 1,50 m,0.78 m\n\
Pound 1,100 m,0.75 m\n\
Pound 1,150 m,1.20 m\n\
Pound 1,200 m,1.15 m\n\
Short pound,0 m,1.10 m\n\
Short pound,40 m,1.05 m\n";

#[test]
fn shoals_for_a_narrowboat() {
    let f = spec::parse(common::FLIGHT).unwrap();
    let survey = soundings::parse(SURVEY).unwrap();
    assert_eq!(survey.len(), 7);
    let nb = Boat::of_kind("narrowboat").unwrap();
    let found = soundings::shoals(&f, &survey, &nb, 1.2).unwrap();
    // pound 1 shoals from 50 to 100 m, a lockful taking 4 cm off it; the short pound
    // loses 0.31 m to a lockful and is too shallow at its tail
    assert_eq!(found.len(), 2, "{found:?}");
    let p1 = &found[0];
    assert_eq!(
        (p1.pound.as_str(), p1.from, p1.to),
        ("Pound 1", 50.0, 100.0)
    );
    assert!((p1.least - 0.75).abs() < 1e-12);
    // each sounding stands for 50 m of a 5 m bed: 0.42 and 0.45 m to lift
    assert!(
        (p1.dredge - (50.0 * 5.0 * 0.42 + 50.0 * 5.0 * 0.45)).abs() < 1e-6,
        "{}",
        p1.dredge
    );
    assert_eq!(found[1].pound, "Short pound");
    assert_eq!((found[1].from, found[1].to), (40.0, 40.0));
    // a canoe floats over all of it
    let canoe = Boat::of_kind("canoe").unwrap();
    assert!(soundings::shoals(&f, &survey, &canoe, 1.2)
        .unwrap()
        .is_empty());
}

#[test]
fn surveys_that_cannot_be_read() {
    for (text, want) in [
        ("where,how far,how deep\n", "header"),
        ("pound,chainage,depth\nPound 1,0 m\n", "line 2: wanted 3"),
        (
            "pound,chainage,depth\nPound 1,0 m,deep\n",
            "\"deep\" is not a length",
        ),
        ("pound,chainage,depth\nPound 1,-5 m,1 m\n", "below nought"),
    ] {
        let err = soundings::parse(text).unwrap_err().to_string();
        assert!(err.contains(want), "{err}");
    }
    let f = spec::parse(common::FLIGHT).unwrap();
    let stray = soundings::parse("pound,chainage,depth\nPound 9,0 m,1 m\n").unwrap();
    let nb = Boat::of_kind("narrowboat").unwrap();
    assert!(soundings::shoals(&f, &stray, &nb, 1.2)
        .unwrap_err()
        .to_string()
        .contains("Pound 9"));
}

#[test]
fn the_soundings_command() {
    let path = flight_file("soundings.toml");
    let survey = file("survey.csv", SURVEY);
    let r = run(&["soundings", &path, survey.to_str().unwrap()]);
    assert_eq!(r.code, FINDINGS, "{}{}", r.out, r.err);
    assert!(
        r.out
            .starts_with("7 soundings in Test flight, for a narrowboat needing 0.75 m under her"),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("  Pound 1: 50 m to 100 m, as little as 0.75 m; "),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("  Short pound: at 40 m, as little as 1.05 m; "),
        "{}",
        r.out
    );
    assert!(
        r.out
            .contains("Dredging every shoal to 1.05 m at top water level lifts "),
        "{}",
        r.out
    );
    let r = run(&[
        "soundings",
        &path,
        survey.to_str().unwrap(),
        "--boat",
        "canoe",
    ]);
    assert_eq!(r.code, OK);
    assert!(r.out.ends_with("No shoals\n"));
    assert_eq!(run(&["soundings", &path, "nowhere.csv"]).code, FAILED);
}
