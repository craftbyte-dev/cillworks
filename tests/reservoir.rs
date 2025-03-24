use cillworks::reservoir::Reservoir;

fn tarn() -> Reservoir {
    Reservoir {
        name: "Upper tarn".into(),
        curve: vec![
            (200.0, 0.0),
            (204.0, 200_000.0),
            (208.0, 600_000.0),
            (212.0, 1_200_000.0),
        ],
        draw_off: 202.0,
        catchment: 6.0e6,
        runoff: 0.5,
        compensation: 0.01,
        feeder: 0.25,
        feeder_loss: 0.1,
    }
}

#[test]
fn the_stage_and_storage_table() {
    let r = tarn();
    r.check().unwrap();
    assert_eq!(r.volume_at(206.0), 400_000.0);
    assert_eq!(r.volume_at(150.0), 0.0);
    assert_eq!(r.volume_at(220.0), 1_200_000.0);
    assert!((r.level_of(900_000.0) - 210.0).abs() < 1e-12);
    assert_eq!(r.capacity(), 1_200_000.0);
    assert_eq!(r.dead(), 100_000.0);
    // 150,000 m3 a metre between 208 and 212
    assert!((r.surface(900_000.0) - 150_000.0).abs() < 1e-6);
}

#[test]
fn a_wet_day_and_a_dry_one() {
    let r = tarn();
    // 20 mm on 6 km2, half of it reaching the water: 60,000 m3
    let wet = r.day(500_000.0, 20.0, 1.0, 10_000.0);
    assert!((wet.inflow - 60_000.0).abs() < 1e-6);
    assert!((wet.compensation - 864.0).abs() < 1e-9);
    // a tenth lost on the feeder, so more is let go than arrives
    assert!((wet.delivered - 10_000.0).abs() < 1e-6);
    assert!((wet.released - 10_000.0 / 0.9).abs() < 1e-6);
    assert_eq!(wet.short, 0.0);
    let balance =
        500_000.0 + wet.inflow - wet.evaporation - wet.compensation - wet.released - wet.spilt;
    assert!((wet.volume - balance).abs() < 1e-6);
    // the feeder carries no more than 0.25 m3/s
    let dry = r.day(500_000.0, 0.0, 4.0, 40_000.0);
    assert!((dry.released - 0.25 * 86_400.0).abs() < 1e-6);
    assert!(dry.short > 0.0);
}

#[test]
fn full_and_empty() {
    let r = tarn();
    let flood = r.day(1_190_000.0, 40.0, 0.0, 0.0);
    assert_eq!(flood.volume, r.capacity());
    assert!(flood.spilt > 100_000.0, "{}", flood.spilt);
    // down at the draw off nothing more can be had, not even for the river
    let low = r.day(r.dead() + 500.0, 0.0, 0.0, 5_000.0);
    assert!(
        (low.compensation - 500.0).abs() < 1e-6,
        "{}",
        low.compensation
    );
    assert_eq!(low.released, 0.0);
    assert_eq!(low.short, 5_000.0);
}

#[test]
fn a_dry_month_draws_it_down() {
    let r = tarn();
    let days = vec![(0.0, 3.0, 15_000.0); 30];
    let run = r.run(1_000_000.0, &days).unwrap();
    assert_eq!(run.len(), 30);
    assert!(run.windows(2).all(|w| w[1].volume < w[0].volume));
    assert!(run[29].volume < 600_000.0);
    // a start past full is taken as full
    assert_eq!(
        r.run(5e6, &[(0.0, 0.0, 0.0)]).unwrap()[0].volume,
        r.capacity() - 864.0
    );
}

#[test]
fn tables_that_cannot_be_read() {
    let mut r = tarn();
    r.curve.truncate(1);
    assert!(r.check().unwrap_err().to_string().contains("two rows"));
    let mut r = tarn();
    r.curve[2].1 = 100_000.0;
    assert!(r.check().unwrap_err().to_string().contains("must rise"));
    let mut r = tarn();
    r.feeder_loss = 1.0;
    let err = r.check().unwrap_err().to_string();
    assert!(err.starts_with("reservoir Upper tarn: "), "{err}");
}
