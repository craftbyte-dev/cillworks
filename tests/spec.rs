use cillworks::spec;

const WHARF: &str = r#"
name = "Wharf flight"

[chamber]
length = "72 ft"
width = "7 ft 6 in"
cill = "4 ft"

[pound]
bed = "5 m"
depth = "4 ft"

[top]
name = "Summit"
length = "6 km"
level = "112.4 m"

[[lock]]
name = "Lock 1"
leak = "8 l/s"
ponds = 1
below = { name = "Pound 1", length = "140 m", level = "110.2 m", weir = "4 m" }

[[lock]]
name = "Lock 2"
rise = "2.0 m"
leak = "6 l/s"
leak_head = "2 m"
below = { name = "Pound 2", length = "90 m", level = "108.2 m", extra = "300 m2" }

[[lock]]
name = "Staircase upper"
length = "60 ft"

[[lock]]
name = "Staircase lower"
below = { name = "Basin", length = "400 m", level = "103.4 m", bed = "12 m", batter = 0.5 }
"#;

#[test]
fn reading_a_flight() {
    let f = spec::parse(WHARF).unwrap();
    assert_eq!(f.name, "Wharf flight");
    assert_eq!(f.steps.len(), 4);
    assert_eq!(f.top.pound.name, "Summit");
    assert!((f.top.pound.length - 6000.0).abs() < 1e-9);
    assert!((f.top.pound.depth - 1.2192).abs() < 1e-9);
    let l1 = &f.steps[0].lock;
    assert!((l1.chamber.length - 21.9456).abs() < 1e-9);
    assert!((l1.chamber.width - 2.286).abs() < 1e-9);
    assert!((l1.chamber.cill - 1.2192).abs() < 1e-9);
    // the rise comes from the levels, and the leak was gauged at it
    assert!((l1.chamber.rise - 2.2).abs() < 1e-9);
    assert!((l1.leak.flow - 0.008).abs() < 1e-12);
    assert!((l1.leak.head - 2.2).abs() < 1e-9);
    assert_eq!(l1.ponds.len(), 1);
    let l2 = &f.steps[1].lock;
    assert!((l2.leak.head - 2.0).abs() < 1e-12);
    let p1 = &f.steps[0].below.as_ref().unwrap().pound;
    assert!((p1.weir.unwrap().length - 4.0).abs() < 1e-12);
    assert!((f.steps[1].below.as_ref().unwrap().pound.extra - 300.0).abs() < 1e-12);
}

#[test]
fn a_staircase_shares_its_fall() {
    let f = spec::parse(WHARF).unwrap();
    let upper = &f.steps[2].lock.chamber;
    let lower = &f.steps[3].lock.chamber;
    assert!((upper.rise - 2.4).abs() < 1e-9 && (lower.rise - 2.4).abs() < 1e-9);
    // a chamber can say its own length over the default
    assert!((upper.length - 18.288).abs() < 1e-9);
    assert!((lower.length - 21.9456).abs() < 1e-9);
    let basin = &f.steps[3].below.as_ref().unwrap().pound;
    assert_eq!(basin.batter, 0.5);
    assert!((basin.bed - 12.0).abs() < 1e-12);
    assert_eq!(f.staircases(), vec![vec![2, 3]]);
}

#[test]
fn mistakes_are_named() {
    let cases = [
        (
            WHARF.replace("\"72 ft\"", "\"72 furlongs\""),
            "Lock 1: length: \"72 furlongs\" is not a length",
        ),
        (
            WHARF.replace("level = \"112.4 m\"\n", ""),
            "Summit: no level given",
        ),
        (
            WHARF.replace("rise = \"2.0 m\"", "rise = \"3.0 m\""),
            "Lock 2 rise 3.00 m between pounds 2.00 m apart",
        ),
        (
            WHARF.replace("leak = \"6 l/s\"", "leak = \"6 l\""),
            "Lock 2: leak: \"6 l\" is not a flow",
        ),
        (
            WHARF.replace("ponds = 1", "pond = 1"),
            "unknown field `pond`",
        ),
        (
            WHARF.replace("name = \"Wharf flight\"", "name = 3"),
            "invalid type",
        ),
    ];
    for (text, want) in cases {
        let err = spec::parse(&text).unwrap_err().to_string();
        assert!(err.contains(want), "wanted {want:?} in {err}");
    }
    // toml's own errors say where in the file
    let err =
        spec::parse(&WHARF.replace("[[lock]]\nname = \"Lock 2\"", "[[lock]\nname = \"Lock 2\""))
            .unwrap_err();
    assert!(err.to_string().contains("line "), "{err}");
}

