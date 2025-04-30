mod common;

use cillworks::check;
use cillworks::cli::{FINDINGS, OK};
use cillworks::spec;
use common::{file, run};

#[test]
fn the_test_flight_has_things_to_look_at() {
    let f = spec::parse(common::FLIGHT).unwrap();
    let found = check::flight(&f).unwrap();
    let at = |name: &str| found.iter().filter(|x| x.at == name).count();
    // the short pound loses a quarter metre to a lockful
    assert_eq!(at("Short pound"), 1, "{found:?}");
    assert!(found
        .iter()
        .any(|x| x.at == "Short pound" && x.what.starts_with("a lockful drops it 0.31 m")));
    // lock 1 lets by 6 l/s
    assert!(
        found
            .iter()
            .any(|x| x.at == "Lock 1" && x.what == "its gates let by 6 l/s"),
        "{found:?}"
    );
    assert_eq!(at("Pound 1"), 0);
}

#[test]
fn a_sound_flight_has_nothing() {
    let text = common::FLIGHT
        .replace("leak = \"6 l/s\"\n", "")
        .replace("length = \"45 m\"", "length = \"450 m\"");
    let f = spec::parse(&text).unwrap();
    assert!(check::flight(&f).unwrap().is_empty());
    let path = file("check-sound.toml", &text);
    let r = run(&["check", path.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.out);
    assert_eq!(r.out, "Test flight: nothing to look at\n");
}

#[test]
fn cills_banks_paddles_and_ropes() {
    let text = common::FLIGHT
        .replace("cill = \"2 ft 6 in\"", "cill = \"4 ft\"")
        .replace(
            "[pound]",
            "winding = \"2 s\"\ngate_paddles = 1\ngate_paddle_outlet = \"1.2 m\"\n\n[pound]",
        )
        .replace(
            "length = \"45 m\", level",
            "length = \"45 m\", bank = \"4 in\", level",
        );
    let f = spec::parse(&text).unwrap();
    let found = check::flight(&f).unwrap();
    let says = |s: &str| found.iter().any(|x| x.what.contains(s));
    assert!(says("a 70 ft boat comes up but not down"), "{found:?}");
    assert!(says("over its bank"), "{found:?}");
    assert!(says("opens with its outlet"), "{found:?}");
    assert!(says("pulls a narrowboat's ropes"), "{found:?}");
    let path = file("check-many.toml", &text);
    let r = run(&["check", path.to_str().unwrap()]);
    assert_eq!(r.code, FINDINGS);
    assert!(r.out.starts_with("Test flight: "), "{}", r.out);
    let r = run(&["check", path.to_str().unwrap(), "--json"]);
    let v: serde_json::Value = serde_json::from_str(&r.out).unwrap();
    assert_eq!(v.as_array().unwrap().len(), found.len());
}
