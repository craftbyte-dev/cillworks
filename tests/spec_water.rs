use cillworks::spec;

const FLIGHT: &str = r#"
name = "Summit flight"

[chamber]
length = "72 ft"
width = "7 ft"

[pound]
bed = "5 m"
depth = "4 ft"

[top]
name = "Summit"
length = "6 km"
level = "150 m"

[[lock]]
name = "Top lock"
leak = "5 l/s"
below = { name = "Below", length = "3 km", level = "147.8 m" }
"#;

const WATER: &str = r#"
[summit]
boats = 60
shares = [0.6, 0.4]
per_boat = 0.55
lining = "clay loam"
streams = "4 l/s"

[[summit.end]]
name = "West top lock"
lockful = "95 m3"
rise = "2.0 m"
leak = "3 l/s"

[[summit.pump]]
flow = "30 l/s"
head = "14 m"
hours = 8

[[reservoir]]
name = "Moor reservoir"
curve = [["200 m", "0 m3"], ["205 m", "250000 m3"], ["210 m", "700000 m3"]]
draw_off = "201 m"
catchment = "4 km2"
runoff = 0.45
compensation = "5 l/s"
feeder = "0.2 m3/s"
feeder_loss = 0.15
full = 0.8
"#;

#[test]
fn a_flight_without_water() {
    let f = spec::read(FLIGHT).unwrap();
    assert!(f.water.is_none());
    assert_eq!(f.flight.steps.len(), 1);
}

#[test]
fn a_flight_with_its_summit_and_reservoir() {
    let text = format!("{FLIGHT}{WATER}");
    let f = spec::read(&text).unwrap();
    let w = f.water.unwrap();
    assert_eq!(w.summit.ends.len(), 2);
    // the flight's top lock is the first end
    assert_eq!(w.summit.ends[0].name, "Top lock");
    assert!((w.summit.ends[0].leak.flow - 0.005).abs() < 1e-12);
    assert!((w.summit.ends[1].lockful - 95.0).abs() < 1e-12);
    assert!((w.summit.lining - 0.02).abs() < 1e-12);
    assert!((w.summit.streams - 0.004).abs() < 1e-12);
    assert_eq!(w.summit.pumps.len(), 1);
    assert_eq!(w.summit.pumps[0].hours, 8.0);
    assert_eq!(w.summit.pumps[0].efficiency, 0.65);
    assert_eq!(w.plan.ends, vec![0.6, 0.4]);
    assert_eq!(w.plan.per_boat, 0.55);
    assert_eq!(w.plan.restrictions.len(), 3);
    let r = &w.reservoirs[0];
    assert_eq!(r.catchment, 4.0e6);
    assert_eq!(r.curve[2], (210.0, 700_000.0));
    // four fifths of the usable water: 50,000 dead below the draw off
    assert!(
        (w.start[0] - (50_000.0 + 0.8 * 650_000.0)).abs() < 1e-6,
        "{}",
        w.start[0]
    );
}

#[test]
fn defaults_for_a_bare_summit() {
    let text = format!("{FLIGHT}\n[summit]\n");
    let w = spec::read(&text).unwrap().water.unwrap();
    assert_eq!(w.plan.boats, 40.0);
    assert_eq!(w.plan.ends, vec![1.0]);
    assert!((w.summit.lining - 0.005).abs() < 1e-12);
    assert!(w.reservoirs.is_empty());
    let text = format!("{FLIGHT}\n[summit]\nlining = \"8 mm\"\n");
    assert!((spec::read(&text).unwrap().water.unwrap().summit.lining - 0.008).abs() < 1e-12);
}

#[test]
fn water_that_will_not_read() {
    for (bad, want) in [
        (
            WATER.replace("catchment = \"4 km2\"", "catchment = \"4 km\""),
            "Moor reservoir: catchment",
        ),
        (
            WATER.replace("[\"205 m\", \"250000 m3\"]", "[\"205 m\", \"800000 m3\"]"),
            "must rise",
        ),
        (
            WATER.replace("lockful = \"95 m3\"", "lockful = \"95 m\""),
            "West top lock: lockful",
        ),
        (
            WATER.replace("[summit]", "[summit]\nsails = 2"),
            "unknown field `sails`",
        ),
    ] {
        let err = spec::read(&format!("{FLIGHT}{bad}"))
            .unwrap_err()
            .to_string();
        assert!(err.contains(want), "{want}: {err}");
    }
    let only = WATER.split("[[reservoir]]").nth(1).unwrap();
    let err = spec::read(&format!("{FLIGHT}[[reservoir]]{only}"))
        .unwrap_err()
        .to_string();
    assert!(err.contains("need a [summit]"), "{err}");
}

#[test]
fn a_canals_own_restrictions() {
    let text = format!(
        "{FLIGHT}{WATER}\n[[summit.restriction]]\nname = \"weekends only\"\nbelow = 0.5\nboats = 0.3\nper_boat = 0.8\n\n[[summit.restriction]]\nname = \"shut\"\nbelow = 0.2\nboats = 0.0\n"
    );
    let text = text.replace(
        "[[reservoir]]",
        "[[summit.restriction]]\nname = \"early\"\nbelow = 0.7\nboats = 0.9\n\n[[reservoir]]",
    );
    let w = spec::read(&text).unwrap().water.unwrap();
    let names: Vec<&str> = w
        .plan
        .restrictions
        .iter()
        .map(|r| r.name.as_str())
        .collect();
    assert_eq!(names, ["early", "weekends only", "shut"]);
    assert_eq!(w.plan.restrictions[0].per_boat, 1.0);
    assert_eq!(w.plan.restrictions[1].per_boat, 0.8);
    let bad = format!("{FLIGHT}{WATER}").replace(
        "[[reservoir]]",
        "[[summit.restriction]]\nname = \"odd\"\nbelow = 1.5\nboats = 0.5\n\n[[reservoir]]",
    );
    let err = spec::read(&bad).unwrap_err().to_string();
    assert!(
        err.contains("restriction odd: below, boats and per_boat are shares"),
        "{err}"
    );
    assert!(cillworks::topics::find("files")
        .unwrap()
        .body
        .contains("[[summit.restriction]]"));
}
