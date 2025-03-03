use cillworks::paddlegear::{self, Board, Gear, COMFORTABLE};

fn board() -> Board {
    Board {
        width: 0.45,
        height: 0.45,
        friction: 0.5,
        weight: 400.0,
        centre: -0.6,
    }
}

fn gear(ratio: f64) -> Gear {
    Gear {
        pinion: 0.04,
        ratio,
        efficiency: 0.7,
        handle: 0.25,
    }
}

#[test]
fn the_head_across_a_board() {
    // ground paddle low in the culvert, chamber empty: the whole rise and more
    assert!((paddlegear::head(2.4, 0.0, -0.6) - 2.4).abs() < 1e-12);
    // with the chamber half full the board is pressed by the difference
    assert!((paddlegear::head(2.4, 1.2, -0.6) - 1.2).abs() < 1e-12);
    // a gate paddle above the chamber water feels the depth above it alone
    assert!((paddlegear::head(2.4, 0.3, 1.0) - 1.4).abs() < 1e-12);
    assert_eq!(paddlegear::head(2.4, 2.4, -0.6), 0.0);
    assert_eq!(paddlegear::head(0.5, 0.0, 1.0), 0.0);
}

#[test]
fn winding_a_ground_paddle() {
    let w = paddlegear::wind(&board(), &gear(4.0), 2.4, 0.0).unwrap();
    // 0.2 m2 under 2.4 m of head presses about 4.8 kN, half of it to friction
    assert!(
        (w.lift - (0.5 * 9806.65 * 2.4 * 0.2025 + 400.0)).abs() < 1e-6,
        "{}",
        w.lift
    );
    let want = w.lift * 0.04 / 4.0 / 0.7 / 0.25;
    assert!((w.effort - want).abs() < 1e-9);
    assert!(w.effort < COMFORTABLE, "{}", w.effort);
    // 0.45 m of rack on a 40 mm pinion through a 4 to 1 gear
    assert!((w.turns - 0.45 / (2.0 * std::f64::consts::PI * 0.04) * 4.0).abs() < 1e-9);
    assert!(w.turns > 7.0 && w.turns < 7.5, "{}", w.turns);
    // a 3 to 1 gear leaves it heavy
    let three = paddlegear::wind(&board(), &gear(3.0), 2.4, 0.0).unwrap();
    assert!(three.effort > COMFORTABLE, "{}", three.effort);
}

#[test]
fn a_direct_drive_is_heavy_and_quick() {
    let direct = paddlegear::wind(&board(), &gear(1.0), 2.4, 0.0).unwrap();
    let geared = paddlegear::wind(&board(), &gear(4.0), 2.4, 0.0).unwrap();
    assert!(direct.effort > COMFORTABLE);
    assert!((direct.effort / geared.effort - 4.0).abs() < 1e-9);
    assert!(direct.turns < geared.turns);
    // the fitter is asked for the half ratio that brings it within reach
    let r = paddlegear::ratio_for(direct.lift, &gear(1.0), COMFORTABLE);
    assert_eq!(r, 4.0);
    let refit = paddlegear::wind(&board(), &gear(r), 2.4, 0.0).unwrap();
    assert!(refit.effort <= COMFORTABLE);
    // or the boater waits for the head to fall
    let h = paddlegear::manageable_head(&board(), &gear(1.0), COMFORTABLE);
    let then = paddlegear::wind(&board(), &gear(1.0), h - 0.6, -0.6 + 0.0).unwrap();
    assert!((then.effort - COMFORTABLE).abs() < 1e-6, "{}", then.effort);
    assert!(h < 2.4 && h > 0.0);
}

#[test]
fn gear_and_boards_that_will_not_wind() {
    let mut g = gear(3.0);
    g.efficiency = 0.0;
    assert!(paddlegear::wind(&board(), &g, 2.0, 0.0)
        .unwrap_err()
        .to_string()
        .starts_with("paddle gear: "));
    let mut b = board();
    b.width = 0.0;
    assert!(paddlegear::wind(&b, &gear(3.0), 2.0, 0.0).is_err());
    assert!((paddlegear::kilograms_force(9.806_65) - 1.0).abs() < 1e-12);
}
