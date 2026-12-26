# shared: ground

What can be told of something on the ground from afar, and who can reach a bag, on both sides. The rules for putting it there are the server's (`server/server.md`, `ground.rs`).

## Files

- `crates/shared/src/ground.rs`: `Load`. In `ground/`: `reach.rs` (reach). Tests.

## Public API

- `Load::{ALL, of, of_weight}`: how full a bag looks (`Flat`, `Slack`, `Half`, `Full`, `Bulging`; `ALL` is these), by the weight of all in it, or `Cask(cask::CaskLook)` when it holds a cask lying loose (the biggest). Limits are first guesses. Saved in what characters remember. `Logs { wood, count }` when it holds logs and no cask: the first log's wood, and how many show (1 to `MOST_LOGS`, 3: three or more look alike, owner). `Ammo { make, shaft, count }` when nothing but ammunition lies there (ranged weapons plan PR 6): the first stack's make and shaft, and how many show (1 to `MOST_AMMO`, 3). `Shield(shield::PlacedShield)` before all, for a shield standing there (shields plan PR 8: set down alone, never in a bag; its form, quality, size and heading). `Coins` when `HEAP_COINS` (30) coins or more lie there, whatever is among them (dragons plan PR 4).
- `ARM_REACH` (150 units), `reach(size)` (radius plus that), `in_reach(size, at, bag)`, `nearest_in_reach(size, at, bags)` (free positions PR 6): bags lie anywhere, in units; someone reaches every bag within `reach` of their middle, and a drop joins the nearest of them. Anyone standing in a cell's middle reaches all of that cell (its corners are 170 away), and no one Medium or smaller reaches the next cell's middle.

## Depends on

- `shared::item`, `shared::creature` (`Size`), `shared::spot`, `shared::shield` (`PlacedShield`), `serde`.

## Used by

- `protocol`, `server` (`ground`, `storage`), client `ground` and `inventory`.
