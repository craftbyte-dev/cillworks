use cillworks::passage::Direction;
use cillworks::traffic::{self, SUMMER};

#[test]
fn times_of_day() {
    assert_eq!(traffic::clock("08:45"), Some(31_500.0));
    assert_eq!(traffic::clock(" 8:45:30 "), Some(31_530.0));
    assert_eq!(traffic::clock("00:00"), Some(0.0));
    for bad in ["24:00", "8", "8:60", "08:45:61", "a:b", "08::45", "008:00"] {
        assert_eq!(traffic::clock(bad), None, "{bad}");
    }
    assert_eq!(traffic::time_of_day(31_500.0), "08:45");
    assert_eq!(traffic::time_of_day(86_400.0 + 900.0), "+1 00:15");
    assert_eq!(traffic::time_of_day(-5.0), "00:00");
}

#[test]
fn boats_by_kind_or_size() {
    let b = traffic::boat("Kingfisher", "Narrowboat").unwrap();
    assert_eq!(b.name, "Kingfisher");
    assert!((b.length - 21.34).abs() < 1e-12);
    let b = traffic::boat("Odd Job", "57ft x 6ft 10in x 2ft").unwrap();
    assert!((b.length - 17.3736).abs() < 1e-9);
    assert!((b.beam - 2.0828).abs() < 1e-9);
    assert!((b.draught - 0.6096).abs() < 1e-9);
    let err = traffic::boat("Ghost", "galleon").unwrap_err().to_string();
    assert!(err.contains("neither a kind of boat"), "{err}");
    let err = traffic::boat("Ghost", "57ft x 7 bananas x 2ft")
        .unwrap_err()
        .to_string();
    assert!(err.contains("Ghost: beam"), "{err}");
    assert!(traffic::boat("Flat", "57ft x 7ft x 0ft").is_err());
    assert_eq!(traffic::direction("UP"), Some(Direction::Up));
    assert_eq!(traffic::direction("d"), Some(Direction::Down));
    assert_eq!(traffic::direction("sideways"), None);
}

#[test]
fn reading_a_log_of_arrivals() {
    let text = "time,name,boat,direction\n\
                # a quiet morning\n\
                09:15,Second,cruiser,up\n\
                08:10,First,narrowboat,down\n\
                \n\
                10:00,Third,60ft x 7ft x 2ft,u\n";
    let a = traffic::parse(text).unwrap();
    assert_eq!(a.len(), 3);
    assert_eq!(a[0].boat.name, "First");
    assert_eq!(a[0].direction, Direction::Down);
    assert_eq!(a[1].at, 33_300.0);
    assert_eq!(a[2].direction, Direction::Up);
}

#[test]
fn a_bad_log_says_where() {
    let head = "time,name,boat,direction\n";
    for (body, want) in [
        (
            "08:10,First,narrowboat\n",
            "line 2: wanted 4 cells, found 3",
        ),
        (
            "8 o'clock,First,narrowboat,down\n",
            "line 2: \"8 o'clock\" is not a time",
        ),
        ("08:10,First,narrowboat,sideways\n", "neither up nor down"),
        ("08:10,First,yacht,down\n", "line 2: First: \"yacht\""),
    ] {
        let err = traffic::parse(&format!("{head}{body}"))
            .unwrap_err()
            .to_string();
        assert!(err.contains(want), "{err}");
    }
    let err = traffic::parse("08:10,First,narrowboat,down\n")
        .unwrap_err()
        .to_string();
    assert!(err.contains("header"), "{err}");
}

#[test]
fn a_made_up_summer_day() {
    assert!((SUMMER.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    let day = traffic::summer_day(60, 50, 7);
    assert_eq!(day.len(), 60);
    assert!(day.windows(2).all(|w| w[0].at <= w[1].at));
    assert!(day
        .iter()
        .all(|a| a.at >= 8.0 * 3600.0 && a.at < 19.0 * 3600.0));
    let down = day
        .iter()
        .filter(|a| a.direction == Direction::Down)
        .count();
    assert!(down > 15 && down < 45, "{down}");
    // the same seed makes the same day, another seed another
    assert_eq!(day, traffic::summer_day(60, 50, 7));
    assert_ne!(day, traffic::summer_day(60, 50, 8));
    assert!(traffic::summer_day(20, 100, 1)
        .iter()
        .all(|a| a.direction == Direction::Down));
}
