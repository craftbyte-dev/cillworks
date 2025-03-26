use cillworks::losses::Leak;
use cillworks::pound::Pound;
use cillworks::summit::{self, BackPump, End, Summit};

fn end(name: &str) -> End {
    End {
        name: name.into(),
        lockful: 100.0,
        rise: 2.0,
        leak: Leak {
            flow: 0.01,
            head: 2.0,
        },
    }
}

fn summit() -> Summit {
    Summit {
        pound: Pound::new("Summit", 8000.0, 6.0, 1.4),
        ends: vec![end("East"), end("West")],
        streams: 0.005,
        lining: 0.005,
        pumps: vec![],
    }
}

#[test]
fn a_summer_day_at_the_summit() {
    let s = summit();
    let b = s.balance(&[40.0, 30.0], 0.6, 4.0).unwrap();
    // 70 boats at 0.6 lockfuls of 100 m3
    assert_eq!(b.lockage, vec![2400.0, 1800.0]);
    // two top locks leaking 10 l/s each
    assert!((b.leakage - 1728.0).abs() < 1e-9);
    assert!((b.streams - 432.0).abs() < 1e-9);
    assert!(b.seepage > 0.0 && b.evaporation > 0.0);
    let total = 4200.0 + b.leakage + b.seepage + b.evaporation;
    assert!((b.out() - total).abs() < 1e-9);
    assert!((b.wanted() - (total - 432.0)).abs() < 1e-9);
    // the leaks are a third or more of what the boats take: worth mending
    assert!(b.leakage > 0.35 * 4200.0);
}

#[test]
fn back_pumps_lift_some_of_it_back() {
    let pump = BackPump {
        flow: 0.03,
        head: 12.0,
        efficiency: 0.6,
        hours: 10.0,
    };
    assert!((pump.daily() - 1080.0).abs() < 1e-9);
    // 9.81 kN/m3 * 0.03 * 12 / 0.6 is some 5.9 kW
    assert!((pump.power() - 5.884).abs() < 0.001, "{}", pump.power());
    assert!((pump.energy() - pump.power() * 10.0).abs() < 1e-12);
    let mut s = summit();
    let without = s.balance(&[40.0, 30.0], 0.6, 4.0).unwrap().wanted();
    s.pumps.push(pump);
    let with = s.balance(&[40.0, 30.0], 0.6, 4.0).unwrap();
    assert!((without - with.wanted() - 1080.0).abs() < 1e-6);
    assert!(with.energy > 50.0);
    // a quiet winter's day can need nothing from the feeders
    s.streams = 0.2;
    assert_eq!(s.balance(&[2.0, 1.0], 1.0, 0.5).unwrap().wanted(), 0.0);
}

#[test]
fn lockfuls_a_boat() {
    assert!((summit::per_boat(3000.0, 100.0, 60) - 0.5).abs() < 1e-12);
    assert_eq!(summit::per_boat(3000.0, 100.0, 0), 0.0);
    assert_eq!(summit::per_boat(3000.0, 0.0, 10), 0.0);
}

#[test]
fn summits_that_cannot_be_worked() {
    let s = summit();
    assert!(s
        .balance(&[1.0], 0.5, 1.0)
        .unwrap_err()
        .to_string()
        .contains("2 ends and 1 counts"));
    let mut s = summit();
    s.ends.clear();
    assert!(s.check().unwrap_err().to_string().starts_with("summit: "));
    let mut s = summit();
    s.ends[1].lockful = 0.0;
    assert!(s.check().unwrap_err().to_string().contains("West needs"));
    let mut s = summit();
    s.pumps.push(BackPump {
        flow: 0.03,
        head: 12.0,
        efficiency: 0.6,
        hours: 30.0,
    });
    assert!(s.check().is_err());
    let mut s = summit();
    s.streams = -1.0;
    assert!(s.check().is_err());
}
