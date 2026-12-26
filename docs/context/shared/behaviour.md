# shared: behaviour

How each race of creature behaves, as data (mob behaviour plan PR 1; the plan: `docs/context/design/mobs.md`): drives, who it defends, its alarm call, what it hunts, how it flees, whether fences stop it, whether it fears open fire, what it wants from the ground, its temper, and bands with their variants and relations. Only data and rules: what mobs do with them is the server's (`entities/choice`, from the plan's PR 2): drives score its choices, and flee style, fences and fear of fire steer its steps; `defends` (`entities/defend.rs`), `hunts` (`entities/hunt.rs`), `alarm` and the curiosity drive (`entities/curious.rs`) are read by the server's later PRs, `desires` and the desire drive by `entities/desire.rs` (PR 9). The races with weapons (centaurs, dwarves, giants, goblins, humans, kobolds, orcs, scorpion men) also want armour, potions and ammunition.

## Files

- `crates/shared/src/behaviour.rs`: the module list and re-exports. Tests in `behaviour/tests.rs`.
- `behaviour/behaviours.ron`: one entry per race (every `CreatureKind`, a test checks), first guesses; read by `include_str!`.
- `behaviour/def.rs`: `BehaviourDef`, `Drives`, `Defends`, `Alarm`, `Flee`, `Fences`, `Desire`; `check`.
- `behaviour/desire.rs`: what each `Desire` wants (tests in `desire/tests.rs`).
- `behaviour/temper.rs`: `Temper` (moved from `creature/senses.rs`) and `CreatureKind::temper`.
- `behaviour/band.rs`: `Band` (`of_site`), `Family`, `Member`, `BandVariant` (`common`, `rolled`).
- `behaviour/placed.rs`: placed bands (Bestiary plan PR 3): `Band::placed(seed, key)`, a band's number marking the placed variant it was made for. Tests in `behaviour/placed_tests.rs`.
- `behaviour/member.rs`: what a member is by its band's variant (`Member::variant`, `placed_key`, `temper`, `magic`, `alignment_leaning`), by the game's own data.
- `behaviour/relation.rs`: `Relation`, `Behaviours::relation`.
- `behaviour/table.rs`: `Behaviours`.
- `behaviour/breed.rs`: `Breed` (a hive race's breeds, mob combat plan PR 12), `Castes`, `HiveWeights`, `Defence`; `Breed::rolled`, `check`. Tests in `behaviour/hive_tests.rs`.
- `behaviour/caste.rs`: `Caste` (Worker, Scout, Soldier, Queen): size, attribute shares, shown on and read from a look's `Trait::Caste`.

## Public API

- `BehaviourDef { kind, temper, drives, defends, alarm, hunts, flee, fences, fears_fire, desires, scavenges, active, keeps_lair, other_bands, bands, breeds }`: `kind` is the race and its key (a mod's entry replaces the game's); everything after `drives` may be left out (`Defends::Band`, no alarm, no prey, `Straight`, `Through`, no fear of fire, no desires, not scavenging, `Relation::Neutral`, one "common" band). `scavenges` (Bestiary plan PR 8: wild dogs, jackals, hyenas) makes animals' bodies with meat on them food lying about for it, needing `Desire::Food` (the server's `entities/desire/scavenge.rs`); crows, ravens, eagles and vultures too (PR 18). `active` (`Active::{Always, Day, Night}`, `active.rs`, Bestiary plan PR 18: bats and owls `Night`; `asleep(daytime)`, `ROUSED_WITHIN` 2 cells): when it roosts, the server's `entities/flight/roost.rs` keeping a roosting flyer landed, noticing only someone that close, going for nothing on the ground. `check()` an error for a mod's author (a drive over 100, a call or variant key not lower case, digits and `_`, hunting its own race, no variant chance can roll, a weightless one not placed, repeated variants or two placed ones' tags alike, a race in two of a variant's lists). `bullies` (mute swans): one that has just eaten may peck another of its kind beside it, for show (the server's `entities/desire/bully.rs`).
- `Drives { aggression, courage, curiosity, wander, cohesion, guarding, desire }`, 0 to 100 each (`named()`).
- `Defends::{Nobody, Band, Allies}`, `Alarm { call, loudness (cells for normal hearing in the open) }`, `Flee::{Straight, Zigzag}`, `Fences::{Through, Seldom, Never}`, `Desire::{Food, Coins, Weapons, Armour, Potions, Ammo}` (`ALL`; `wants(kind)`: Food the Food category, Coins any coin, Weapons the Weapons category, Armour the Armour category or a shield, Potions a bottle, Ammo any ammunition; `any_wants(desires, kind)`; `for_gear()`: all but Food and Coins, which the server takes only when worth it to the mob, mob combat abilities plan PR 7); `hunts` races taken as prey (wild only).
- `Temper::{Friendly, Neutral, Timid, Territorial, Hostile}`; `CreatureKind::temper()` reads the built-in table, so client and server agree whatever a server's mods say (re-exported as `creature::Temper`).
- `Band(u64)`: a band's number, shared by its members (`mob::Spawn::band`); `Band::of_site(seed, kind)`. `Family(u64)`: a hive (`mob::InHive::family`), rolled with its hive. `Member { kind, band }`.
- `Breed { key, weight, colour, sting, members, castes, weights, defence }` (mob combat plan PR 12): a hive race's breeds (only giant ants have any; a mod may add more): its weight, a `Trait::CoatColour` choice by name, whether it stings, how many beside the queen, `Castes { workers, scouts, soldiers }` shares, `HiveWeights { scouting, foraging, protecting, recruitment }` (0 to 100; data only, used from PR 13) and `Defence::{Queen, Nest, Member}` (what turns the colony). `Breed::rolled(breeds, family)` picks by weight from the hive's number. Checked: a race with breeds must have `Trait::Caste` in its looks, the colour its own.
- `Caste::{Worker, Scout, Soldier, Queen}`: `size(race)` (a queen a size bigger), `attributes(race's)` (each a share of the race's), `of_look(look, kind)`, `show_on(look)`.
- `BandVariant { key, weight, placed, temper, magic, leaning, allies, rivals, enemies }`: a kind of band a race has; `BandVariant::rolled(variants, band)` gives a placed band's own variant, else picks by weight among those not `placed` from the band's number, so nothing is saved. A `placed` variant (Bestiary plan PR 3: humans' `bandits` and `hedge_mages`, elves' `outlaws`) is never rolled by chance, only had by bands made for it (`Band::placed(seed, key)`: the top 16 bits a mark, the lowest 16 a tag of the key; a chance band matches about once in 2³²), which the lairs' and natives' rows name (`shared::mob`). `temper` sets the band's own temper over its race's (bandits Hostile), `magic` makes every member a caster in that style (hedge mages Generalist, `grimoire::MobMagic::of_member`), `leaning` its alignment's leaning (`alignment::Alignment::rolled_for`). Humans' chance variant is now `folk`.
- `Member::{variant, placed_key, temper, magic, alignment_leaning}`: by the game's own data, as `CreatureKind::temper`; the server's `Mob::temper` and feelings go by these, `creature`'s `band_feeling_about`.
- `Relation::{Kin, Ally, Neutral, Rival, Enemy}`; `Behaviours::relation(one, other)`: the same band `Kin`; then what `one`'s rolled variant lists the other's race as (enemies, rivals, allies); then another band of its own race its `other_bands`; else `Neutral`. From `one`'s side only.
- `Behaviours`: `built_in()`, `built_in_ref()`, `read(ron_text)` (each checked, a race twice refused), `merge(defs)` (replacing by race; how many replaced), `of(kind)` (falls back to the game's own), `iter`, `len`, `is_empty`.

## Depends on

- `creature` (`CreatureKind`), `item` (`ItemKind`, `ItemCategory`), `rng` (`Seed`), `ron`, `serde`.

## Used by

- `creature` (`Temper`, `temper()`: `feeling_about`, `reaction`), `mob` (`Spawn::band`, `hive_spawns` with `Breed` and `Caste`), server `behaviours.rs` (loading mods, `BehaviourTable`), server `entities/choice` (`Behaviours::of`, `relation` for friends in sight, `Ways`), server `entities/curious.rs` (`alarm`, `curiosity`, band calls by `relation`), server `entities/desire.rs` (`desires`, `Desire::wants`, the desire drive), and through `temper()` the server's `entities` (territory, timid, watching) and `quests/standing.rs`.

## Notes

- Never sent to clients: a server's mods are its own. The client only ever uses `temper()`, which is the game's own.
- Bands are worked out, never saved: a site's from its seed and the race, a wild pack's from its block's roll. Renaming a race changes its site bands' numbers (they hash the race's name).
