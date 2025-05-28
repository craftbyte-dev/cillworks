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

#[test]
fn a_fast_fill_and_a_small_bywash() {
    let text = common::FLIGHT
        .replace("[pound]", "paddle_area = \"0.4 m2\"\n\n[pound]")
        .replace(
            "length = \"300 m\", level",
            "length = \"300 m\", weir = \"0.4 m\", level",
        );
    let f = spec::parse(&text).unwrap();
    let found = check::flight(&f).unwrap();
    assert!(
        found
            .iter()
            .any(|x| x.at == "Lock 2" && x.what.contains(" m a minute at its fastest")),
        "{found:?}"
    );
    let bywash = found
        .iter()
        .find(|x| x.at == "Pound 1" && x.what.starts_with("its bywash carries"))
        .unwrap();
    assert!(
        bywash.what.ends_with("Lock 1 sends emptying"),
        "{}",
        bywash.what
    );
    // the test flight's own paddles and weirs are gentle enough
    let plain = check::flight(&spec::parse(common::FLIGHT).unwrap()).unwrap();
    assert!(
        !plain
            .iter()
            .any(|x| x.what.contains("a minute") || x.what.contains("bywash carries")),
        "{plain:?}"
    );
}

#[test]
fn a_low_bank() {
    let text = common::FLIGHT.replace(
        "length = \"250 m\", level",
        "length = \"250 m\", bank = \"3 in\", level",
    );
    let f = spec::parse(&text).unwrap();
    let found = check::flight(&f).unwrap();
    let low: Vec<_> = found.iter().filter(|x| x.at == "Pound 3").collect();
    assert!(
        low.iter()
            .any(|x| x.what == "its bank stands only 76 mm over top water level"),
        "{low:?}"
    );
    // and the report says so too
    let path = file("check-bank.toml", &text);
    let r = run(&["check", path.to_str().unwrap()]);
    assert!(
        r.out.contains("  Pound 3: its bank stands only 76 mm"),
        "{}",
        r.out
    );
    assert_eq!(check::FREEBOARD, 0.15);
}

#[test]
fn staircase_chambers_that_do_not_match() {
    // a deeper upper chamber overfills the lower
    let deep = common::FLIGHT.replace(
        "name = \"Staircase top\"\n",
        "name = \"Staircase top\"\nrise = \"2.8 m\"\n",
    );
    let f = spec::parse(&deep).unwrap();
    let found = check::flight(&f).unwrap();
    let over = found.iter().find(|x| x.at == "Staircase bottom").unwrap();
    assert!(
        over.what.starts_with("Staircase top empties "),
        "{}",
        over.what
    );
    assert!(over.what.ends_with("over its full level"), "{}", over.what);
    // a shorter upper chamber leaves the lower short
    let short = common::FLIGHT.replace(
        "name = \"Staircase top\"\n",
        "name = \"Staircase top\"\nlength = \"60 ft\"\n",
    );
    let f = spec::parse(&short).unwrap();
    let found = check::flight(&f).unwrap();
    let under = found.iter().find(|x| x.at == "Staircase bottom").unwrap();
    assert!(
        under.what.contains("does not fill it; they meet 0."),
        "{}",
        under.what
    );
    // matched chambers say nothing
    let plain = check::flight(&spec::parse(common::FLIGHT).unwrap()).unwrap();
    assert!(
        !plain.iter().any(|x| x.at == "Staircase bottom"),
        "{plain:?}"
    );
}

#[test]
fn a_mismatched_staircase_floods_in_the_water_model_too() {
    use cillworks::boat::Boat;
    use cillworks::passage::{Direction, Level};
    use cillworks::working::Works;
    let deep = common::FLIGHT.replace(
        "name = \"Staircase top\"\n",
        "name = \"Staircase top\"\nrise = \"2.8 m\"\n",
    );
    let f = spec::parse(&deep).unwrap();
    let mut w = Works::new(&f, Level::Full).unwrap();
    let p = w.pass(&Boat::of_kind("narrowboat").unwrap(), Direction::Down);
    // set as the rules ask, the lower chamber empty, the upper still overfills it
    assert!(
        p.warnings
            .iter()
            .any(|m| m.ends_with("over the side of Staircase bottom")),
        "{:?}",
        p.warnings
    );
    let note = cillworks::topics::find("staircases").unwrap().body;
    assert!(note.contains("unequal size"));
}
