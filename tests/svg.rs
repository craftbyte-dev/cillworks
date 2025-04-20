use cillworks::spec;
use cillworks::svg::{self, Canvas, Scale};

const FLIGHT: &str = r#"
name = "Drawn & quartered"

[chamber]
length = "74 ft"
width = "7 ft"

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
