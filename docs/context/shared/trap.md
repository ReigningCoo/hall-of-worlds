# shared: trap

Traps' data (traps plan PR 1, `docs/context/traps.md`): every device with its built-in trigger, the separate trigger items, both as items, links making traps into sequences, safeties, and a set trap's state. Not the rules (setting off, effects, the sums for setting, detecting and disarming: PR 2) nor where traps are placed (generators, PR 3) nor the server's keeping of them (PRs 4 to 6).

## Files

- `crates/shared/src/trap.rs`: the module, re-exports.
- `trap/device.rs`: `Device` (Snare, Jaw Trap, Pit with or without spikes, Spike Trap, Caltrops, Arrow Trap, Oil or Pitch Trap (`Flaming(Fuel)`), Net Trap, Deadfall, Trapdoor, Gas Trap, Alarm, Needle Trap), `Fuel`, `Reset`; `ALL`, `name`, `mounts`, `trigger(mount)`, `least_grams(mount)`.
- `trap/device_traits.rs`: `is_item` (not pits, trapdoors or flaming traps: generated only), `grams`, `cells`, `reset`, `coatable` (spikes, caltrops, jaws, needles), `starts_hidden` (not caltrops), `seen_once_sprung`, `passed_by_knowing` (snares, alarms).
- `trap/mount.rs`: `Mount` (Ground, Wall, Door, Chest), `is_opened`.
- `trap/trigger.rs`: `Trigger` (Step, Line, Open, Fire), `TriggerItem` (Tripwire, Pressure Plate) with its trigger, least weight, grams and cells.
- `trap/piece.rs`: `TrapPiece` (a `Device` or a `TriggerItem`): name, `kind` (`ItemKind::Trap` or `TrapTrigger`), `is_item`, `grams`, `cells`, `of_kind` (what Give Item offers).
- `trap/form.rs`: `TrapForm { piece }` (`ItemForm::Trap`): name, shape, grams.
- `trap/give.rs`: `trap_to` (`give_form_to`'s arm: the piece asked for, else rolled; refused as `Field::Trap` for another kind's or a non-item), `trap_choices`.
- `trap/link.rs`: `Links { next }`, `LINK_CELLS` 5, `MOST_NEXT` 4, `MOST_IN_SEQUENCE` 8, `STEP_MS` 500, `Links::may_add` (`LinkRefused`: too far, too many, a loop, too long), `sequence` (the steps a trap begins, each trap once, capped).
- `trap/safety.rs`: `Safety { kind, at, safe_for }` (`Safety::new` with the usual time), `SafetyKind` (Lever, Lock by `door::Lock` id, Heat Catch, Hole, Sky), `Sky` (hours of the day, a sun or moon up or down), `SafeFor`, `HOLD_SECONDS` 30, `HEAT_SECONDS` 60, `Safe` (Armed, until a time on the server's clock in ms, held) with `is_safe`.
- `trap/set.rs`: `SetTrap` (id, piece, `TrapAt`, quality, poison `coating::Coating`, hidden, spent, arrows, `Setter`, links, safety, safe) with `new`, `catches_players` (only the site's), `is_ready`; `TrapAt` (a cell, a wall trap's cell and wall, a door or chest) with `cell`, `mount`; `Setter` (Site, Character).

## Public API

Everything re-exported from `trap.rs` above. Through `item_form`: `ItemForm::Trap`, `RollRequest::trap`, `Field::Trap`, `Choices::traps`.

## Depends on

- `item` (kinds, `Quality`, `Shape`), `item_form` (requests, choices, refusals), `id`, `rng`, `coating`.

## Used by

- `item` and `item_form` (the table of kinds, forms, Give Item); the client's `craft_panel` (`option_value.rs`: Give Item's Trap dropdown).

## Notes

- Weights, cells, least weights, link limits and safeties' times are Claude's first guesses (plan), for the owner to check in play.
- A sky safety is never kept as `Safe`: the rules work it out from `celestial` (PR 2).
- Trap items don't wear yet (`durability::Wears`): planned with the rules.
- Trap items have no picture of their own yet (the client's PR 7).
