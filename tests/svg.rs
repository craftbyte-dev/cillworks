use cillworks::spec;
use cillworks::svg::{self, Canvas, Scale};

const FLIGHT: &str = r#"
name = "Drawn & quartered"

[chamber]
length = "74 ft"
width = "7 ft 6 in"

[pound]
bed = "5 m"
depth = "4 ft"

[top]
name = "Summit"
length = "2 km"
level = "100 m"

[[lock]]
name = "Lock 1"
below = { name = "Middle", length = "200 m", level = "97.8 m" }

[[lock]]
name = "Stair top"

[[lock]]
name = "Stair foot"
below = { name = "Bottom", length = "1 km", level = "93.4 m" }
"#;

#[test]
fn a_scale_maps_values_to_pixels() {
    let s = Scale {
        from: (0.0, 10.0),
        to: (100.0, 200.0),
    };
    assert_eq!(s.at(5.0), 150.0);
    assert_eq!(s.at(-10.0), 0.0);
    let flipped = Scale {
        from: (90.0, 100.0),
        to: (400.0, 50.0),
    };
    assert_eq!(flipped.at(100.0), 50.0);
    let flat = Scale {
        from: (3.0, 3.0),
        to: (0.0, 10.0),
    };
    assert_eq!(flat.at(3.0), 5.0);
}

#[test]
fn a_canvas_writes_plain_svg() {
    let mut c = Canvas::new(100.0, 50.0);
    c.line(0.0, 0.0, 10.0, 10.0, "stroke=\"black\"");
    c.rect(1.0, 2.0, -3.0, 4.0, "");
    c.polyline(&[(0.0, 1.0), (2.0, 3.0)], "stroke=\"red\"");
    c.text(5.0, 5.0, "a < b & c", "");
    let doc = c.finish("A \"test\"");
    assert!(
        doc.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\"")
    );
    assert!(doc.contains("<title>A &quot;test&quot;</title>"));
    assert!(doc.contains("width=\"0.0\" height=\"4.0\""));
    assert!(doc.contains("points=\"0.0,1.0 2.0,3.0\""));
    assert!(doc.contains(">a &lt; b &amp; c</text>"));
    assert!(doc.ends_with("</svg>\n"));
}

#[test]
fn the_long_section() {
    let f = spec::parse(FLIGHT).unwrap();
    let doc = svg::long_section(&f);
    assert!(doc.contains("<title>Drawn &amp; quartered in long section</title>"));
    // a chamber for each lock, and every pound and lock named
    assert_eq!(doc.matches("fill=\"#e8e8e8\"").count(), 3);
    for name in [
        "Summit",
        "Middle",
        "Bottom",
        "Lock 1",
        "Stair top",
        "Stair foot",
    ] {
        assert!(doc.contains(&format!(">{name}</text>")), "{name}");
    }
    assert_eq!(doc.matches(">staircase</text>").count(), 1);
    assert!(doc.contains("3 locks falling 6.60 m"));
    // the drawing stays on its page
    for cap in doc.split(" x=\"").skip(1) {
        let v: f64 = cap.split('"').next().unwrap().parse().unwrap();
        assert!((0.0..=900.0).contains(&v), "{v}");
    }
}

#[test]
fn a_day_on_a_time_and_distance_chart() {
    use cillworks::passage::Direction;
    use cillworks::schedule::{self, Arrival, Settings};
    let f = spec::parse(FLIGHT).unwrap();
    let boat = cillworks::boat::Boat::of_kind("short narrowboat").unwrap();
    let arrivals: Vec<Arrival> = (0..4)
        .map(|k| Arrival {
            boat: boat.clone(),
            direction: if k % 2 == 0 {
                Direction::Down
            } else {
                Direction::Up
            },
            at: 9.0 * 3600.0 + k as f64 * 600.0,
        })
        .collect();
    let day = schedule::run(&f, &arrivals, Settings::default()).unwrap();
    let doc = svg::day_chart(&f, &day);
    assert!(doc.contains("<title>A day at Drawn &amp; quartered</title>"));
    assert_eq!(doc.matches("<polyline").count(), 4);
    assert_eq!(doc.matches("stroke=\"#c0392b\"").count(), 2);
    assert!(doc.contains(">09:00</text>"));
    // the staircase is one place to queue, named by its top chamber
    assert!(doc.contains(">Stair top</text>") && !doc.contains(">Stair foot</text>"));
}

#[test]
fn a_season_and_a_fill_charted() {
    use cillworks::season::{usual_restrictions, Day};
    let days: Vec<Day> = (0..30)
        .map(|k| Day {
            day: format!("2025-07-{:02}", k + 1),
            stored: 1.0 - k as f64 / 40.0,
            restriction: None,
            boats: 50.0,
            wanted: 4000.0,
            delivered: 4000.0,
            summit_down: 0.0,
        })
        .collect();
    let doc = svg::season_chart("Dry July", &days, &usual_restrictions());
    assert!(doc.contains("<title>Dry July</title>"));
    assert_eq!(doc.matches("stroke-dasharray").count(), 3);
    assert!(doc.contains(">restricted hours</text>"));
    assert!(doc.contains(">2025-07-01</text>") && doc.contains(">2025-07-30</text>"));
    let f = spec::parse(FLIGHT).unwrap();
    let lock = &f.steps[0].lock;
    let run = cillworks::filling::fill(&lock.chamber, &lock.top_paddles, 0.03, 0.5).unwrap();
    let doc = svg::fill_chart("Lock 1", &run, lock.chamber.rise);
    assert_eq!(doc.matches("<polyline").count(), 2);
    assert!(doc.contains(">0 min</text>") && doc.contains(">4 min</text>"));
    assert!(doc.contains(">level, to 2.20 m</text>"));
}