#[test]
fn a_staircase_left_hanging_is_refused() {
    let text = format!("{WHARF}\n[[lock]]\nname = \"Loose\"\nrise = \"2 m\"\n");
    let err = spec::parse(&text).unwrap_err().to_string();
    assert!(err.contains("no pound below"), "{err}");
}

#[test]
fn loading_from_disk() {
    let dir = std::env::temp_dir().join(format!("cillworks-spec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("wharf.toml");
    std::fs::write(&path, WHARF).unwrap();
    assert_eq!(spec::load(&path).unwrap().steps.len(), 4);
    let missing = dir.join("nowhere.toml");
    let err = spec::load(&missing).unwrap_err().to_string();
    assert!(err.contains("nowhere.toml"), "{err}");
    std::fs::write(&path, WHARF.replace("\"6 km\"", "\"6 kg\"")).unwrap();
    let err = spec::load(&path).unwrap_err().to_string();
    assert!(err.contains("wharf.toml: Summit: length"), "{err}");
}

#[test]
fn paddles_as_the_file_says() {
    let f = spec::parse(WHARF).unwrap();
    // a lock that says nothing has a ground pair at each end
    let l1 = &f.steps[0].lock;
    assert_eq!(l1.top_paddles.len(), 2);
    assert_eq!(l1.top_paddles[0].name, "top ground paddle 1");
    assert_eq!(l1.bottom_paddles[1].name, "bottom ground paddle 2");
    let text = WHARF.replace(
        "[pound]",
        "paddle_area = \"0.1 m2\"\nwinding = \"30 s\"\ngate_paddles = 2\ngate_paddle_outlet = \"1.1 m\"\ngate_paddle_delay = \"2 min\"\n\n[pound]",
    );
    let f = spec::parse(&text).unwrap();
    let top = &f.steps[1].lock.top_paddles;
    assert_eq!(top.len(), 4);
    assert_eq!(top[0].area, 0.1);
    assert_eq!(top[0].winding, 30.0);
    assert_eq!(top[2].name, "gate paddle 1");
    assert!((top[3].outlet - 1.1).abs() < 1e-12);
    assert_eq!(top[3].opens_at, 120.0);
    assert_eq!(f.steps[1].lock.bottom_paddles.len(), 2);
    // a single paddle at each end gets the opening of the pair
    let text = WHARF.replace("[pound]", "paddles = 1\n\n[pound]");
    let f = spec::parse(&text).unwrap();
    let one = &f.steps[0].lock.top_paddles;
    assert_eq!(one.len(), 1);
    let pair = &spec::parse(WHARF).unwrap().steps[0].lock.top_paddles;
    assert!((one[0].area - 2.0 * pair[0].area).abs() < 1e-12);
    let err = spec::parse(&WHARF.replace("[pound]", "winding = \"soon\"\n\n[pound]")).unwrap_err();
    assert!(
        err.to_string()
            .contains("winding: \"soon\" is not a duration"),
        "{err}"
    );
}

#[test]
fn a_culvert_sets_the_ground_paddles() {
    let text = WHARF.replace(
        "[pound]",
        "culvert = { length = \"8 m\", width = \"0.5 m\", height = \"0.5 m\", bends = 1 }\n\n[pound]",
    );
    let f = spec::parse(&text).unwrap();
    let p = &f.steps[0].lock.top_paddles[0];
    assert!((p.area - 0.25).abs() < 1e-12);
    let c = cillworks::culvert::Culvert::new(8.0, 0.5, 0.5, 1);
    assert!((p.cd - c.coefficient()).abs() < 1e-12);
    let bad = WHARF.replace(
        "[pound]",
        "culvert = { length = \"8 m\", width = \"wide\", height = \"0.5 m\" }\n\n[pound]",
    );
    assert!(spec::parse(&bad)
        .unwrap_err()
        .to_string()
        .contains("culvert width"));
}

#[test]
fn a_flights_own_times() {
    let f = spec::read(WHARF).unwrap();
    assert_eq!(f.times, cillworks::timing::Times::default());
    let text =
        format!("{WHARF}\n[times]\ngates = \"75 s\"\nenter = \"2 min\"\nwithin = \"2 cm\"\n");
    let t = spec::read(&text).unwrap().times;
    assert_eq!(t.gates, 75.0);
    assert_eq!(t.enter, 120.0);
    assert_eq!(t.leave, cillworks::timing::Times::default().leave);
    assert!((t.within - 0.02).abs() < 1e-12);
    let bad = format!("{WHARF}\n[times]\nwithin = \"0 m\"\n");
    assert!(spec::read(&bad)
        .unwrap_err()
        .to_string()
        .contains("within must be more"));
    let bad = format!("{WHARF}\n[times]\ngates = \"slow\"\n");
    assert!(spec::read(&bad)
        .unwrap_err()
        .to_string()
        .contains("times: gates"));
}
