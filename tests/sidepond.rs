use cillworks::chamber::{Batter, Chamber};
use cillworks::sidepond::{self, Pond};

fn broad() -> Chamber {
    Chamber::new("Broad", 22.0, 4.4, 3.0)
}

#[test]
fn ideal_ponds_save_n_over_n_plus_two() {
    let c = broad();
    for n in 1..=4 {
        let ponds = sidepond::ideal(&c, n);
        let s = sidepond::steady(&c, &ponds).unwrap();
        let want = sidepond::ideal_saving(n);
        assert!(
            (s.saving - want).abs() < 1e-6,
            "{n}: {} not {want}",
            s.saving
        );
        // what is saved from above is kept from below too
        assert!((s.from_upper - s.to_lower).abs() < 1e-6 * c.lockful());
    }
    assert!((sidepond::ideal_saving(2) - 0.5).abs() < 1e-12);
}

#[test]
fn ideal_ponds_settle_full_to_a_slice() {
    let c = broad();
    let ponds = sidepond::ideal(&c, 2);
    let s = sidepond::steady(&c, &ponds).unwrap();
    // three slices of 0.75 m: the top pond holds 2.25 to 1.5, the lower 1.5 to 0.75
    let slice = 0.75;
    assert!((ponds[0].floor - 2.0 * slice).abs() < 1e-12);
    assert!((ponds[1].floor - slice).abs() < 1e-12);
    assert!(
        (s.levels[0] - ponds[0].floor).abs() < 1e-6,
        "{:?}",
        s.levels
    );
    assert!(
        (s.levels[1] - ponds[1].floor).abs() < 1e-6,
        "{:?}",
        s.levels
    );
    assert!(s.cycles >= 2);
}

#[test]
fn a_small_pond_saves_less() {
    let c = broad();
    let mut ponds = sidepond::ideal(&c, 1);
    let full = sidepond::steady(&c, &ponds).unwrap().saving;
    ponds[0].area *= 0.5;
    let half = sidepond::steady(&c, &ponds).unwrap().saving;
    assert!(half < full && half > 0.0, "{half} {full}");
    // a pond set too low gives nothing back up the chamber
    ponds[0] = Pond {
        area: c.mean_area(),
        floor: 0.0,
        top: 0.4,
    };
    let low = sidepond::steady(&c, &ponds).unwrap();
    assert!(low.saving < 0.15, "{}", low.saving);
}

#[test]
fn meeting_levels_keeps_the_water() {
    let mut c = broad();
    c.batter = Some(Batter {
        from: 1.0,
        slope: 0.8,
    });
    let pond = Pond {
        area: 60.0,
        floor: 0.5,
        top: 2.6,
    };
    for (z, y) in [(3.0, 0.5), (3.0, 1.9), (0.2, 2.4), (1.2, 2.0), (0.0, 0.9)] {
        let (nz, ny) = sidepond::meet(&c, z, &pond, y);
        let chamber_gain = if nz >= z {
            c.volume_between(z, nz)
        } else {
            -c.volume_between(nz, z)
        };
        let pond_gain = pond.area * (ny - y);
        assert!(
            (chamber_gain + pond_gain).abs() < 1e-6,
            "{z} {y}: {nz} {ny}"
        );
        assert!(ny >= pond.floor - 1e-9 && ny <= pond.top + 1e-9);
    }
    // a pond already full to its walls stops taking water
    let (nz, ny) = sidepond::meet(&c, 3.0, &pond, 2.5);
    assert!((ny - 2.6).abs() < 1e-9 && nz > 2.6, "{nz} {ny}");
    // and one at its floor gives nothing to a chamber below it
    let (nz, ny) = sidepond::meet(&c, 0.1, &pond, 0.5);
    assert_eq!((nz, ny), (0.1, 0.5));
}

#[test]
fn ponds_that_cannot_be_worked() {
    let c = broad();
    let bad = |p: Pond| sidepond::steady(&c, &[p]).unwrap_err().to_string();
    assert!(sidepond::steady(&c, &[])
        .unwrap_err()
        .to_string()
        .contains("no ponds"));
    assert!(bad(Pond {
        area: 0.0,
        floor: 1.0,
        top: 2.0
    })
    .contains("no area"));
    assert!(bad(Pond {
        area: 50.0,
        floor: 2.0,
        top: 1.0
    })
    .contains("top below"));
    assert!(bad(Pond {
        area: 50.0,
        floor: 3.5,
        top: 4.0
    })
    .contains("wholly"));
}
