# shared: energy

Time for doing things: the same rule for players and mobs, on both sides. A creature gains its speed in energy per tick, can act with 0 or more, and acting spends the action's cost, which can go below 0.

## Files

- `crates/shared/src/energy.rs`: `Energy`, costs. Tests, including against a loop over every tick.
- `energy/owed.rs`: `TimeOwed`, what a player owes, on both sides; `ticks_cost`.
- `energy/hold_owed.rs`: `HoldOwed`, what of that is for a spell's paralysis.

## Public API

- `Energy`: `at`, `ready`, `spend`, `settle` (before the speed changes), `since` (the tick it was last worked out at, from which the server serves a client's queue), `ready_at`.
- `TimeOwed`: a player's `Energy`, and what it would be without the work under way. `work` begins work (an ability's wind-up), which `call_off(tick, speed, penalty)` gives back but for the penalty, once: whatever else is owed (being held, dressing, handling) stays owed. `spend` and `hold(tick, speed, ticks)` are for those; `paralyse(tick, speed, ticks)` is a hold that can end early, counted apart too (`HoldOwed`), so `let_go(tick, speed, (before, sooner))` gives back what was taken for the ticks no longer to come (`before` were left, it ends `sooner` earlier), whatever the speed has become since. Any hold that may be let go of must be begun with `paralyse`, and both sides must agree which. `forgive` (dying) clears all of it. Never put work in with `spend`, or it can't be called off. `ticks_cost(ticks, speed)`: the energy that takes so many ticks.
- `ACTION_TICKS_PER_SECOND` (20), `NORMAL_SPEED` (210 per tick), `SITE_SCALE` (5: stairs, handling), `SITE_STEP_SCALE` (15: steps in a site), `SITE_CELLS_PER_SECOND` (4, what the client paces site travel and others' tokens by), `WORLD_STEP_SCALE` (4: world map steps, in `movement::world_step_time`), `WORLD_POINTS_PER_SECOND` (15, what the client paces world map travel by), `CHANGE_MAP_COST`, `site_step_cost`, `site_move_cost(from, to)` (a move on a level by its length in units: the same as `site_step_cost` between two cells' middles, in proportion otherwise), `level_move_energy(fine)` (a move costing that much flat walking in `spot::FINE` parts of a unit, rounded up so short moves are never cheaper, `movement::LevelWay::fine_cost`: slopes, wading, terrain, jumps; `site_move_cost` is it for its length), `SNEAK_TICKS_PER_CELL` (40: a cell every 2 seconds, owner, to tweak), `paced_move(cost, per_mille)` (a level move's cost × `Sheet::move_cost_per_mille`: dearer while Defend recharges with a shield held, shields plan PR 5; on both sides after any sneaking pace), `sneak_move_energy(cost, length, speed)` (a move while sneaking: at least that many ticks of the walker's energy a cell's width, in proportion to its length, so within a cell too), `dressing_cost` (half a second at least, owner 2026-11-09, plus a little by weight), `drawing_cost` (half of `dressing_cost`: a weapon drawn from or put back into a holder hung at the belt, leatherwork plan PR 2, Claude's default), `covered_cost(grams_over)` (getting at something worn under that much: 1 s plus 4.5 s a kilogram, owner 2026-11-09, to tweak; added once by `Inventory::changing_cost`), `bag_cost(percent)` (in or out of a bag: a quarter of a second at 100%, × a worn bag's slowing; durability plan PR 4), `handling_cost` (moving between containers: 10 kg is one straight step, to depend on stats later). World map steps cost `movement::world_step_time`: less along roads, less climbing with Climbing, quicker with Running, slower wading a river (less so with Swimming).

## Depends on

- `shared::movement`, `serde`.

## Used by

- `shared::sheet` (`Sheet::speed`), `server` (`connections`), client `player`, `character`.

## Notes

- Only the energy and the tick it was correct at are stored, and the formula gives any other tick, so nothing loops over creatures and time away only refills them. It stops just under a tick's worth, so waiting saves nothing up and fractions of a tick aren't lost.
- The concept follows a roguelike scheduling article the owner chose, not its queue: this game has no turns to wait for, and the server's intents arrive whenever they do.
- The server's clock is `server::clock::ActionClock`, whole ticks by real time, saved, stopped by pausing and never moved by dev tools. The client counts its own from `Time`, which stops with the game.
- Pace: 4 cells a second in a site (owner, 2026-11-05: 12 let a mob coming round a corner reach you within a second; tweak `SITE_STEP_SCALE`), 15 points on the world map (owner, 2026-12-17: at 60 spread World Gates were about a minute apart; `WORLD_STEP_SCALE` 4 makes it about 6 on an average planet; `WORLD_POINTS_PER_SECOND`). Only steps were slowed: stairs, dressing and handling still go by `SITE_SCALE`, so they take as long as before.
- Client: keyboard steps wait for energy here, and travel is paced by distance, which comes to the same, so the server rarely has to wait. What is done with items costs the same on both sides: `common::SpentEnergy` spends it here and stops a journey for that long, as travel is paced by distance. Work goes by `common::WorkEnergy` instead, as it can be called off.
