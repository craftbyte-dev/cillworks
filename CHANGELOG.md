# Changelog

## 0.3.0 (2025-06-18)

- `capacity`: the boats a day a flight can pass, and the lock or staircase that sets the
  pace.
- A flight's own times in a `[times]` table, and its own restrictions in
  `[[summit.restriction]]` tables.
- Stoppages for works in a season, `--stoppage FROM..TO`, not counted as closures.
- `check` looks at staircase chambers that do not match, rates of rise, low banks and
  bywashes too small for the lock above.
- The report says what the flight can pass, which boats it takes and what the reservoirs
  bear through a dry summer.
- `pass --svg` and `day --section` draw each pound's lowest water; `pass --make-up` runs
  water down after her.
- `--json` on `capacity`, `boats`, `demand`, `compare` and `soundings`; `fill --csv`.
- The water model keeps its pounds to hand and works a busy day five times quicker.
- Fixed: a boat held for a partner as the flight shut was never let through; an opening
  time that did not survive adding a day exactly kept the flight shut for ever; "1 locks".

## 0.2.0 (2025-05-23)

- A day at a flight: queues, shared chambers, opening hours, the keeper's choice of boat,
  leaking gates, a back pump, water run down to short pounds, and a time and distance chart.
- `compare`, `yield`, `demand`, `soundings`, `boats`, `check`, `report`, `explain`, `new`,
  `convert` and `culvert`.
- Side ponds worked in passages and days, not only on their own.
- Paddles, gate paddles and culverts in the flight file, and the pull on a boat's ropes.
- `--json` on most reports, `--csv` on days and seasons, `--imperial` for feet and gallons,
  `--locks` on a passage.
- Fixed: bywashes now spill as a boat works down, not once she is clear; a chamber is
  judged against a boat by its own levels, not by a pound a few centimetres high; the
  bottom pound's surplus runs away instead of rising for ever.

## 0.1.0 (2025-04-02)

- Lockfuls, passages, side ponds, filling through paddles, mitre gates, paddle gear,
  pounds and their losses.
- Flights from TOML files, staircases set as their rules ask, boats worked through and the
  pounds followed.
- `info`, `lockful`, `ponds`, `fill`, `gates`, `paddle` and `pass`.
