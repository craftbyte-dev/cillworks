use cillworks::losses::{self, Leak, LININGS};
use cillworks::pound::Pound;

fn pound() -> Pound {
    Pound::new("Top pound", 800.0, 5.0, 1.2)
}

#[test]
fn a_leak_grows_with_the_root_of_the_head() {
    let leak = Leak {
        flow: 0.01,
        head: 2.0,
    };
    assert!((leak.at(8.0) - 0.02).abs() < 1e-12);
    assert!((leak.at(2.0) - 0.01).abs() < 1e-12);
    assert_eq!(leak.at(0.0), 0.0);
    assert_eq!(
        Leak {
            flow: 0.01,
            head: 0.0
        }
        .at(2.0),
        0.0
    );
    // a 5 mm gap down a 2 m mitre under 2.4 m of head
    let q = losses::gap(0.005 * 2.0, 2.4, 0.6);
    assert!(q > 0.04 && q < 0.045, "{q}");
    assert_eq!(losses::gap(0.01, -1.0, 0.6), 0.0);
}

#[test]
fn seepage_and_evaporation() {
    let p = pound();
    let perimeter = 5.0 + 2.0 * 1.2 * (1.0_f64 + 2.25).sqrt();
    assert!((losses::wetted(&p, 1.2) - perimeter).abs() < 1e-12);
    // puddled clay over 800 m: some 34 m3 a day
    let clay = losses::lining("Puddled clay").unwrap();
    let s = losses::seepage(&p, 1.2, clay) * 86_400.0;
    assert!((s - perimeter * 800.0 * 0.005).abs() < 1e-6, "{s}");
    // 4 mm a day off 6880 m2 of water
    let e = losses::evaporation(&p, 1.2, 4.0) * 86_400.0;
    assert!((e - 6880.0 * 0.004).abs() < 1e-6, "{e}");
    assert!(losses::lining("tarmac").is_none());
    // the linings run from tight to leaky
    assert!(LININGS.windows(2).all(|w| w[0].1 < w[1].1));
}

#[test]
fn the_losses_of_a_pound_add_up() {
    let p = pound();
    let leak = Leak {
        flow: 0.015,
        head: 2.2,
    };
    let l = losses::of_pound(&p, 1.2, leak, 2.2, 0.02, 3.0);
    assert!((l.leakage - 0.015).abs() < 1e-12);
    assert!((l.total() - (l.leakage + l.seepage + l.evaporation)).abs() < 1e-15);
    // a megalitre a day is 11.6 litres a second
    assert!((l.megalitres_a_day() - l.total() * 86_400.0 / 1000.0).abs() < 1e-9);
    assert!(
        l.megalitres_a_day() > 1.0 && l.megalitres_a_day() < 3.0,
        "{}",
        l.megalitres_a_day()
    );
}

#[test]
fn a_pound_falls_overnight() {
    let p = Pound::new("Short pound", 90.0, 5.0, 1.2);
    let leak = Leak {
        flow: 0.01,
        head: 2.4,
    };
    let fall = losses::overnight(&p, 1.2, leak, 2.4, 0.005, 0.0, 10.0);
    // 360 m3 out of a 90 m pound would be over half a metre; the easing head keeps it
    // a little under what the starting leak alone would take
    let naive = p.drop_for(0.01 * 36_000.0 + losses::seepage(&p, 1.2, 0.005) * 36_000.0);
    assert!(fall < naive && fall > 0.9 * naive, "{fall} {naive}");
    // a long pound hardly moves
    let long = Pound::new("Long pound", 5000.0, 5.0, 1.2);
    assert!(losses::overnight(&long, 1.2, leak, 2.4, 0.005, 0.0, 10.0) < 0.05);
}
