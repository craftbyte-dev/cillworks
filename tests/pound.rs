use cillworks::pound::{Pound, Weir};

fn short() -> Pound {
    // a short pound in a flight: 60 m of 5 m bed, 1.2 m deep
    Pound::new("Pound 12", 60.0, 5.0, 1.2)
}

#[test]
fn the_section() {
    let p = short();
    assert!(p.check().is_ok());
    assert!((p.width_at(1.2) - 8.6).abs() < 1e-12);
    assert!((p.surface(1.2) - 516.0).abs() < 1e-9);
    // the trapezoid: (5 + 8.6) / 2 * 1.2 * 60
    assert!((p.volume_between(0.0, 1.2) - 489.6).abs() < 1e-9);
    assert_eq!(p.volume_between(1.0, 0.5), 0.0);
    assert_eq!(p.width_at(-1.0), 5.0);
}

#[test]
fn levels_after_taking_and_giving() {
    let mut p = short();
    p.extra = 120.0;
    for (from, v) in [(1.2, -100.0), (1.2, 40.0), (0.4, 250.0), (1.0, -0.0)] {
        let d = p.depth_after(from, v);
        let moved = if d >= from {
            p.volume_between(from, d)
        } else {
            -p.volume_between(d, from)
        };
        assert!((moved - v).abs() < 1e-6, "{from} {v}: {d}");
    }
    assert_eq!(p.depth_after(0.5, -1e6), 0.0);
    // a straight sided cut has no quadratic to solve
    let mut box_cut = short();
    box_cut.batter = 0.0;
    assert!((box_cut.depth_after(1.0, 30.0) - 1.1).abs() < 1e-12);
}

#[test]
fn a_lockful_from_a_short_pound() {
    let p = short();
    // a narrow lockful of 108 m3 drops 60 m of pound by about a fifth of a metre
    let drop = p.drop_for(108.0);
    assert!(drop > 0.19 && drop < 0.23, "{drop}");
    let long = Pound::new("Long pound", 3000.0, 5.0, 1.2);
    assert!(long.drop_for(108.0) < 0.005);
}

#[test]
fn the_bywash_spills_the_surplus() {
    let p = short();
    assert_eq!(p.spill(1.2), 0.0);
    // 0.1 m over a 3 m crest
    let q = p.spill(1.3);
    let want = 0.35 * 3.0 * (2.0 * 9.806_65_f64).sqrt() * 0.1_f64.powf(1.5);
    assert!((q - want).abs() < 1e-12);
    assert!(q > 0.1 && q < 0.2, "{q}");
    // left alone it spills back towards the crest, never below it
    let (d, spilt) = p.spill_for(1.3, 0.0, 3600.0);
    assert!(d > 1.2 && d < 1.21, "{d}");
    assert!((spilt - p.volume_between(d, 1.3)).abs() < 1e-6);
    // with a feed coming in it settles where the spill matches the feed
    let (d, _) = p.spill_for(1.2, 0.05, 6.0 * 3600.0);
    assert!((p.spill(d) - 0.05).abs() < 1e-3, "{}", p.spill(d));
    assert!(!p.floods(d));
    assert!(p.floods(1.7));
}

#[test]
fn what_cannot_be_a_pound() {
    let mut p = short();
    p.length = 0.0;
    p.bed = 0.0;
    p.batter = 0.0;
    p.bank = 1.0;
    p.weir = Some(Weir {
        length: 0.0,
        crest: 1.2,
        coefficient: 0.35,
    });
    let err = p.check().unwrap_err().to_string();
    assert!(err.starts_with("pound Pound 12: the length"), "{err}");
    for want in ["section", "bank", "weir"] {
        assert!(err.contains(want), "{err}");
    }
    let mut p = short();
    p.weir = None;
    assert_eq!(p.spill(2.0), 0.0);
}
