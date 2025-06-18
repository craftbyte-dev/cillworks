# cillworks

Water, time and forces for canal lock flights, from the command line.

A flight of locks is a machine for moving water downhill a lockful at a time, and boats
uphill and down along with it. cillworks works out what that machine does:

- **The water a boat takes.** Lockfuls for straight and turf sided chambers, what a boat
  draws going up and gives back going down, the cost of a lock found against her, what side
  ponds save, and how staircases must be set.
- **The pounds between.** Every pound and chamber followed as boats work through, short
  pounds drawn down and topped up again, bywashes spilling, gates leaking, and the boats a
  pound will no longer float.
- **A day at the flight.** Boats arriving at either end, queueing, sharing chambers, kept
  to opening hours, with the keeper taking the first to come or the boat the lock is set for,
  drawn on a time and distance chart.
- **The summit and its reservoirs.** A day's balance at the top, a season of weather with
  restrictions as the reservoirs fall, the boats a dry summer will bear and the storage it
  needs, and a year of demand month by month.
- **The hardware.** Filling times through paddles and culverts, the pull on a boat's ropes,
  the water on mitre gates and when a boater can push one open, the effort at a windlass.
- **The upkeep.** Leaky gates found from a night's level readings, shoals from a dredging
  survey, and a check of a flight before the season.

Rust 1.84 or later.

## Install

```sh
cargo install --path .
cillworks --help
```

## Commands

| command     | what it does                                                         |
| ----------- | -------------------------------------------------------------------- |
| `info`      | the locks and pounds of a flight, with their lockfuls                |
| `check`     | short pounds, cills, leaks, paddles, banks and bywashes to look at   |
| `pass`      | one boat through the whole flight, and what the pounds did           |
| `day`       | a day of boats: waits, turns, water, pounds; `--svg` for the chart   |
| `capacity`  | the boats a day the flight can pass, and what sets the pace          |
| `compare`   | the same day worked six ways                                         |
| `summit`    | a day's water at the summit                                          |
| `season`    | a season of weather at the summit, and the restrictions it brings    |
| `yield`     | the boats a season will bear, and the storage it needs               |
| `demand`    | the summit's water month by month through a year                     |
| `leaks`     | the leak past each lock from a night's level log                     |
| `soundings` | shoals in a dredging survey and the silt to lift                     |
| `fill`      | filling and emptying times; the pull on a boat's ropes               |
| `boats`     | the kinds of boat known, and which locks of a flight each fits       |
| `draw`      | the flight in long section as SVG                                    |
| `report`    | the flight written up in Markdown                                    |

Calculators that need no flight file: `lockful`, `ponds`, `gates`, `paddle`, `culvert`
and `convert`. `new` writes a flight file to start from, and `explain` says what each
calculation rests on and lists every key a flight file takes.

Most reports take `--json`, some `--csv`, and `--imperial` writes feet and gallons. Exit
codes: 0 done, 1 a file or value could not be used, 2 the command line was wrong, 3 the
command ran and found something worth looking at.

## A flight file

```toml
name = "Wharf flight"

[chamber]            # every lock unless it says otherwise
length = "74 ft"
width = "7 ft 6 in"
cill = "2 ft 6 in"

[pound]              # every pound unless it says otherwise
bed = "5 m"
depth = "4 ft"

[top]
name = "Summit"
length = "6 km"
level = "112.4 m"

[[lock]]
name = "Lock 1"
leak = "8 l/s"
below = { name = "Pound 1", length = "140 m", level = "110.2 m" }

[[lock]]
name = "Staircase top"      # no pound below: the next chamber follows straight on

[[lock]]
name = "Staircase foot"
below = { name = "Basin", length = "400 m", level = "105.8 m" }
```

Every quantity carries its unit, metric or imperial. A lock's rise may be left out and is
worked from the pound levels. Locks may give side ponds, paddles, gate paddles and
culverts; a `[times]` table sets how long the jobs at a lock take; a `[summit]` and
`[[reservoir]]` tables add the water above, with the canal's own restrictions if it has
them.
`cillworks explain files` lists every key.

## Examples

`examples/` holds two flights, a narrow one with a staircase, a summit and a reservoir and
a broad one with side ponds, with a day's arrivals, a July of weather, a night's level log
a dredging survey and a year of boats by month:

```sh
cillworks check examples/hollins-edge.toml
cillworks day examples/hollins-edge.toml --arrivals examples/june-saturday.csv --svg day.svg
cillworks season examples/hollins-edge.toml examples/july-weather.csv
cillworks pass examples/marrowby-rise.toml --direction up --boat widebeam --locks
cillworks demand examples/hollins-edge.toml examples/hollins-months.csv
cillworks capacity examples/hollins-edge.toml
```

## Caveats

The figures behind the models are working figures and should be checked against a
canal's own records before a decision rests on them: the paddle and culvert loss
coefficients, the weir coefficient, the lining seepage rates, the monthly evaporation, the
hawser force guide of one six hundredth of a boat's weight, and the restriction thresholds,
which each canal sets for itself. Pound levels are followed lock by lock, not wave by wave,
so a surge along a short pound is not seen.
