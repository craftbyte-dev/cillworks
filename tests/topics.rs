mod common;

use cillworks::cli::{FAILED, OK};
use cillworks::topics::{self, TOPICS};
use common::run;

#[test]
fn every_topic_has_something_to_say() {
    assert!(TOPICS.len() >= 10);
    for t in TOPICS {
        assert!(!t.summary.is_empty() && t.body.len() > 200, "{}", t.name);
        assert!(!t.body.contains("  "), "{}: doubled space", t.name);
        assert!(topics::find(&t.name.to_uppercase()).is_some());
    }
    assert!(topics::find("weather").is_none());
}

#[test]
fn the_files_topic_names_every_key_the_reader_takes() {
    let files = topics::find("files").unwrap().body;
    for key in [
        "leak_head",
        "gate_paddle_delay",
        "culvert",
        "per_boat",
        "feeder_loss",
        "draw_off",
        "extra",
        "batter_from",
    ] {
        assert!(files.contains(key), "{key}");
    }
}

#[test]
fn wrapping_keeps_every_word() {
    let text = "one two three four five six seven eight nine ten";
    let w = topics::wrap(text, 14);
    assert!(w.lines().all(|l| l.len() <= 14), "{w}");
    assert_eq!(w.split_whitespace().collect::<Vec<_>>().join(" "), text);
    assert_eq!(topics::wrap("", 10), "\n");
}

#[test]
fn the_explain_command() {
    let r = run(&["explain"]);
    assert_eq!(r.code, OK);
    assert_eq!(r.out.lines().count(), TOPICS.len());
    assert!(r.out.starts_with("lockful "));
    let r = run(&["explain", "ponds"]);
    assert!(
        r.out
            .starts_with("ponds: side ponds and what they save\n\n"),
        "{}",
        r.out
    );
    assert!(r.out.contains("2/(n+2)"));
    assert!(r.out.lines().all(|l| l.len() <= 78));
    let r = run(&["explain", "weather"]);
    assert_eq!(r.code, FAILED);
    assert!(
        r.err
            .contains("no topic \"weather\"; there are lockful, ponds"),
        "{}",
        r.err
    );
}

#[test]
fn every_command_with_a_model_has_a_note() {
    for name in [
        "capacity",
        "yield",
        "demand",
        "soundings",
        "boats",
        "staircases",
        "leaks",
    ] {
        assert!(topics::find(name).is_some(), "{name}");
    }
}
