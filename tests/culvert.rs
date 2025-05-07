use cillworks::culvert::{self, Culvert};

#[test]
fn the_losses_of_a_brick_culvert() {
    let c = Culvert::new(8.0, 0.6, 0.6, 1);
    c.check().unwrap();
    assert!((c.area() - 0.36).abs() < 1e-12);
    assert!((c.diameter() - 0.6).abs() < 1e-12);
    let l = c.losses();
    assert_eq!(l.entry, culvert::SQUARE_ENTRY);
    assert!((l.friction - 0.03 * 8.0 / 0.6).abs() < 1e-12);
    assert_eq!(l.bends, culvert::BEND);
    assert_eq!(l.exit, 1.0);
    // a fully drawn paddle still narrows the jet
    assert!((l.paddle - (1.0 / 0.62 - 1.0_f64).powi(2)).abs() < 1e-12);
    let k = l.total();
    assert!((c.coefficient() - 1.0 / k.sqrt()).abs() < 1e-12);
    // most culverts pass between half and two thirds of what an ideal orifice would
    assert!(
        c.coefficient() > 0.5 && c.coefficient() < 0.7,
        "{}",
        c.coefficient()
    );
}

#[test]
fn a_paddle_half_drawn_costs_far_more() {
    assert!(culvert::paddle_loss(0.5) > 5.0 * culvert::paddle_loss(1.0));
    assert!(culvert::paddle_loss(0.25) > culvert::paddle_loss(0.5));
    assert_eq!(culvert::paddle_loss(0.0), culvert::paddle_loss(1e-3));
}

#[test]
fn a_rounded_entry_and_no_bends_pass_more() {
    let plain = Culvert::new(8.0, 0.6, 0.6, 2);
    let mut better = Culvert::new(8.0, 0.6, 0.6, 0);
    better.entry = culvert::ROUNDED_ENTRY;
    assert!(better.coefficient() > plain.coefficient());
    assert!(Culvert::new(0.0, 0.6, 0.6, 0).check().is_err());
}
