//! `cillworks gates` and `cillworks paddle`: what the gates hold back and what a paddle
//! takes to wind.

use super::OK;
use crate::error::Result;
use crate::gates;
use crate::paddlegear::{self, Board, Gear, COMFORTABLE};
use crate::units::{self, Kind};
use std::io::Write;

pub(super) struct GateArgs {
    pub width: String,
    pub high: String,
    pub low: String,
    pub angle: Option<f64>,
    pub beam: String,
    pub push: String,
}

pub(super) fn gates(out: &mut dyn Write, a: &GateArgs) -> Result<i32> {
    let width = units::parse(&a.width, Kind::Length)?;
    let high = units::parse(&a.high, Kind::Length)?;
    let low = units::parse(&a.low, Kind::Length)?;
    let angle = a.angle.unwrap_or_else(gates::one_in_three);
    let m = gates::mitre(width, angle, high, low)?;
    say!(
        out,
        "Mitre gates {} wide at {angle:.1} deg, {} of water above and {} below",
        units::metres(width),
        units::metres(high),
        units::metres(low)
    );
    say!(out, "  each leaf          {}", units::metres(m.leaf));
    say!(out, "  water on a leaf    {}", units::force(m.load));
    say!(out, "  at the mitre       {}", units::force(m.mitre));
    say!(out, "  along each leaf    {}", units::force(m.compression));
    say!(out, "  into each quoin    {}", units::force(m.quoin));
    let beam = units::parse(&a.beam, Kind::Length)?;
    let push = units::parse(&a.push, Kind::Force)?;
    let dh = gates::openable(m.leaf, low, beam, push);
    say!(
        out,
        "A push of {} on a {} beam starts a leaf with the levels {:.0} mm apart",
        units::force(push),
        units::metres(beam),
        dh * 1000.0
    );
    Ok(OK)
}

pub(super) struct PaddleArgs {
    pub width: String,
    pub height: String,
    pub head: String,
    pub ratio: f64,
    pub pinion: String,
    pub handle: String,
    pub friction: f64,
    pub weight: String,
}

pub(super) fn paddle(out: &mut dyn Write, a: &PaddleArgs) -> Result<i32> {
    let head = units::parse(&a.head, Kind::Length)?;
    let board = Board {
        width: units::parse(&a.width, Kind::Length)?,
        height: units::parse(&a.height, Kind::Length)?,
        friction: a.friction,
        weight: units::parse(&a.weight, Kind::Force)?,
        centre: 0.0,
    };
    let gear = Gear {
        pinion: units::parse(&a.pinion, Kind::Length)?,
        ratio: a.ratio,
        efficiency: 0.7,
        handle: units::parse(&a.handle, Kind::Length)?,
    };
    let w = paddlegear::wind(&board, &gear, head, 0.0)?;
    say!(
        out,
        "A {} by {} board under {} of head",
        units::metres(board.width),
        units::metres(board.height),
        units::metres(head)
    );
    say!(out, "  lift on the rack    {}", units::force(w.lift));
    say!(out, "  push on the handle  {}", units::force(w.effort));
    say!(out, "  turns to draw it    {:.1}", w.turns);
    if w.effort > COMFORTABLE {
        let ratio = paddlegear::ratio_for(w.lift, &gear, COMFORTABLE);
        let wait = paddlegear::manageable_head(&board, &gear, COMFORTABLE);
        say!(
            out,
            "Heavy: more than {} at the handle. A {ratio:.1} to 1 gear would bring it down, \
             or wait until the head is under {}",
            units::force(COMFORTABLE),
            units::metres(wait)
        );
    }
    Ok(OK)
}
