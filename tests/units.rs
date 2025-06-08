use cillworks::units::{self, Kind};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

#[test]
fn lengths_in_every_unit() {
    for (text, want) in [
        ("72 ft", 21.9456),
        ("72ft", 21.9456),
        ("7ft 2in", 2.1844),
        ("7' 2\"", 2.1844),
        ("2.1", 2.1),
        ("2100 mm", 2.1),
        ("1.5 km", 1500.0),
        ("3 yd", 2.7432),
        ("1 mile", 1609.344),
        ("-6 in", -0.1524),
        ("-1ft 6in", -0.4572),
    ] {
        let got = units::parse(text, Kind::Length).unwrap();
        assert!(close(got, want), "{text}: {got} not {want}");
    }
}

#[test]
fn volumes_and_flows_as_canal_records_keep_them() {
    let gal = units::parse("19,000 gal", Kind::Volume).unwrap();
    assert!(close(gal, 86.375_71), "{gal}");
    assert!(close(units::parse("2 Ml", Kind::Volume).unwrap(), 2000.0));
    assert!(close(units::parse("2 ML", Kind::Volume).unwrap(), 2000.0));
    assert!(close(units::parse("400 l", Kind::Volume).unwrap(), 0.4));
    assert!(close(
        units::parse("100 ft3", Kind::Volume).unwrap(),
        2.831_684_659_2
    ));
    // a millilitre is never what a canal means, so it is refused rather than guessed
    assert!(units::parse("2 ml", Kind::Volume).is_err());

    assert!(close(units::parse("250 l/s", Kind::Flow).unwrap(), 0.25));
    assert!(close(units::parse("8.64 Ml/d", Kind::Flow).unwrap(), 0.1));
    assert!(close(units::parse("360 m3/h", Kind::Flow).unwrap(), 0.1));
    assert!(close(
        units::parse("1 cusec", Kind::Flow).unwrap(),
        0.028_316_846_592
    ));
    assert!(close(
        units::parse("60 gal/min", Kind::Flow).unwrap(),
        units::GALLON
    ));
}

#[test]
fn durations_masses_and_areas() {
    assert!(close(units::parse("8 min", Kind::Duration).unwrap(), 480.0));
    assert!(close(
        units::parse("1.5 h", Kind::Duration).unwrap(),
        5400.0
    ));
    assert!(close(
        units::parse("2 days", Kind::Duration).unwrap(),
        172_800.0
    ));
    assert!(close(units::parse("25 t", Kind::Mass).unwrap(), 25_000.0));
    assert!(close(
        units::parse("1 ton", Kind::Mass).unwrap(),
        1_016.046_908_8
    ));
    assert!(close(units::parse("2 ha", Kind::Area).unwrap(), 20_000.0));
    assert!(close(
        units::parse("1 acre", Kind::Area).unwrap(),
        4_046.856_422_4
    ));
}

#[test]
fn what_is_not_a_quantity() {
    for (text, kind) in [
        ("", Kind::Length),
        ("ft", Kind::Length),
        ("72 furlongs", Kind::Length),
        ("7ft 2", Kind::Length),
        ("7ft -2in", Kind::Length),
        ("8 min", Kind::Length),
        ("1e999 m", Kind::Length),
        ("nan", Kind::Volume),
        ("12 l/s", Kind::Volume),
    ] {
        let err = units::parse(text, kind).unwrap_err();
        assert!(
            matches!(err, cillworks::Error::Unit { kind: k, .. } if k == kind),
            "{err:?}"
        );
        assert!(err.to_string().contains(kind.to_string().as_str()), "{err}");
    }
}

#[test]
fn printing() {
    assert_eq!(units::metres(2.1844), "2.18 m");
    assert_eq!(units::metres(-0.001), "0.00 m");
    assert_eq!(units::cubic_metres(86.4), "86 m3");
    assert_eq!(units::litres_a_second(0.2504), "250 l/s");
    assert_eq!(units::minutes(42.4), "42 s");
    assert_eq!(units::minutes(425.0), "7 min 05 s");
    assert_eq!(units::minutes(-3.0), "0 s");
    assert_eq!(units::tonnes(18_640.0), "18.6 t");
}

#[test]
fn errors_come_back_as_the_crate_error() {
    let err = units::parse("6 furlongs", Kind::Length).unwrap_err();
    assert_eq!(
        err,
        cillworks::Error::Unit {
            text: "6 furlongs".into(),
            kind: Kind::Length
        }
    );
    assert_eq!(
        err.to_string(),
        "\"6 furlongs\" is not a length; write it in m, mm, cm, km, ft, in, yd, mile"
    );
}

#[test]
fn forces() {
    assert!(close(units::parse("250 N", Kind::Force).unwrap(), 250.0));
    assert!(close(units::parse("1.5 kN", Kind::Force).unwrap(), 1500.0));
    assert!(close(units::parse("10 kgf", Kind::Force).unwrap(), 98.0665));
    assert!(close(
        units::parse("50 lbf", Kind::Force).unwrap(),
        222.411_080_8
    ));
    assert!(units::parse("50 kg", Kind::Force).is_err());
    assert_eq!(units::force(249.6), "250 N");
    assert_eq!(units::force(127_100.0), "127.1 kN");
}

#[test]
fn imperial_style() {
    use cillworks::units::Style;
    assert_eq!(units::feet_inches(2.1844), "7 ft 2 in");
    assert_eq!(units::feet_inches(0.3048 * 74.0), "74 ft");
    assert_eq!(units::feet_inches(0.15), "6 in");
    assert_eq!(units::feet_inches(-0.4572), "-1 ft 6 in");
    assert_eq!(units::feet_inches(-0.001), "0 in");
    assert_eq!(Style::Imperial.volume(107.0), "23500 gal");
    assert_eq!(Style::Metric.volume(107.0), "107 m3");
    assert_eq!(Style::default().length(2.0), "2.00 m");
    assert_eq!(Style::Imperial.length(2.0), "6 ft 7 in");
}

#[test]
fn every_kind_lists_its_units_and_reads_each() {
    for kind in [
        Kind::Length,
        Kind::Area,
        Kind::Volume,
        Kind::Flow,
        Kind::Duration,
        Kind::Mass,
        Kind::Force,
    ] {
        let shown = kind.units();
        assert!(!shown.is_empty(), "{kind}");
        // the base unit is first and reads as one
        assert!(
            close(units::parse(&format!("1 {}", shown[0]), kind).unwrap(), 1.0),
            "{kind}"
        );
        for u in shown {
            assert!(units::parse(&format!("2 {u}"), kind).is_ok(), "{kind} {u}");
        }
    }
    let err = units::parse("6 bananas", Kind::Flow)
        .unwrap_err()
        .to_string();
    assert!(
        err.ends_with("write it in m3/s, l/s, m3/h, m3/d, Ml/d, ft3/s, gal/min, gal/d"),
        "{err}"
    );
}

#[test]
fn counting() {
    assert_eq!(units::count(1, "lock"), "1 lock");
    assert_eq!(units::count(0, "lock"), "0 locks");
    assert_eq!(units::count(12, "pound"), "12 pounds");
}
