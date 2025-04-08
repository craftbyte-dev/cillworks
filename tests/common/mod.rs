//! What every command line test shares: running the command as a user would, and writing
//! a flight file to run it on.

#![allow(dead_code)]

use cillworks::cli;

pub struct Ran {
    pub code: i32,
    pub out: String,
    pub err: String,
}

pub fn run(args: &[&str]) -> Ran {
    let mut argv = vec!["cillworks".to_string()];
    argv.extend(args.iter().map(|s| s.to_string()));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = cli::run(&argv, &mut out, &mut err);
    Ran {
        code,
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
    }
}

/// Writes text to a file of its own in a temporary folder and returns its path.
pub fn file(name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cillworks-{}-{}",
        std::process::id(),
        name.replace('.', "-")
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

/// A flight of three narrow locks and a staircase pair, with a short pound in it.
pub const FLIGHT: &str = r#"
name = "Test flight"

[chamber]
length = "74 ft"
width = "7 ft 6 in"
cill = "2 ft 6 in"
depth = "4 ft 6 in"

[pound]
bed = "5 m"
depth = "4 ft"

[top]
name = "Summit"
length = "8 km"
level = "120 m"

[[lock]]
name = "Lock 1"
leak = "6 l/s"
below = { name = "Pound 1", length = "300 m", level = "117.8 m" }

[[lock]]
name = "Lock 2"
below = { name = "Short pound", length = "45 m", level = "115.6 m" }

[[lock]]
name = "Lock 3"
ponds = 2
below = { name = "Pound 3", length = "250 m", level = "113.4 m" }

[[lock]]
name = "Staircase top"

[[lock]]
name = "Staircase bottom"
below = { name = "Basin", length = "2 km", level = "109.0 m" }
"#;

pub fn flight_file(name: &str) -> String {
    file(name, FLIGHT).display().to_string()
}

/// The summit and a reservoir for the test flight.
pub const WATER: &str = r#"
[summit]
boats = 50
shares = [0.5, 0.5]
per_boat = 0.6
streams = "3 l/s"

[[summit.end]]
name = "Far top lock"
lockful = "110 m3"
rise = "2.2 m"
leak = "4 l/s"

[[reservoir]]
name = "Moor"
curve = [["300 m", "0 m3"], ["305 m", "200000 m3"], ["310 m", "500000 m3"]]
draw_off = "301 m"
catchment = "3 km2"
runoff = 0.5
feeder = "0.15 m3/s"
feeder_loss = 0.1
"#;

pub fn water_file(name: &str) -> String {
    file(name, &format!("{FLIGHT}{WATER}"))
        .display()
        .to_string()
}
