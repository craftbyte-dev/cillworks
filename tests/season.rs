use cillworks::losses::Leak;
use cillworks::pound::Pound;
use cillworks::reservoir::Reservoir;
use cillworks::season::{self, Plan, Weather};
use cillworks::summit::{End, Summit};

fn summit() -> Summit {
    let end = |name: &str| End {
        name: name.into(),
        lockful: 110.0,
        rise: 2.2,
        leak: Leak {
            flow: 0.008,
            head: 2.2,
        },
    };
    Summit {
        pound: Pound::new("Summit", 6000.0, 6.0, 1.4),
        ends: vec![end("North"), end("South")],
        streams: 0.0,
        lining: 0.005,
        pumps: vec![],
    }
}

fn reservoir() -> Reservoir {
    Reservoir {
        name: "Tarn".into(),
        curve: vec![(100.0, 0.0), (105.0, 300_000.0), (110.0, 800_000.0)],
        draw_off: 101.0,
        catchment: 3.0e6,
        runoff: 0.5,
        compensation: 0.0,
        feeder: 0.3,
        feeder_loss: 0.1,
    }
}

fn plan() -> Plan {
    Plan {
        boats: 60.0,
        ends: vec![0.5, 0.5],
        per_boat: 0.6,
        restrictions: season::usual_restrictions(),
        summit_draw: 0.15,
        stoppages: Vec::new(),
    }
}

fn dry(days: usize) -> Vec<Weather> {
    (0..days)
        .map(|d| Weather {
            day: format!("day {}", d + 1),
            rain: 0.0,
            evaporation: 4.0,
            boats: None,
        })
        .collect()
}

#[test]
fn a_dry_summer_brings_in_the_restrictions() {
    let days = season::run(&summit(), &[reservoir()], &[800_000.0], &dry(150), &plan()).unwrap();
    assert_eq!(days.len(), 150);
    assert!(days[0].restriction.is_none());
    assert!((days[0].stored - 1.0).abs() < 1e-9);
    // the storage only falls, and the restrictions come in in order
    assert!(days.windows(2).all(|w| w[1].stored <= w[0].stored + 1e-12));
    let tally = season::tally(&days);
    let names: Vec<&str> = tally.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names[..2],
        ["restricted hours", "four hours a day"],
        "{tally:?}"
    );
    // restricted, fewer boats come
    let restricted = days.iter().find(|d| d.restriction.is_some()).unwrap();
    assert!((restricted.boats - 48.0).abs() < 1e-9);
    assert!(restricted.wanted < days[0].wanted);
}

#[test]
fn rain_keeps_the_canal_open() {
    let mut wet = dry(150);
    for (k, w) in wet.iter_mut().enumerate() {
        if k % 3 == 0 {
            w.rain = 12.0;
        }
    }
    let days = season::run(&summit(), &[reservoir()], &[800_000.0], &wet, &plan()).unwrap();
    assert!(
        days.iter().all(|d| d.restriction.is_none()),
        "{:?}",
        season::tally(&days)
    );
    assert!(days.iter().all(|d| d.summit_down < 1e-6));
}

#[test]
fn a_feeder_too_small_lets_the_summit_down() {
    let mut r = reservoir();
    r.feeder = 0.02;
    let days = season::run(&summit(), &[r], &[800_000.0], &dry(40), &plan()).unwrap();
    // the feeder cannot keep up, the summit falls and the locks are shut
    assert!(days
        .iter()
        .any(|d| d.restriction.as_deref() == Some("closed, the summit is down")));
    let closed = days.iter().find(|d| d.boats == 0.0).unwrap();
    assert!(closed.summit_down > 0.0);
}

#[test]
fn reading_weather() {
    let text =
        "day,rain,evaporation,boats\n2025-07-01,0.0,3.8,74\n# a gap\n2025-07-02,6.5,2.0,51\n";
    let w = season::parse_weather(text).unwrap();
    assert_eq!(w.len(), 2);
    assert_eq!(w[1].day, "2025-07-02");
    assert_eq!(w[1].boats, Some(51.0));
    let w = season::parse_weather("day,rain,evaporation\n2025-07-01,1,2\n").unwrap();
    assert_eq!(w[0].boats, None);
    for (text, want) in [
        ("", "empty"),
        ("date,rain,evaporation\n", "header"),
        (
            "day,rain,evaporation\n2025-07-01,1\n",
            "line 2: wanted 3 cells",
        ),
        ("day,rain,evaporation\n2025-07-01,-1,2\n", "rain \"-1\""),
        (
            "day,rain,evaporation,boats\n2025-07-01,1,2,many\n",
            "boats \"many\"",
        ),
    ] {
        let err = season::parse_weather(text).unwrap_err().to_string();
        assert!(err.contains(want), "{err}");
    }
}

#[test]
fn seasons_that_cannot_be_worked() {
    let mut p = plan();
    p.ends = vec![0.7, 0.7];
    assert!(season::run(&summit(), &[reservoir()], &[1.0], &dry(1), &p).is_err());
    assert!(season::run(&summit(), &[], &[], &dry(1), &plan()).is_err());
    assert!(season::run(&summit(), &[reservoir()], &[], &dry(1), &plan()).is_err());
}

#[test]
fn the_sequent_peak() {
    // a dry spell of three days wanting 10 each with 2 coming in, then rain
    let inflows = [2.0, 2.0, 2.0, 30.0, 2.0];
    let demands = [10.0, 10.0, 10.0, 10.0, 10.0];
    assert_eq!(season::sequent_peak(&inflows, &demands), 24.0);
    assert_eq!(season::sequent_peak(&[5.0; 4], &[3.0; 4]), 0.0);
    assert_eq!(season::sequent_peak(&[], &[]), 0.0);
}

#[test]
fn the_boats_a_season_will_bear() {
    let s = summit();
    let r = vec![reservoir()];
    let boats = season::sustainable(&s, &r, &[800_000.0], &dry(90), &plan()).unwrap();
    // the leaks, seepage and evaporation take some 2000 m3 a day of the 2900 the tarn
    // can spare above three fifths over ninety dry days, leaving room for ten boats
    assert!((5.0..=20.0).contains(&boats), "{boats}");
    // a boat more and the first restriction comes in; the found number holds
    let check = |n: f64| {
        let p = Plan {
            boats: n,
            restrictions: Vec::new(),
            ..plan()
        };
        season::run(&s, &r, &[800_000.0], &dry(90), &p)
            .unwrap()
            .iter()
            .all(|d| d.stored >= 0.6)
    };
    assert!(check(boats));
    assert!(!check(boats + 2.0));
    // a longer drought bears fewer
    let longer = season::sustainable(&s, &r, &[800_000.0], &dry(150), &plan()).unwrap();
    assert!(longer < boats);
}

#[test]
fn a_stoppage_for_works_shuts_the_canal_whatever_the_water() {
    let mut p = plan();
    p.stoppages = vec![("day 3".into(), "day 5".into())];
    let days = season::run(&summit(), &[reservoir()], &[800_000.0], &dry(8), &p).unwrap();
    let names: Vec<Option<&str>> = days.iter().map(|d| d.restriction.as_deref()).collect();
    assert_eq!(names[2..5], [Some(season::STOPPAGE); 3]);
    assert_eq!(names[5], None);
    assert!(days[3].boats == 0.0 && days[3].wanted < days[0].wanted);
    assert!(season::stopped(
        "2025-07-10",
        &[("2025-07-08".into(), "2025-07-12".into())]
    ));
    assert!(!season::stopped(
        "2025-07-13",
        &[("2025-07-08".into(), "2025-07-12".into())]
    ));
}
