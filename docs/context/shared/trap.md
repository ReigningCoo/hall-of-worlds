# shared: trap

Traps' data (traps plan PR 1, `docs/context/traps.md`): every device with its built-in trigger, the separate trigger items, both as items, links making traps into sequences, safeties, and a set trap's state. Its rules (PR 2): setting off, sequences firing, safeties worked, each device's effects, and the sums for setting, detecting and disarming. Where the generators place them (PR 3): by poi and denizens, on the ground, walls, doors and chests, sequences and safeties, from the seed. What going off leaves of a trap and what a player asks of a safety (PR 4). What a player knows of one, as told (PR 5). How denizens meet their own traps (PR 9). Players' own traps: limits, expiry, links and what setting refuses (PR 6). Not the server's keeping of them (its `sites/traps/` stores and plays them).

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
- Rules (PR 2):
  - `trap/setting_off.rs`: `Passer` (grams, levitating, knows, player), `Cause` (Enters, Opens, Fire), `TrapPiece::trigger`, `least_grams`, `passed_by_knowing`, `SetTrap::sets_off(cause, ready)`: only its own trigger; heavy enough; Levitate over Step traps (not lines); knowing passes snares and alarms; a character's trap never a player (nor a player opening its door or chest).
  - `trap/sky_now.rs`: `Sky::holds(celestial, hours)` (hours of the day round midnight, a sun or moon up or down by its number; one the world hasn't got never), `SetTrap::is_safe_now`, `is_ready_now` (spent, worked safe, or the sky's time).
  - `trap/work.rs`: `Work` (Pull, Turn(key), Heat, Push), `WorkRefused` (NotThatWay, WrongKey, BySky), `Safety::work(work, safe, now_ms)`: safe for its seconds from now, or `UntilUndone` toggling Held and Armed.
  - `trap/firing.rs`: `Firing { trap, after_ms }`, `firing(start, next_of, ready)`: `sequence`'s steps `STEP_MS` apart, a trap not ready (spent, safe) or gone neither going off nor carrying the sequence on.
  - `trap/sprung.rs`: `Sprung` (holds as a `ranged::Tangle`, harm, a spiked pit's spikes, bleeds, slows, drops, shoots, cloud, noise, burns, area), `Harm { least, most, kind }`, `TrapHarm` (a `DamageType` or Fire), `Device::sprung`.
  - `trap/harm.rs`: `roll(trap, who, now_ms, purpose)` (0 to 999, hashed), `harm_of` (along its span × `combat::quality_factor`), `Dodge { dodging, observation, agility }` (`per_mille`, at most `DODGE_MOST_PER_MILLE` 800), `bleed_per_mille` (`BLEED_BASE_PER_MILLE` 500 less dodging, × 100 ÷ Toughness), `trap_bleed` (a `combat::Bleed`: `BLEED_SECONDS_PER_POINT` 4, `BLEED_RATE` 0.3 a second), `slowed`, `held` (`Source::Entangled` effects), `SetTrap::poison` (`coating::wound`, coatable devices that harmed), `alarm_noise`, `BURN_SECONDS` 20, `BURN_HARM` 1, `KNOCKDOWN_MS` 2 s.
  - `trap/hold.rs`: `HOLD_STEP_MS` (a hold laid on a second at a time), `free_per_mille(device, quality, strength, agility, climbing)` (`FREE_PER_MILLE` 150 by Strength + Agility, jaws `JAWS_PER_MILLE` half, a pit up to twice by Climbing, ÷ quality, within `FREE_BOUNDS` 20 to 800), `gets_free`.
  - `trap/sums.rs`: skill paths (`SETTING`, `DISARMING`, `DODGING`, `OBSERVATION`, `TRAPPING`), `skill_quality`, `set_quality` (the lesser of the item's and Setting's), `SetTrap::difficulty` (quality factor, + `POISONED_HARDER` 250 poisoned), `Look` (Passing, Searching, Detecting), `find_per_mille` (Search's door chances, Detect Traps twice searching's, ÷ difficulty, capped), `finds_trap` (Search's `finds_door` roll), `Disarmed` (Done, Failed, SetOff), `disarm_per_mille` (`DISARM_BASE` 300 + `DISARM_PER_PERCENT` 6 a percent, by Agility and Intellect, ÷ difficulty, within `DISARM_BOUNDS`), `disarm(per_mille, roll)` (the worse half of failures sets it off), `work_ms` (3 s + ½ ms a gram, at most 15 s).
  - `trap/given_back.rs`: `Back` (Piece, Arrows), `SetTrap::given_back` (the piece if an item, arrows left).
- Placing (PR 3), in `trap/placing.rs` and `trap/placing/`: `place_traps(seed, (TrapSite, index), &TrapGround, &[Denizen], new_id) -> Placed { traps, keys }` (the same for the same seed but for ids; triggers just before the trap they begin; `keys` each a lock safety's id and the mob number to carry its key), `TrapGround { level, starts, reach, has_below }`, `Denizen { number, kind, at }`.
  - `placing/budget.rs`: `TrapSite` (`Poi(kind)`, `QuestDungeon`), `base_traps` (`None` for towns, farms, herbalists' huts and oases; 2 for caves, ruins, castles, forts, towers, crypts, pyramids and quest dungeons; 1 elsewhere), `trap_count` (base + a kobold each + a third of goblins, orcs and lizardfolk, at most one a `CELLS_PER_TRAP` 30 walkable cells and `MOST_TRAPS` 10), kobolds present (`makers_present`).
  - `placing/spots.rs`: ground cells (walkable, reachable, not a doorway, water, furniture or a mob's place, `FROM_STARTS` 3 from stairs and the way in), corridors three times as likely, two cells apart; `wall_beside` (an arrow trap's wall), `wall_near` (a safety's wall within `SAFETY_REACH` 3, stood beside off the trap's cell; never a secret door).
  - `placing/devices.rs`: the ground device by natural or built floors (arrow traps by a wall, trapdoors only with a level below, pits only in natural ground or with none below), quality (kobolds' better), poison on coatable devices (`POISON_PERCENT` 10, `KOBOLD_POISON_PERCENT` 35: Health drained, sometimes Strength or Agility; counted harder by `difficulty`), arrows 6 to 12.
  - `placing/openings.rs`: shut doors (not gates, not secret, `DOOR_PERCENT` 6, kobolds 15) and chests (not wardrobes, `CHEST_PERCENT` 15, kobolds 35) trapped with a needle, alarm, gas or arrow trap.
  - `placing/sequences.rs`: a quarter of ground and wall traps linked to one or two near ones nothing links to yet (`Links::may_add`), and `TRIGGER_PERCENT` 15 of ground traps begun by a tripwire or pressure plate within 3 cells.
  - `placing/safeties.rs`: `SAFETY_PERCENT` 35 of the complicated devices (not snares, caltrops, spikes, alarms) get a lever, hole or heat catch on a wall near, a lock whose key a reachable mob carries, or the sky (a band of 4 to 8 hours); the sky where no wall is near.
- In play (PR 4): `trap/went_off.rs` (`SetTrap::went_off(now_ms)`: spent, armed again after `REARM_MS` 3 s, or a volley of arrows used (PR 8); seen if `seen_once_sprung`; a trigger left as it was), `trap/ask.rs` (`TrapAsk::Work { at, by }`, `ByHand` (Pull, Turn, Push): `ClientMessage::Trap`, a safety worked by a player beside it; PR 6: `Disarm { trap }`, `Set { item, at, after }` in the player's level's cells).
- Denizens (PR 9): `trap/denizen.rs` (`DenizenWay` Passes, Works(`Work`), Avoids, Stranger; `SetTrap::denizen_way(carries_key)`: snares, alarms and door or chest traps passed, a lever pulled, a hole pushed, a lock turned with a key carried, the rest avoided, a character's a stranger's; `denizen_avoids((grams, levitating), ready, carries_key)`: avoided and would set it off). Tests in `denizen_tests.rs`.
- Effects (PR 8): `trap/arrows.rs` (`ARROW_VOLLEY` 3, `ARROW_TRAP_MJ` 40 J, `ARROW_SPREAD` 12; `arrow_from` (a wall trap's face, else the cell's middle), `volley`, `arrow_shot`: aimed and deviated by a seeded roll, `ranged::sprung_shot`), `trap/burst.rs` (`Burst` Fire, Spores, Dust; `TrapBurst` told as `SpellNews::TrapBurst`; `Device::burst`, `CLOUD_SECONDS` 8, `DUST_SECONDS` 2, `SPREAD_MS` 1 s; `area_cells`, `in_area`), `trap/spores.rs` (`spores_of`: a breathed fungus by the trap's id; `breathe` by `fungus::handling`, kept off by a covered mouth). Tests in `effects_tests.rs`.
- Knowledge (PR 5): `trap/known.rs` (`KnownTrap { id, at, piece, seen, safety, own }`, `own` (PR 7) when the player set it, so it can be linked after: found (`piece` `None`) or identified, at the player's level's cell, `seen` when not hidden; `is_identified`; PR 6: `KnownSafety { kind, at }` once Detect Traps found it, or one's own), in `ServerMessage::Traps`; kept per character by the server (`sites/traps/known.rs`).
- Carried (PR 7): `trap/carried.rs` (`CarriedTrap { item, piece, quality }` and `of(&Item)`: a trap or trigger item that can be set; `TrapPiece::mounts` (a device's, a trigger the ground only); `Inventory::carried_traps`, for Set Trap's panel and the server). Tests.
- Own traps (PR 6): `trap/own.rs` (`MOST_OWN_TRAPS` 10, `OWN_TRAP_SECONDS` 2 real days, `SET_PRACTICE` and `DISARM_PRACTICE` 48, `SetRefused` (NotCarried, WrongPlace, TooFar, Taken, NotHere, TooMany, NotYours, Link) as `Landed::TrapSet`'s, `SetTrap::own` (a character's, expiring), `is_expired`, `link_after` (a new trap after one, by `Links::may_add`)); `SetTrap::expires` (real seconds, site traps `None`); `Disarmed` is also `Landed::Disarmed`'s.
- `trap/set.rs`: `SetTrap` (id, piece, `TrapAt`, quality, poison `coating::Coating`, hidden, spent, arrows, `Setter`, links, safety, safe) with `new`, `catches_players` (only the site's), `is_ready`; `TrapAt` (a cell, a wall trap's cell and wall, a door or chest) with `cell`, `mount`; `Setter` (Site, Character).

## Public API

Everything re-exported from `trap.rs` above. Through `item_form`: `ItemForm::Trap`, `RollRequest::trap`, `Field::Trap`, `Choices::traps`.

## Depends on

- Placing: `poi` (`PoiKind`), `creature` (`CreatureKind`), `dungeon` (`Level`), `door` (`gate_partner`), `furniture` (chests), `potion` and `herb` (generated poison doses).
- `item` (kinds, `Quality`, `Shape`), `item_form` (requests, choices, refusals), `id`, `rng`, `coating` (`Coating`, `wound`), `celestial` (sky safeties), `combat` (`DamageType`, `Bleed`, `quality_factor`), `ranged` (`Tangle`, `ms_ticks`), `bonus` (effects), `noise` (`Source::Trap`), `search` (chances and roll), `spot`, `vitals`.

## Used by

- The server's `sites/traps.rs` (`place_traps`) and `sites/traps/` (the rules in play, knowledge and Search's look), `connections` (`ClientMessage::Trap`, `ServerMessage::Traps`); `protocol` (`ServerMessage::Traps`).
- `item` and `item_form` (the table of kinds, forms, Give Item); the client's `craft_panel` (`option_value.rs`: Give Item's Trap dropdown).

## Notes

- Every share and count in the placing is Claude's first guess, for the owner to check in play.
- Weights, cells, least weights, link limits and safeties' times are Claude's first guesses (plan), for the owner to check in play; so are every number in the rules but the owner's base 50% bleeding.
- Effects take `now` in action ticks (as every effect); safeties and sequences go by the server's clock in milliseconds.
- Spikes' and caltrops' slowing shows as an entangling's Slowed (`Source::Entangled(Tangle::Slowed)`), a deadfall's knockdown as Tripped.
- A sky safety is never kept as `Safe`: `Sky::holds` works it out from `celestial`.
- Trap items don't wear yet (`durability::Wears`): planned with the rules.
- Trap items have no picture of their own yet (the client's PR 7).
- Own traps' limits, times and practice are Claude's first guesses (`traps.md` PR 6).
