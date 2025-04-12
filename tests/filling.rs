use cillworks::chamber::Chamber;
use cillworks::filling::{self, Paddle};

fn narrow() -> Chamber {
    Chamber::new("Narrow", 22.0, 2.3, 2.4)
}

#[test]
fn a_paddle_dropped_open_matches_the_orifice_law() {
    let c = narrow();
    let p = Paddle::ground("ground", 0.15, 0.65, 0.0);
    let run = filling::fill(&c, &[p], 0.02, 0.1).unwrap();
    let want = filling::orifice_time(c.mean_area(), 0.15, 0.65, 2.4, 0.02);
    assert!((run.time - want).abs() < 0.2, "{} {}", run.time, want);
    // and emptying the same way takes as long
    let back = filling::empty(&c, &[Paddle::ground("tail", 0.15, 0.65, 0.0)], 0.02, 0.1).unwrap();
    assert!((back.time - want).abs() < 0.2, "{}", back.time);
    // a narrow lock fills in a few minutes
    assert!(run.time > 120.0 && run.time < 600.0, "{}", run.time);
}

#[test]
fn winding_slowly_takes_longer_and_softens_the_surge() {
    let c = narrow();
    let quick = filling::fill(&c, &[Paddle::ground("p", 0.15, 0.65, 0.0)], 0.02, 0.1).unwrap();
    let slow = filling::fill(&c, &[Paddle::ground("p", 0.15, 0.65, 60.0)], 0.02, 0.1).unwrap();
    assert!(slow.time > quick.time);
    // winding over a minute costs about half a minute
    assert!(
        (slow.time - quick.time - 30.0).abs() < 8.0,
        "{} {}",
        slow.time,
        quick.time
    );
    assert!(slow.peak_flow < quick.peak_flow);
    assert!(slow.peak_rate < quick.peak_rate);
    // the level only ever rises, and the flow peaks then tails away
    let s = &slow.samples;
    assert!(s.windows(2).all(|w| w[1].level >= w[0].level));
    assert_eq!(s[0].level, 0.0);
    assert!(s.last().unwrap().flow < 0.25 * slow.peak_flow);
}

#[test]
fn two_paddles_fill_in_half_the_time() {
    let c = narrow();
    let one = filling::fill(&c, &[Paddle::ground("a", 0.12, 0.7, 0.0)], 0.02, 0.05).unwrap();
    let both = [
        Paddle::ground("a", 0.12, 0.7, 0.0),
        Paddle::ground("b", 0.12, 0.7, 0.0),
    ];
    let two = filling::fill(&c, &both, 0.02, 0.05).unwrap();
    assert!(
        (two.time - one.time / 2.0).abs() < 0.5,
        "{} {}",
        two.time,
        one.time
    );
}

#[test]
fn a_gate_paddle_opened_too_soon_is_noticed() {
    let c = narrow();
    let ground = Paddle::ground("ground", 0.12, 0.65, 20.0);
    let mut gate = Paddle::ground("gate paddle", 0.12, 0.65, 20.0);
    gate.outlet = 1.2;
    let run = filling::fill(&c, &[ground.clone(), gate.clone()], 0.02, 0.1).unwrap();
    assert_eq!(run.warnings.len(), 1);
    assert!(
        run.warnings[0].starts_with("gate paddle opens with its outlet 1.20 m"),
        "{:?}",
        run.warnings
    );
    // drawn once the ground paddle has covered it, it is quiet
    gate.opens_at = 150.0;
    let run = filling::fill(&c, &[ground, gate], 0.02, 0.1).unwrap();
    assert!(run.warnings.is_empty(), "{:?}", run.warnings);
}

#[test]
fn what_cannot_be_worked() {
    let c = narrow();
    let p = Paddle::ground("p", 0.1, 0.6, 10.0);
    let err = |r: cillworks::Result<filling::Run>| r.unwrap_err().to_string();
    assert!(err(filling::fill(&c, &[], 0.02, 0.1)).contains("no paddles"));
    assert!(err(filling::fill(&c, &[p.clone()], 0.0, 0.1)).contains("margin"));
    assert!(err(filling::fill(&c, &[p.clone()], 0.02, 0.0)).contains("step"));
    let mut bad = p.clone();
    bad.cd = 1.4;
    assert!(err(filling::fill(&c, &[bad], 0.02, 0.1)).contains("paddle p needs"));
    let mut shut = p.clone();
    shut.opens_at = 1e9;
    assert!(err(filling::fill(&c, &[shut], 0.02, 1.0)).contains("in a day"));
    assert_eq!(p.opening(5.0), 0.05);
    assert_eq!(p.opening(30.0), 0.1);
}

#[test]
fn the_pull_on_a_boats_ropes() {
    let c = narrow();
    let mass = 20_000.0;
    let slow = filling::fill(&c, &[Paddle::ground("p", 0.15, 0.65, 90.0)], 0.02, 0.1).unwrap();
    let quick = filling::fill(&c, &[Paddle::ground("p", 0.15, 0.65, 10.0)], 0.02, 0.1).unwrap();
    let f_slow = filling::hawser(&c, &slow, mass);
    let f_quick = filling::hawser(&c, &quick, mass);
    // winding faster makes the flow grow faster and pulls harder
    assert!(f_quick > 4.0 * f_slow, "{f_quick} {f_slow}");
    // wound over a minute and a half it stays inside the guide
    let weight = mass * cillworks::units::GRAVITY;
    assert!(f_slow < weight * filling::HAWSER_LIMIT, "{f_slow}");
    // dQ/dt while winding is cd a sqrt(2gH) / winding: 0.65 * 0.15 * 6.86 / 10 s
    let want = mass * 0.65 * 0.15 * (2.0 * 9.806_65_f64 * 2.4).sqrt() / 10.0 / (2.3 * 1.2);
    assert!((f_quick - want).abs() < 0.05 * want, "{f_quick} {want}");
    // a heavier boat is pulled in proportion
    assert!((filling::hawser(&c, &quick, 2.0 * mass) - 2.0 * f_quick).abs() < 1e-6);
}
