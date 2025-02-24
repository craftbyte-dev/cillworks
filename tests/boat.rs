use cillworks::boat::{Boat, KINDS};
use cillworks::chamber::Chamber;

#[test]
fn displacement_and_mass() {
    let b = Boat::new("Kestrel", 20.0, 2.0, 0.6, 0.8);
    assert!(b.problems().is_empty());
    assert!((b.displacement() - 19.2).abs() < 1e-12);
    assert!((b.mass() - 19_200.0).abs() < 1e-9);
    // a full length narrowboat weighs some twenty tonnes
    let nb = Boat::of_kind("Narrowboat").unwrap();
    assert!(
        nb.mass() > 18_000.0 && nb.mass() < 25_000.0,
        "{}",
        nb.mass()
    );
    // and a laden working boat far more
    let working = Boat::of_kind("working narrowboat").unwrap();
    assert!(working.mass() > 1.5 * nb.mass());
}

#[test]
fn every_kind_is_a_boat() {
    for row in KINDS {
        let b = Boat::of_kind(row.0).unwrap();
        assert!(b.problems().is_empty(), "{}", row.0);
        assert_eq!(b.name, row.0);
    }
    assert!(Boat::of_kind("galleon").is_none());
}

#[test]
fn fitting_a_narrow_lock() {
    let mut lock = Chamber::new("Lock 7", 21.95, 2.29, 2.13);
    lock.cill = 1.2;
    let nb = Boat::of_kind("narrowboat").unwrap();
    assert!(nb.misfits(&lock, false).is_empty());
    // the 70 ft boat comes up but must not come down on the cill
    let down = nb.misfits(&lock, true);
    assert_eq!(down.len(), 1, "{down:?}");
    assert!(down[0].contains("clear of the cill"));
    let short = Boat::of_kind("short narrowboat").unwrap();
    assert!(short.misfits(&lock, true).is_empty());

    let wide = Boat::of_kind("widebeam").unwrap();
    let why = wide.misfits(&lock, false);
    assert_eq!(why.len(), 1);
    assert!(why[0].contains("in the beam"), "{why:?}");

    lock.depth = 1.0;
    let working = Boat::of_kind("working narrowboat").unwrap();
    let why = working.misfits(&lock, false);
    assert!(why.iter().any(|w| w.contains("over the cill")), "{why:?}");
}

#[test]
fn what_cannot_be_a_boat() {
    let b = Boat::new("Odd", 0.0, -2.0, f64::INFINITY, 1.2);
    let p = b.problems();
    assert_eq!(p.len(), 4, "{p:?}");
    assert!(Boat::new("Full", 10.0, 2.0, 0.5, 1.0).problems().is_empty());
}

#[test]
fn check_gathers_every_problem() {
    assert!(Boat::of_kind("cruiser").unwrap().check().is_ok());
    let err = Boat::new("Odd", 0.0, 2.0, 0.5, 0.0).check().unwrap_err();
    assert!(matches!(err, cillworks::Error::Boat(_)));
    assert_eq!(
        err.to_string(),
        "boat Odd: the length must be more than nothing; Odd: the block coefficient must be above 0 and at most 1"
    );
}
