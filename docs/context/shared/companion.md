# shared: companion

Companions (companions plan, `docs/context/companions.md`), for both sides: the record of a pet, hireling or escortee a character owns (`Companion`), its stance, tricks, script, toggles, pay and morale, how many may be with you, what a client asks (`CompanionAsk`) and is told (`CompanionNews`), and why an ask came to nothing (`CompanionRefusal`, worded in `companion.ftl`). Not keeping companions in the world (the server's `entities/companion` and `companions`) nor showing them (the client's `group`, `entities`, `minimap`).

## Files

- `crates/shared/src/companion.rs`: the `mod` lines and re-exports.
- `companion/kind.rs`: `CompanionKind` (`Pet`, `Hireling`, `Escort`; `ALL`, `skill_path` (Social › Animals for pets, Social › Leading for the rest), `is_hireling` (escortees count as hirelings)).
- `companion/stance.rs`: `Stance` (`Follow` the default, `Stay`, `GuardMe`, `Assist`, `Free`, `Passive`; `ALL`, `follows`).
- `companion/trick.rs`: `Trick` (`FetchCoins`, `Scout`, `Search`, `GuardSpot`; Carry and Ride later; `ALL`, `name`, `tip`, `doing`).
- `companion/training.rs` (PR 9): `TRAINING` (Social › Animals › Training), `TRAIN_SECONDS` 10, `TRAIN_REACH` 2, `LEARNED` 100, `TRAIN_PRACTICE` 20, `tricks_most(intellect)` (Intellect ÷ 10, 1 to 4), `session_gain(training, intellect)`, `Trained` (`Progress`, `Learned`, `Interrupted`; `key`, `text`), and on `Companion`: `progress`, `may_train` (pets only, not known, under the most), `train`, `take_up` (a known trick or none).
- `companion/report.rs` (PR 9): `Compass` (eight ways, `of(dx, dy)` with y south, `words`), `TrickReport` (`Fetched { copper }`, `Scouted { way, seen }`, `Smelled { kind, way, cells }`, `Found`; `text`).
- `companion/script.rs`: `Script` (`Archer`, `Healer`, `Guardian`, `Berserker`, `Caster`, `Skirmisher`; `name`, `def`), `Toggles` (potions, spells, coins on; hold off).
- `companion/script/def.rs` (PR 12): `ScriptDef { style, courage, fearless, keeps_range, leash, flank }`, each script's row (`of`), `courage_with`: data the server's brains read, so new scripts are new rows.
- `companion/script/kit.rs` (PR 12): `Kit` (ranged, shield, light blade, heavy, heals, harms, thinker) `of` attributes, gear kinds and spell roles; `suits` (the default script), `lacks` (`Lack`, with `words`), `script_now` (the chosen one unless lacking); `with_gear` (PR 13: the gear's part again after gear is given or taken back, spells and attributes kept).
- `companion/pay.rs`: `Pay { wage, share }` (copper a world day, percent of coins picked up, at most `MOST_SHARE` 50), `retainer` (half, rounded up, at the inn), `share_of`.
- `companion/morale.rs`: `Morale` (0 to `MORALE_MOST` 100, new hirelings `HIRED_MORALE` 60): `fall`, `fall_keeping_one` (taking gear back), `gift` (up to `GIFT_CAP` 75), `deed` (to the top), `is_gone`.
- `companion/escort.rs` (PR 14, first guesses): an escortee's patience (`patience(points)`: twice the way home, `LEAVING_THE_SITE` 5 min plus the world map distance, at least `LEAST_PATIENCE` 20 min of play), `impatience_fall(before, after, patience)` (`IMPATIENCE_FALL` 5 every `IMPATIENCE_EVERY` 3 min past it), `Companion::gift_wage` (`ESCORT_GIFT_WAGE` 20 for escortees, else the wage).
- `companion/wages.rs` (PR 11): on `Companion`: `is_paid` (hirelings with a wage), `work(minutes)` (whole days due, counting `worked` minutes of `board::DAY_MINUTES`), `due(at_inn)` (wage or retainer plus the share owed), `paid`, `missed` (morale down `MISSED_WAGE`, the share still owed), `owe_share`; `shares_of(coins, shares)` (each its share of the whole, never more than was picked up in all).
- `companion/morale_rules.rs` (PR 11, first guesses): `MISSED_WAGE` 20, `LOW_HEALTH_PER_MILLE` 250, `LOW_HEALTH_SECONDS` 30, `LOW_HEALTH_FALL` 2, `KNOCKED_OUT_FALL` 5, `GIFT_PER_WAGE` 10; `knocked_out_fall(harm_per_mille, owner_fighting)` (5, plus 1 per 40‰ of Health lost in the fight when the owner held back: up to 30), `gift_raise(copper, wage)` (10 a day's wage, at least 1, capped), `gear_taken_fall(copper, wage)` (PR 13: the same turned round for gear taken back, at most 100), `courage_with(courage, morale)` (moved by half of morale's distance from `HIRED_MORALE`).
- `companion/record.rs`: `Companion { id, owner: CharacterId, kind, name, stance, tricks, script: Option<Script> (None: the one its skills and gear suit), toggles, pay, morale, trick (the one it does now, PR 9), training (progress per trick, PR 9), worked (minutes towards the next wage, PR 11), owed_share (copper, PR 11) }`; `pet`, `hireling`, `escort`, `knows`, `learn` (pets only, each once, in order).
- `companion/limits.rs`: `limit(percent)` (`max(1, ⌊∛percent⌋)`), `Limits::of(skills)` (pets and hirelings), `WithYou` (counts with you, `total`), `GroupSlots` (players, invites, hirelings; `used`, `has_room(size)`), `may_bring(kind, with_you, limits, slots, size)`.
- `companion/board.rs` (PR 10): town Inns' and Taverns' hireling boards: `DAY_MINUTES`, `world_day`, `has_board`, `board_size` (by town size, a Tavern one fewer), `Board { town, building, day, hirelings }`, `Hire { town, building, slot, share }` (`QuestAsk::Hire`), `board(town, building, kind, day)` rolled from the town's seed, building, day and slot (people, `story::Household` name, flavour line of `LINES`, quality). `board/hireling.rs`: `Hireling` (slot, kind, gender, seed, names, quality, script, wage, line; `spawn()` with attributes by quality, `pay(share)`), `SHARES`. `board/quality.rs`: `roll_quality`, `quality_percent`, `with_quality`, `wage_of`. `board/suits.rs`: `suited_script` (`Kit::suits` from gear and attributes, no spells).
- `companion/refusal.rs`: `CompanionRefusal` (`TooManyPets`, `TooManyHirelings`, `TooManyWithYou`, `GroupFull`, `NotYours`, `NotHireling`, `BadName`; PR 5: `NoBed`, `NoPetBed`, `NotKept`, `NotAtInn`, `NoRoomForHireling`, `NoRoomForPet`; PR 9: `NotPet`, `KnowsTrick`, `TooManyTricks`, `UnknownTrick`, `NotBeside`, `Busy`; PR 10: `NotAtBoard`, `HirelingGone`, `TooDear { wage }`, `NoRoomForChange`; PR 14: `EscortStays`; `key()`, `args()`, `SAMPLES`).
- `companion/ask.rs`: `CompanionAsk` (`Stance`, `Script`, `Toggles`, `Rename`, `Dismiss`, PR 5's `Call` and `Leave` at The Way Inn, PR 9's `Train` and `Trick`), naming a companion by its id (`who`).
- `companion/keeping.rs` (PR 5): `Keeping { beds, pet_beds }` (`of(pieces)`: a pet basket keeps a pet, any other bed a hireling), `may_keep(kind, kept)` (escortees never), `may_own(kind, brought, kept, keeping)`: with you, else kept at the inn, else refused.
- `companion/look.rs` (PR 3): `CompanionLook { owner, owner_name, kind, out }` (`mob::EntityLook::companion`, told to everyone who sees it), `hover` ("Brindle, Ana's wolf", "Tom, Ana's hireling", "Tom, escorted by Ana", through `companion.ftl`).
- `companion/news.rs`: `Owned { companion, look: EntityLook, with_you, kit: Option<Kit> }` (PR 12: a hireling's kit, for the script dropdown), `ShownCompanion { look, effects }` (PR 3: one down the left), `CompanionNews` (`All`, `Changed`, `Refused`, `Shown`: the player's own companions with them and their group mates', in owner order, whenever that changes; Health and Mana as `ServerMessage::Vitals` with `who`; PR 9's `Trained { who, trick, outcome }` and `Report { who, report }`; PR 11's `Wage { who, copper, paid }` and `Left { who, name }`; PR 14's `StaysBehind { who, name }` and `WentHome { who, name }`).
- `companion/tame.rs` (PR 8): taming a wild animal: `TAMING` (Social › Animals › Taming), `TAME_SECONDS` 3, `TameCheck { taming, empathy, will, temper, stage, predator }` with `chance()` (40 + Taming % + (Empathy − 100)/4 − (Will − 100)/2, temper Friendly +20 to Territorial −20, young +30, juvenile +15, a predator −25; 5 to 95) and `outcome(roll)`, `Taming` (`Tamed`, `Unmoved`, `Scared`, `Angered`, `NotCalm`, `Untameable(_)`, `NoFood`; `key()` into `companion.ftl`), sent as `protocol::Landed::Tamed`.
- `companion/tame/who.rs`: `tameable(kind)` (beasts on four feet, birds and serpents; `Untameable::NotAnAnimal` for peoples, monsters, insects and fish, `TooWild` for a Hostile temper, `Owned` for a companion or the inn's folk), `is_predator` (hunts or scavenges in its built-in behaviour).
- `companion/tame/food.rs`: `Eats` (`Plants`: fruit, vegetables, herbs; `Meat`: meat and eggs; `Both`), `eats(kind)` (a kept animal by its `livestock` diet, a predator meat, bears, boars, crows and ravens both, the rest plants), `food_for(inventory, kind)` (the stack to offer).
- `crates/shared/src/lang/en/companion.ftl`: the refusals' words, wages paid and missed and leaving (PR 11), what the pointer names a companion, what came of taming, training's outcomes and pets' reports; the hireling board's words (`hireling-*`: rows, wage, attributes, gear, scripts, flavour lines).

## Public API

Everything above. Messages: `ClientMessage::Companion(CompanionAsk)` (ignored by the server until PR 2), `ServerMessage::Companion(CompanionNews)`.

## Depends on

- `id::Id`, `protocol::CharacterId`, `mob::EntityLook`, `herb::cube_root`, `skill` (`SkillId`, `Skills::percent`); taming: `behaviour` (tempers, hunting), `body::Beast`, `livestock` (diets, `Stage`), `item`; `lang` in tests.

## Used by

- The server's `entities/companion` and `companions`; the client's `group` (entries down the left), `entities` (hover names, names over tokens, lying), `minimap` (dots); `mob::EntityLook::companion`.

## Notes

- Limits (owner, 2026-12-16): with you at once, pets and hirelings together, never more than the group size; hirelings (escortees too) take group slots, players + invites + every member's hirelings ≤ the size, a solo player a group of one; pets take none.
- Pets keep morale at 100 and no pay; scripts and toggles are hirelings' only.
