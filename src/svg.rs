//! Drawings as SVG: the flight in long section, a day's boats on a time and distance
//! chart, a season's storage, and a chamber filling.
//!
//! Each drawing is plain SVG 1.1 with no scripts and no outside fonts, so it opens in any
//! browser and prints as it looks.

use crate::flight::Flight;
use crate::passage::Direction;
use crate::schedule::{self, Day};

/// How a pound's lowest water is drawn.
const LOW: &str = "stroke=\"#c0392b\" stroke-width=\"1.5\" stroke-dasharray=\"5 3\"";

/// The page around a drawing's plot, px.
const MARGIN: f64 = 50.0;

/// Escapes text for an SVG document.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// A drawing being built: its size and the elements in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Canvas {
    pub width: f64,
    pub height: f64,
    parts: Vec<String>,
}

impl Canvas {
    pub fn new(width: f64, height: f64) -> Canvas {
        Canvas {
            width,
            height,
            parts: Vec::new(),
        }
    }

    pub fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, style: &str) {
        self.parts.push(format!(
            "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" {style}/>"
        ));
    }

    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, style: &str) {
        self.parts.push(format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" {style}/>",
            w.max(0.0),
            h.max(0.0)
        ));
    }

    pub fn polyline(&mut self, points: &[(f64, f64)], style: &str) {
        let pts: Vec<String> = points
            .iter()
            .map(|(x, y)| format!("{x:.1},{y:.1}"))
            .collect();
        self.parts.push(format!(
            "<polyline points=\"{}\" fill=\"none\" {style}/>",
            pts.join(" ")
        ));
    }

    pub fn text(&mut self, x: f64, y: f64, text: &str, style: &str) {
        self.parts.push(format!(
            "<text x=\"{x:.1}\" y=\"{y:.1}\" {style}>{}</text>",
            escape(text)
        ));
    }

    /// The finished document.
    pub fn finish(&self, title: &str) -> String {
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" \
             viewBox=\"0 0 {w:.0} {h:.0}\" font-family=\"sans-serif\" font-size=\"11\">\n",
            w = self.width,
            h = self.height
        );
        out.push_str(&format!("<title>{}</title>\n", escape(title)));
        out.push_str(&format!(
            "<rect width=\"{:.0}\" height=\"{:.0}\" fill=\"white\"/>\n",
            self.width, self.height
        ));
        for p in &self.parts {
            out.push_str(p);
            out.push('\n');
        }
        out.push_str("</svg>\n");
        out
    }
}

/// Maps a range of values onto a range of pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    pub from: (f64, f64),
    pub to: (f64, f64),
}

impl Scale {
    pub fn at(&self, v: f64) -> f64 {
        let span = self.from.1 - self.from.0;
        let t = if span.abs() < f64::EPSILON {
            0.5
        } else {
            (v - self.from.0) / span
        };
        self.to.0 + t * (self.to.1 - self.to.0)
    }
}

/// The flight in long section: each chamber a step down, each pound at its level, the
/// pounds' names along the top and the locks' along the bottom. Lengths are drawn true
/// along the canal and heights exaggerated to fill the page.
pub fn long_section(flight: &Flight) -> String {
    long_section_with(flight, None)
}

