# Changelog

## 0.2.0 (2025-05-22)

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
