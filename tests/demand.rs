mod common;

use cillworks::cli::{FAILED, OK};
use cillworks::demand::{self, MONTHS};
use common::{file, run, water_file};

const YEAR: &str = "month,boats\nJan,40\nFeb,60\nMar,300\nApr,900\nMay,1500\nJun,1900\nJul,2400\nAug,2600\nSep,1500\nOct,700\nNov,120\nDec,60\n";

#[test]
fn reading_months() {
    let b = demand::parse(YEAR).unwrap();
    assert_eq!(b[0], 40.0);
    assert_eq!(b[7], 2600.0);
    let partial = demand::parse("month,boats\naugust,100\n").unwrap();
    assert_eq!(partial.iter().sum::<f64>(), 100.0);
    assert_eq!(partial[7], 100.0);
    for (text, want) in [
        ("boats,month\n", "header"),
        ("month,boats\nJul\n", "wanted 2 cells"),
        ("month,boats\nSmarch,4\n", "\"Smarch\" is not a month"),
        ("month,boats\nJul,-4\n", "is not a count"),
    ] {
        assert!(
            demand::parse(text).unwrap_err().to_string().contains(want),
            "{want}"
        );
    }
    assert_eq!(MONTHS.iter().map(|m| m.1).sum::<f64>(), 365.0);
}

#[test]
fn a_year_at_the_summit() {
    let path = water_file("demand.toml");
    let water = cillworks::spec::load_file(std::path::Path::new(&path))
        .unwrap()
        .water
        .unwrap();
    let year = demand::year(
        &water.summit,
        &demand::parse(YEAR).unwrap(),
        &water.plan.ends,
        water.plan.per_boat,
    )
    .unwrap();
    assert_eq!(year.len(), 12);
    // August's boats take more than any other month's
    let aug = &year[7];
    assert!(year.iter().all(|m| m.lockage <= aug.lockage));
    // a winter month's leaks count for more than its boats
    assert!(year[0].losses > year[0].lockage);
    let months = file("year.csv", YEAR);
    let r = run(&["demand", &path, months.to_str().unwrap()]);
    assert_eq!(r.code, OK, "{}", r.err);
    assert!(r.out.starts_with("A year at the summit of Test flight\n"));
    assert!(r.out.contains("year    12080 "), "{}", r.out);
    assert!(
        r.out.contains("The feeders work hardest in Aug: "),
        "{}",
        r.out
    );
    assert_eq!(
        run(&[
            "demand",
            &common::flight_file("demand-none.toml"),
            months.to_str().unwrap()
        ])
        .code,
        FAILED
    );
}