/// The long section with each pound's lowest water as a dashed line under its top water,
/// as a passage or a day left them.
pub fn long_section_with(flight: &Flight, lowest: Option<&[f64]>) -> String {
    let (w, h) = (900.0, 420.0);
    let mut c = Canvas::new(w, h);
    let chain = flight.chainage();
    let last = flight.steps.len() - 1;
    let end = chain[last] + flight.steps[last].lock.chamber.length;
    let lead = (end * 0.08).max(30.0);
    let x = Scale {
        from: (-lead, end + lead),
        to: (MARGIN, w - MARGIN),
    };
    let reaches = flight.reaches();
    let bottom = reaches[reaches.len() - 1];
    let low = bottom.level - bottom.pound.depth - 0.5;
    let high = flight.top.level + 1.0;
    let y = Scale {
        from: (low, high),
        to: (h - MARGIN, MARGIN),
    };
    let water = "stroke=\"#1f6fb2\" stroke-width=\"2\"";
    let bed = "stroke=\"#7a5c3a\" stroke-width=\"1.5\"";
    // the top pound runs in from the left
    let mut at = -lead;
    let mut reach = 0;
    let mut level = flight.top.level;
    let mut depth = flight.top.pound.depth;
    for (i, step) in flight.steps.iter().enumerate() {
        let start = chain[i];
        let length = step.lock.chamber.length;
        if start > at {
            c.line(x.at(at), y.at(level), x.at(start), y.at(level), water);
            if let Some(low) = lowest.and_then(|l| l.get(reach)) {
                let drawn = level - depth + low;
                c.line(x.at(at), y.at(drawn), x.at(start), y.at(drawn), LOW);
            }
            c.line(
                x.at(at),
                y.at(level - depth),
                x.at(start),
                y.at(level - depth),
                bed,
            );
            let name = &reaches[reach].pound.name;
            c.text(
                x.at((at + start) / 2.0),
                y.at(level) - 8.0,
                name,
                "text-anchor=\"middle\" fill=\"#1f6fb2\"",
            );
        }
        let fall = step.lock.chamber.rise;
        let floor = level - fall - step.lock.chamber.depth;
        c.rect(
            x.at(start),
            y.at(level + 0.3),
            x.at(start + length) - x.at(start),
            y.at(floor) - y.at(level + 0.3),
            "fill=\"#e8e8e8\" stroke=\"#555\"",
        );
        c.text(
            x.at(start + length / 2.0),
            h - MARGIN + 18.0,
            step.lock.name(),
            "text-anchor=\"middle\"",
        );
        level -= fall;
        at = start + length;
        if let Some(r) = &step.below {
            reach += 1;
            level = r.level;
            depth = r.pound.depth;
        }
    }
    c.line(x.at(at), y.at(level), x.at(end + lead), y.at(level), water);
    c.line(
        x.at(at),
        y.at(level - depth),
        x.at(end + lead),
        y.at(level - depth),
        bed,
    );
    c.text(
        x.at((at + end + lead) / 2.0),
        y.at(level) - 8.0,
        &bottom.pound.name,
        "text-anchor=\"middle\" fill=\"#1f6fb2\"",
    );
    for group in flight.staircases() {
        let a = chain[group[0]];
        let b = chain[group[group.len() - 1]]
            + flight.steps[group[group.len() - 1]].lock.chamber.length;
        c.text(
            x.at((a + b) / 2.0),
            MARGIN - 18.0,
            "staircase",
            "text-anchor=\"middle\" font-style=\"italic\"",
        );
    }
    c.text(
        MARGIN,
        24.0,
        &format!(
            "{}: {} falling {:.2} m",
            flight.name,
            crate::units::count(flight.steps.len(), "lock"),
            flight.fall()
        ),
        "font-size=\"14\"",
    );
    c.finish(&format!("{} in long section", flight.name))
}

/// A day on a time and distance chart: time across, the flight down the page from the
/// top lock, and each boat a line that runs flat while she waits and steps through each
/// lock as she is worked. Boats going down are drawn in one colour, going up in another.
pub fn day_chart(flight: &Flight, day: &Day) -> String {
    let (w, h) = (1000.0, 520.0);
    let mut c = Canvas::new(w, h);
    let units = schedule::units(flight);
    let chain = flight.chainage();
    // each unit from where its first chamber starts to where its last ends
    let span: Vec<(f64, f64)> = units
        .iter()
        .map(|u| {
            let last = u[u.len() - 1];
            (
                chain[u[0]],
                chain[last] + flight.steps[last].lock.chamber.length,
            )
        })
        .collect();
    let end = span.last().map_or(1.0, |s| s.1);
    let start = day
        .logs
        .iter()
        .map(|l| l.arrived)
        .fold(f64::INFINITY, f64::min);
    let finish = day.last();
    let (t0, t1) = if start.is_finite() && finish > start {
        (
            (start / 3600.0).floor() * 3600.0,
            (finish / 3600.0).ceil() * 3600.0,
        )
    } else {
        (0.0, 3600.0)
    };
    let x = Scale {
        from: (t0, t1),
        to: (MARGIN + 60.0, w - MARGIN),
    };
    let y = Scale {
        from: (0.0, end),
        to: (MARGIN, h - MARGIN),
    };
    let grid = "stroke=\"#ddd\" stroke-width=\"1\"";
    let mut hour = t0;
    while hour <= t1 + 1.0 {
        c.line(x.at(hour), MARGIN, x.at(hour), h - MARGIN, grid);
        c.text(
            x.at(hour),
            h - MARGIN + 16.0,
            &crate::traffic::time_of_day(hour),
            "text-anchor=\"middle\"",
        );
        hour += 3600.0;
    }
    for (u, (a, b)) in units.iter().zip(&span) {
        c.rect(
            MARGIN + 60.0,
            y.at(*a),
            w - 2.0 * MARGIN - 60.0,
            y.at(*b) - y.at(*a),
            "fill=\"#f2f2f2\"",
        );
        let name = flight.steps[u[0]].lock.name();
        c.text(
            MARGIN + 54.0,
            (y.at(*a) + y.at(*b)) / 2.0 + 4.0,
            name,
            "text-anchor=\"end\"",
        );
    }
    for log in &day.logs {
        let down = log.direction == Direction::Down;
        let mut pts = Vec::new();
        for v in &log.trail {
            let (a, b) = span[v.unit];
            let (enter, leave) = if down { (a, b) } else { (b, a) };
            pts.push((x.at(v.reached), y.at(enter)));
            pts.push((x.at(v.started), y.at(enter)));
            pts.push((x.at(v.left), y.at(leave)));
        }
        let colour = if down { "#c0392b" } else { "#1f6fb2" };
        c.polyline(&pts, &format!("stroke=\"{colour}\" stroke-width=\"1.5\""));
    }
    c.text(
        MARGIN,
        24.0,
        &format!(
            "{}: {} boats, down in red and up in blue",
            flight.name,
            day.logs.len()
        ),
        "font-size=\"14\"",
    );
    c.finish(&format!("A day at {}", flight.name))
}

