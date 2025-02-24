use cillworks::chamber::{Batter, Chamber};

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn narrow() -> Chamber {
    // a narrow lock: 72 ft by 7 ft 6 in, rising 7 ft
    Chamber::new("Narrow", 21.95, 2.29, 2.13)
}

#[test]
fn an_upright_chamber_takes_its_box() {
    let c = narrow();
    assert!(c.problems().is_empty());
    let want = 21.95 * 2.29 * 2.13;
    assert!(close(c.lockful(), want, 1e-9), "{}", c.lockful());
    // a narrow lock takes a little over 100 cubic metres, some 23,000 gallons
    assert!(c.lockful() > 100.0 && c.lockful() < 110.0);
    assert!(close(c.mean_area(), 21.95 * 2.29, 1e-9));
    assert!(close(c.volume_between(0.5, 1.5), 21.95 * 2.29, 1e-9));
    assert_eq!(c.volume_between(1.5, 0.5), 0.0);
    assert_eq!(c.width_at(2.0), 2.29);
}

#[test]
fn turf_sides_take_more_water() {
    let mut c = Chamber::new("Turf", 24.0, 4.3, 2.4);
    c.batter = Some(Batter {
        from: 0.9,
        slope: 1.5,
    });
    assert!(c.problems().is_empty());
    assert_eq!(c.width_at(0.5), 4.3);
    assert!(close(c.width_at(2.4), 4.3 + 2.0 * 1.5 * 1.5, 1e-12));
    // the box plus a triangle each side, 1.5 m high and 2.25 m deep
    let want = 24.0 * 4.3 * 2.4 + 2.0 * 24.0 * 0.5 * 1.5 * 2.25;
    assert!(close(c.lockful(), want, 1e-9), "{} {}", c.lockful(), want);
    // the parts add up to the whole, wherever they are split
    for split in [0.3, 0.9, 1.7] {
        let parts = c.volume_between(0.0, split) + c.volume_between(split, c.rise);
        assert!(close(parts, c.lockful(), 1e-9));
    }
    // and the lockful is what the surface areas integrate to
    let n = 2000;
    let dz = c.rise / n as f64;
    let sum: f64 = (0..n).map(|i| c.area_at((i as f64 + 0.5) * dz) * dz).sum();
    assert!(close(sum, c.lockful(), 1e-6), "{sum}");
    assert!(c.mean_area() > 24.0 * 4.3);
}

#[test]
fn the_cill_shortens_a_chamber_going_down() {
    let mut c = narrow();
    c.cill = 1.4;
    assert!(close(c.usable_length(), 20.55, 1e-12));
}

#[test]
fn what_cannot_be_a_chamber() {
    let mut c = narrow();
    c.length = 0.0;
    c.width = f64::NAN;
    c.rise = -1.0;
    c.depth = -0.1;
    let p = c.problems();
    assert_eq!(p.len(), 4, "{p:?}");
    assert!(p.iter().all(|s| s.starts_with("Narrow: ")));

    let mut c = narrow();
    c.cill = 30.0;
    assert!(c.problems()[0].contains("cill"));
    c.cill = 0.0;
    c.batter = Some(Batter {
        from: -1.0,
        slope: 1.0,
    });
    assert!(c.problems()[0].contains("batter"));
}

#[test]
fn check_gathers_every_problem() {
    assert!(narrow().check().is_ok());
    let mut c = narrow();
    c.width = 0.0;
    c.rise = 0.0;
    let err = c.check().unwrap_err();
    assert!(matches!(err, cillworks::Error::Chamber(_)));
    let text = err.to_string();
    assert!(text.starts_with("chamber Narrow: the width"), "{text}");
    assert!(text.contains("; Narrow: the rise"), "{text}");
}
