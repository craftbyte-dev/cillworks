//! The notes `cillworks explain` gives: what each calculation rests on, in a few lines.

/// A topic: its name, a line saying what it covers, and the note itself.
pub struct Topic {
    pub name: &'static str,
    pub summary: &'static str,
    pub body: &'static str,
}

pub const TOPICS: &[Topic] = &[
    Topic {
        name: "lockful",
        summary: "the water a chamber takes, and what a boat draws",
        body: "A lockful is the chamber's surface times its rise, more in a turf sided \
chamber whose banks slope back above some height. A boat going up takes a lockful and \
her own volume from the pound above, for the upper pound runs in behind her as she floats \
out; a boat going down gives her volume back. Found against her, a chamber must first be \
turned, which costs a lockful more. Boats taking turns up and down, each finding the lock \
set, pass a lockful for every two.",
    },
    Topic {
        name: "ponds",
        summary: "side ponds and what they save",
        body: "Emptying, the chamber is let into the highest side pond until the levels meet, \
then into the next; filling, the ponds are let back lowest first. With n ponds each the \
size of the chamber, set with their floors at the right heights, a fill takes 2/(n+2) of a \
lockful from above. Smaller ponds, or ponds set too low, save less, and the ponds are \
worked from their floors until every cycle is like the last.",
    },
    Topic {
        name: "filling",
        summary: "paddles, culverts and the time to fill",
        body: "Each paddle passes cd a sqrt(2 g H). Its coefficient is the culvert's: one over \
the square root of the losses at the entry, along the walls, round the bends, past the \
paddle and out into the chamber. Paddles are wound open over some seconds, so the flow \
grows, peaks and tails away as the head falls. A gate paddle opened before the water \
covers its outlet spouts onto the fore end of a boat going up.",
    },
    Topic {
        name: "ropes",
        summary: "the pull on a boat's ropes as a chamber fills",
        body: "As the inflow quickens the water is pushed along the chamber and a boat with \
it: the pull is her mass times the rate the flow grows, over the chamber's wetted section. \
It is worst early, while the paddles are wound and the water is shallow. A long held guide \
for barges is no more than one six hundredth of her weight.",
    },
    Topic {
        name: "gates",
        summary: "the water on mitre gates, and pushing them open",
        body: "A leaf carrying a water load P at angle t to the line across the lock presses \
its fellow at the mitre with P / (2 sin t), which puts P / (2 tan t) along the leaf. The \
usual rise of one in three puts about one and a half times the water load on the mitre. A \
few centimetres of difference press on the whole wetted face, which is why a gate will \
not move until the levels have made.",
    },
    Topic {
        name: "pounds",
        summary: "short pounds, bywashes and running water down",
        body: "A lockful taken from a short pound drops it by the lockful over its surface. \
A pound over its weir spills round the lock below, and a keeper runs water down from the \
top to a pound fallen too far, so a busy day at a flight with short pounds draws far more \
than a lockful a boat from the summit.",
    },
    Topic {
        name: "staircases",
        summary: "chambers with no pound between",
        body: "The top gates of one chamber are the bottom gates of the next. Going down, \
every chamber below the top must be empty first; going up, the bottom empty and the rest \
full. Let a full chamber into one that is not empty and the water goes over the side. \
Chambers of unequal size do the same: a larger chamber above overfills the one below it \
even when that is empty, and a smaller one leaves it short. A boat must have a staircase \
to herself from end to end.",
    },
    Topic {
        name: "summit",
        summary: "the summit's water and the season",
        body: "Every boat crossing draws on the summit at the top lock of each flight. The \
top locks leak, the pound seeps and the sun takes its share; streams and back pumps put \
some back, and the feeders must find the rest. As the reservoirs fall below set shares of \
their usable water, hours are restricted and at the last the locks are closed.",
    },
    Topic {
        name: "leaks",
        summary: "finding leaky gates from a night's levels",
        body: "With no boats moving, each pound gains what leaks past the lock above and loses \
what leaks past the lock below. Starting from a top pound that holds its level and working \
down, the leak past each lock is the leak into the pound above it plus what that pound \
lost, less its seepage. A pound with no readings is taken to have held.",
    },
    Topic {
        name: "capacity",
        summary: "how many boats a day a flight can pass",
        body: "Each lock, and each staircase taken whole, is held by a boat for a round of \
jobs. Boats taking turns up and down find it set; boats all going one way must have it \
turned for each, which costs a levelling and the walking. The place that holds a boat \
longest sets how many the flight can pass, and a staircase, which a boat must have to \
herself, is often it.",
    },
    Topic {
        name: "yield",
        summary: "what a dry season will bear",
        body: "The boats a day the summit can take, every day alike, are found by working the \
whole season again and again, halving the gap, until one boat more would bring the \
reservoirs down to the first restriction. The storage a season's own boats would want is \
the greatest deficit of demand over inflow built up in any dry spell: the sequent peak.",
    },
    Topic {
        name: "demand",
        summary: "a year at the summit month by month",
        body: "Each month's boats are spread over its days and the summit's day reckoned with \
the evaporation usual for open water that month in lowland Britain. In winter the leaks \
and seepage outweigh the boats, so a summit still wants feeding with the canal all but \
empty of traffic.",
    },
    Topic {
        name: "soundings",
        summary: "shoals in a dredging survey",
        body: "A survey gives depths along each pound at top water level. A pound works a \
lockful below that, so a shoal is anywhere the depth less what a lockful takes off the \
pound leaves too little under a boat's keel. Each sounding stands for half the way to its \
neighbours, and the silt to lift is the bed's width times that length times the depth \
wanting.",
    },
    Topic {
        name: "boats",
        summary: "the kinds of boat, and fitting a chamber",
        body: "A boat wants a hand's breadth each side, room at each end for the gates to close, \
and water under her over the cill. Going down she must lie clear of the upper cill as \
well, so a boat that comes up a flight can be too long to go down it. A boat's \
displacement is her length, beam and draught times how full her hull is below the water.",
    },
    Topic {
        name: "files",
        summary: "the keys of a flight file",
        body: "name; [chamber] and [pound] hold defaults. [top] and each lock's below take \
name, length, bed, batter, depth, level, extra, bank and weir. Each [[lock]] takes name, \
length, width, rise, cill, depth, batter_from, batter, leak, leak_head, ponds, paddles, \
paddle_area, paddle_cd, winding, gate_paddles, gate_paddle_outlet, gate_paddle_delay and \
culvert. [summit] takes boats, shares, per_boat, lining, streams, draw, [[summit.end]] and \
[[summit.pump]] and [[summit.restriction]] with name, below, boats and per_boat; each \
[[reservoir]] takes name, curve, draw_off, catchment, runoff, \
compensation, feeder, feeder_loss and full. [times] takes gates, enter, leave, walk and \
within: how long the jobs at a lock take, and how near the levels must come.",
    },
    Topic {
        name: "exits",
        summary: "what the exit codes mean",
        body: "0: done, nothing to look at. 1: a file or a value could not be used. 2: the \
command line was wrong. 3: the command ran and found something worth looking at: a shoal, \
a leak, a pound run low, a boat turned away, a season that closed the canal.",
    },
];

/// A topic by name, ignoring case.
pub fn find(name: &str) -> Option<&'static Topic> {
    TOPICS
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name.trim()))
}

/// A note wrapped to a width, for a terminal.
pub fn wrap(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut line = 0;
    for word in text.split_whitespace() {
        if line > 0 && line + 1 + word.len() > width {
            out.push('\n');
            line = 0;
        }
        if line > 0 {
            out.push(' ');
            line += 1;
        }
        out.push_str(word);
        line += word.len();
    }
    out.push('\n');
    out
}