/// A season's storage: the share of the usable water held day by day, with a dashed
/// line where each restriction comes in.
pub fn season_chart(
    title: &str,
    days: &[crate::season::Day],
    restrictions: &[crate::season::Restriction],
) -> String {
    let (w, h) = (900.0, 380.0);
    let mut c = Canvas::new(w, h);
    let n = days.len().max(2) as f64;
    let x = Scale {
        from: (0.0, n - 1.0),
        to: (MARGIN + 30.0, w - MARGIN),
    };
    let y = Scale {
        from: (0.0, 1.0),
        to: (h - MARGIN, MARGIN),
    };
    for pct in [0.0, 0.25, 0.5, 0.75, 1.0] {
        c.line(
            x.at(0.0),
            y.at(pct),
            x.at(n - 1.0),
            y.at(pct),
            "stroke=\"#eee\"",
        );
        c.text(
            MARGIN + 24.0,
            y.at(pct) + 4.0,
            &format!("{:.0}%", pct * 100.0),
            "text-anchor=\"end\"",
        );
    }
    for r in restrictions {
        c.line(
            x.at(0.0),
            y.at(r.below),
            x.at(n - 1.0),
            y.at(r.below),
            "stroke=\"#c0392b\" stroke-dasharray=\"6 4\"",
        );
        c.text(
            x.at(n - 1.0) - 4.0,
            y.at(r.below) - 4.0,
            &r.name,
            "text-anchor=\"end\" fill=\"#c0392b\"",
        );
    }
    let pts: Vec<(f64, f64)> = days
        .iter()
        .enumerate()
        .map(|(i, d)| (x.at(i as f64), y.at(d.stored)))
        .collect();
    c.polyline(&pts, "stroke=\"#1f6fb2\" stroke-width=\"2\"");
    if let (Some(a), Some(b)) = (days.first(), days.last()) {
        c.text(x.at(0.0), h - MARGIN + 16.0, &a.day, "");
        c.text(
            x.at(n - 1.0),
            h - MARGIN + 16.0,
            &b.day,
            "text-anchor=\"end\"",
        );
    }
    c.text(MARGIN, 24.0, title, "font-size=\"14\"");
    c.finish(title)
}

/// A chamber filling: its level and the flow in, against time.
pub fn fill_chart(name: &str, run: &crate::filling::Run, rise: f64) -> String {
    let (w, h) = (800.0, 360.0);
    let mut c = Canvas::new(w, h);
    let x = Scale {
        from: (0.0, run.time.max(1.0)),
        to: (MARGIN + 30.0, w - MARGIN - 30.0),
    };
    let level = Scale {
        from: (0.0, rise),
        to: (h - MARGIN, MARGIN),
    };
    let flow = Scale {
        from: (0.0, run.peak_flow.max(1e-9)),
        to: (h - MARGIN, MARGIN),
    };
    let mut minute = 0.0;
    while minute <= run.time {
        c.line(
            x.at(minute),
            MARGIN,
            x.at(minute),
            h - MARGIN,
            "stroke=\"#eee\"",
        );
        c.text(
            x.at(minute),
            h - MARGIN + 16.0,
            &format!("{:.0} min", minute / 60.0),
            "text-anchor=\"middle\"",
        );
        minute += 60.0;
    }
    let levels: Vec<(f64, f64)> = run
        .samples
        .iter()
        .map(|s| (x.at(s.t), level.at(s.level)))
        .collect();
    let flows: Vec<(f64, f64)> = run
        .samples
        .iter()
        .map(|s| (x.at(s.t), flow.at(s.flow)))
        .collect();
    c.polyline(&levels, "stroke=\"#1f6fb2\" stroke-width=\"2\"");
    c.polyline(&flows, "stroke=\"#c0392b\" stroke-width=\"1.5\"");
    c.text(
        MARGIN,
        h - MARGIN + 34.0,
        &format!("level, to {rise:.2} m"),
        "fill=\"#1f6fb2\"",
    );
    c.text(
        w - MARGIN,
        h - MARGIN + 34.0,
        &format!("flow, to {:.0} l/s", run.peak_flow * 1000.0),
        "text-anchor=\"end\" fill=\"#c0392b\"",
    );
    c.text(MARGIN, 24.0, &format!("{name} filling"), "font-size=\"14\"");
    c.finish(&format!("{name} filling"))
}
