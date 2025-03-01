use cillworks::gates;
use cillworks::units::{GRAVITY, WATER};

#[test]
fn the_thrust_of_still_water() {
    let (f, at) = gates::thrust(2.0, 3.0, 0.0);
    assert!((f - 0.5 * WATER * GRAVITY * 2.0 * 9.0).abs() < 1e-6);
    assert!((at - 1.0).abs() < 1e-12, "{at}");
    // water both sides: the difference, acting lower than a third
    let (f2, at2) = gates::thrust(2.0, 3.0, 1.0);
    assert!((f2 - 0.5 * WATER * GRAVITY * 2.0 * 8.0).abs() < 1e-6);
    assert!(at2 > 1.0 && at2 < 1.5, "{at2}");
    assert_eq!(gates::thrust(2.0, 1.0, 1.0), (0.0, 0.0));
}

#[test]
fn a_mitre_of_one_in_three() {
    let angle = gates::one_in_three();
    assert!((angle - 18.434_948_8).abs() < 1e-6);
    let m = gates::mitre(4.27, angle, 3.6, 1.2).unwrap();
    assert!((m.leaf - 4.27 / 2.0 / angle.to_radians().cos()).abs() < 1e-12);
    // the leaves press on each other about one and a half times the water load
    let ratio = m.mitre / m.load;
    assert!((ratio - 1.0 / (2.0 * angle.to_radians().sin())).abs() < 1e-9);
    assert!(ratio > 1.5 && ratio < 1.6, "{ratio}");
    // each leaf is in compression, and the quoin takes more than the mitre
    assert!(m.compression > m.load);
    assert!(m.quoin > m.compression);
    // each leaf of a broad lock's lower gates carries some thirteen tonnes of water:
    // 0.5 rho g 2.25 (3.6^2 - 1.2^2)
    assert!((m.load - 127.1e3).abs() < 0.1e3, "{}", m.load);
}

#[test]
fn a_flatter_mitre_presses_harder() {
    let steep = gates::mitre(4.27, 30.0, 3.0, 0.0).unwrap();
    let flat = gates::mitre(4.27, 12.0, 3.0, 0.0).unwrap();
    assert!(flat.mitre > steep.mitre);
    assert!(flat.leaf < steep.leaf);
}

#[test]
fn gates_that_cannot_be_set() {
    for (width, angle, high, low, want) in [
        (0.0, 18.0, 2.0, 0.0, "width"),
        (4.0, 0.5, 2.0, 0.0, "will not hold"),
        (4.0, 60.0, 2.0, 0.0, "will not hold"),
        (4.0, 18.0, 1.0, 2.0, "deeper"),
        (4.0, 18.0, 1.0, -0.5, "deeper"),
    ] {
        let err = gates::mitre(width, angle, high, low)
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("gates: ") && err.contains(want), "{err}");
    }
}

#[test]
fn waiting_for_the_levels_to_make() {
    // a leaf 2.4 m wide with 1.5 m of water below and a 4 m beam
    let p = gates::push(2.4, 1.5, 0.05, 4.0);
    // five centimetres takes more than a boater can lean
    assert!(p > 400.0 && p < 700.0, "{p}");
    assert_eq!(gates::push(2.4, 1.5, 0.0, 4.0), 0.0);
    // a firm push of 250 N starts it at about two centimetres
    let dh = gates::openable(2.4, 1.5, 4.0, 250.0);
    assert!(dh > 0.015 && dh < 0.03, "{dh}");
    assert!((gates::push(2.4, 1.5, dh, 4.0) - 250.0).abs() < 1e-6);
    // a longer beam lets the gate go sooner
    assert!(gates::openable(2.4, 1.5, 5.0, 250.0) > dh);
}
