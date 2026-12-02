# Shields: plan

The owner's plan for shields (2026-12-01), from the reviewed research (`research-shields.md`), in 9 PRs. PR 1 is built: `shared::shield` (`shared/shield.md`). PR 2 is built: models, pictures and wiki pages (`client: item_art`'s `shield/`, `xtask wiki`'s `shield_*.rs`, `docs/shields/`). PR 3 is built: blocking by facing (`shared: combat`'s `block.rs`). PR 4 is built: stopping missiles, pila and hollows (`shared: combat`'s `shot_block.rs`, `shared: ranged`'s `pierce.rs`, `shared: shield`'s `hollow.rs`, `client: inventory`'s `hollow.rs`). PR 5 is built: the Defend ability (`combat`'s `defend.rs`). PR 7 is built: the bash. PR 8 is built: shields set on the ground. PR 9 is built: mobs with shields (`shared: mob`'s `shield_gear.rs`, the server's `entities/choice/guard_up.rs`). PR 6 is built: shields slung on the back (`shared: shield`'s `sling.rs`, `shared::wear`'s `WearAt`, `combat::Wielded::slung`, the clothes' Back row, `client: item_art`'s `slung_on`).

## Context

Shields aren't items yet: there are only the four Defence skill leaves (Buckler, Round Shield, Kite Shield, Tower Shield, `skill/branches/defence.rs`). Three rules the owner already decided are waiting for them:
- pila sticking in shields
- darts carried in a shield's hollow
- flails getting round a block

The research was reviewed on 2026-12-01: https://claude.ai/artifact/DyaxEpVAQiu819mhHyoJFt (`docs/context/research-shields.md`).

This plan makes shields items, with:
- blocking by facing
- a chance to stop missiles
- a Defence ability that raises the guard
- shields slung on the back
- a shield bash
- shields set on the ground as cover
- models and wiki pages
- mobs carrying them

## Owner's decisions (2026-12-01)

- **Which shields:** every shield that can be held, all families (parrying shields, the lantern shield and ceremonial ones too). Standing shields too big to hold (Erfurt, mantlets) are out.
- **Held in the hand:** every shield is held in the hand, even ones that historically buckled to the forearm. A shield takes its hand entirely: no two-handed weapon and no dual wielding with one.
- **Skill leaves:** keep the four Defence leaves.
- **Blocking:** the shield's leaf gives Defence power by facing: front and shield side, half on the weapon side, none from behind. A buckler counts the same on both sides.
- **Missiles:** a chance to block from how much of the body the shield covers on that side, lowered when the shooter's ranged skill is well above the defender's Defence. It rises a lot when the shooter is the defender's target and the missile can be seen coming.
- **Shield harm:** waits for item durability (`todo-item-durability`).
- **Bash:** an unarmed attack with extra blunt harm, between a dedicated hand weapon and the bare hand.
- **Shield on the back:** a larger shield worn on the back gives passive defence from behind, but makes moving and defending normally harder.
- **Placing:** dropping a shield sets it on the ground facing where the bearer faces, as cover in that direction, not in a bag. Placing it and picking it up each take about 2 seconds, while the bearer is open to attack.
- **Materials:** add poplar, parchment and feathers.
- **Mobs:** goblins with hide shields, orcs with round shields, town guards with heaters, for now.
- **Defence ability:** on the action bar under the usual rules (automatic use, bar order). When it fires, it raises the parry with the shield (or the weapon when there is none). It costs time, makes attacking harder, and slows movement while it recharges, by the shield's size against the bearer's: a buckler costs almost nothing, a kite shield much more.
- **Defaults the owner accepted:**
  - The Defence ability is a short raised guard (about 2 s) on top of the always-on block by facing.
  - Without a shield, the ability slows only attacks.
  - Mobs use it too.
  - Only Round, Kite and Tower shields go on the back.
  - A back shield covers blows and missiles from behind, and slows movement and lowers Agility by its size.
  - One shield on the back and another held is fine, and a two-handed weapon is fine with a shield on the back.
  - The bash uses the Unarmed skill, with harm by the shield's weight; spikes, points, prongs and horns add stab.
  - Seeing a missile coming means the shooter is in the defender's field of view (`shared::facing`). For a mob, the shooter must be the creature it is fighting.
  - A placed shield covers anyone behind it, and anyone can pick it up.

## PRs

Order:
- PR 1 first.
- After PR 1, PR 2 (models and wiki) and PR 3 (blocking) can go in either order.
- After PR 3, PRs 4, 5, 6 and 7 are independent and non-blocking.
- PR 8 needs PRs 2 and 4. PR 9 needs PRs 2 and 5.

Blunt weapons plan: its PR 2 changes `combat::Weapon` and the skill tree. Whichever lands second re-checks against it.

### PR 1: `shared::shield` and shield items

- New module `crates/shared/src/shield/`, laid out like `ranged/`:
  - `family.rs`: Buckler, Round, Kite, Tower, mapping to the four Defence leaves.
  - `shape.rs`: round, oval, figure-of-eight, notched, crescent, adarga, kite, flat-topped kite, heater, bouche, Hungarian, curved rectangular, long oval, long narrow (hexagonal, leaf, hourglass, V), pronged, horns.
  - `grid.rs`: allowed heights and widths per shape in 5 cm steps, from the research's size grids.
  - `construction.rs`: planks, laminated, carved one piece, wicker with hide, rattan, single rawhide on a staff, layered hide, leather over wood, metal over wood, all metal. Each has its kg per m² and the woods, facings and rims it allows.
  - `parts.rs`: boss (none, domed, conical, spiked, spindle, spine), grip (shown only: every shield is held), extras (spike, point, prongs, lantern, horns, staff), and a hollow holding N darts.
  - `table/`: named designs (targe, dhal, aspis, scutum, isihlangu, kite, heater and so on) with specific and generic names.
  - `roll.rs`: rolls from the grids, so nothing is rolled and thrown away.
  - `weight.rs`: face area × kg per m², plus boss and grip.
  - `cover.rs`: the share of a body's front a face covers, from `body::Layout`, for PR 4.
- `ItemKind::Shield` with `ItemForm::Shield`, held (`Location::Held`), one hand. In `item/inventory`'s holding rules a shield fills a hand: holding one refuses a two-handed weapon or a second weapon, and the other way round.
- `Wielded::of` leaves shields out of weapons. Add a held shield's id and stats beside it (`Wielded::shield`).
- Heraldry and paint from `armour/shoulders/heraldry.rs` (`Heraldry`).
- Materials: Poplar (wood), Parchment, Feathers in `material.rs` and `material/`.
- Strength requirement by weight through `shared::requirement`, as armour has.
- Value through `shared::value`; Give Item; sold where armour is sold (`shared::shop`).
- Docs:
  - `docs/context/shared/shield.md` and a CLAUDE.md table row
  - `docs/context/research-shields.md`
  - a `decisions.md` entry (every shield held in the hand; four leaves)
  - `docs/shields.md` hand-written overview, with a row in CLAUDE.md's user documentation table
- Tests: every design rolls within its grid; weights against the research's museum figures (targe, rotella, dhal, buckler, pavise within ±25%); holding rules.

### PR 2: models, pictures and wiki pages (built)

- `client: item_art`'s `shield/`: outlines by shape, profile (flat, dished, curved, ridged), boss, rim, staff and strips, prongs, horns, lantern. Paint and heraldry on the face. Black outlines.
- Held on the off arm in `held.rs`. Drawn on the back for PR 6, and lying or standing on the ground for PR 8.
- `cargo xtask wiki`: a page per family and named design, like weapons, with pictures.
- Update `docs/context/client/item_art.md`.
- As built: the Shields page moved to `docs/shields/index.md` (still written by hand), with a generated page per family (`bucklers/`, `round-shields/`, `kite-shields/`, `tower-shields/`) and per design, pictures in `docs/assets/shields/`. The back and ground poses are `item_art`'s `shield/pose.rs`, tested but not drawn until PRs 6 and 8.

### PR 3: blocking by facing (built)

- `Fighter::defence_power` takes the attacker's `Sector`:
  - with a shield held: front and the shield side use the higher of the weapon's Defence and the shield's leaf
  - weapon side: the shield's at half
  - rear: none
  - a buckler: the same on both sides
- The shield side is the off hand, the left. Without a shield, it works as now.
- Practice from blocks goes to the shield's leaf.
- Callers pass the sector: melee in `combat/fighter.rs`'s `harm`; the server's combat code; the client's prediction where it shows odds.
- Flails and three-section staves get round part of a shield's block (25% of the shield's share lost) with a slower recovery. Only if blunt PR 2 has landed; otherwise a note in `todo-shield-ranged-parts`.
- Update `docs/context/shared/combat.md`.

### PR 4: stopping missiles, pila and hollows (built)

- In `combat/shot.rs`, before landing, a block chance for a shot:
  - the cover share on that side (`shield::cover`)
  - lowered when the shooter's ranged skill is well above the defender's Defence (the ratio, capped)
  - raised a lot (for example ×1.75, capped at 95%) when the shooter is the defender's target (for a mob, the creature it is fighting) and within its field of view (`facing::Field`)
- A blocked shot stops at the shield. It is told to the client as blocked, with no harm.
- Pila and angons that are blocked fall out and lower the bearer's Defence for about 5 s (`bonus` effect).
- The hollow: a shield whose design holds darts is an ammunition source for Ranged Attack (`ranged`'s holders, after belt holders). Its space shows in the middle of the inventory screen (`client: inventory`).
- Update the context files for `shared::ranged` and `combat`.
- As built: the chance is `combat::block_chance` (cover × the side's share; above the bearer's leaf the shooter's skill takes it down by (100 + defence) ÷ (100 + shooter), never below half; × 1.75 seen; at most 95%). A blocked shot is `Landed::Blocked` to the shooter and to a player whose shield stopped it (the notice "Your shield stopped it" or "Stopped by a shield"), falls at the bearer's feet as off armour, and practises the shield's leaf. A pilum or angon so stopped lays `bonus::Source::ShieldPierced` (Defence 30% lower 5 s). The hollow is a grid of its own on the shield item (`Item::container`, 1 × 3, throwing darts only, at most the design's count), shown under the bag slots while held; Ranged Attack throws from it with no dart in hand. Spear-thrower darts (6 cells long) don't fit it.

### PR 5: the Defence ability (built)

- `Ability::Defend`:
  - everyone knows it, Active, automatic on the bar under the usual rules
  - when used, it spends an action's energy and raises Defence power for about 2 s through `combat::Guard` (a bonus effect)
  - then it recharges
- While it recharges:
  - attacks wind up slower
  - movement is slower by the held shield's face area against the bearer's body (from `body::Layout`): about nothing for a buckler, about a third slower for a kite at its largest
  - in `shared::energy`, so the client predicts it
- Without a shield, it raises the weapon's Defence and slows only attacks.
- Client: the bar's wait and the effect bar's icon. Server: using it; mobs' choice scoring gets it in PR 9.
- Update `docs/context/shared/ability.md`, `client/abilities.md`, and the players' wiki page on abilities if there is one.

### PR 6: shields slung on the back (built)

- Round, Kite and Tower shields can be worn on the back. They sit over whatever is there: a backpack stays worn and reachable. Wearing one takes changing-clothes time.
- From behind, a slung shield gives:
  - Defence by its leaf at half
  - missile cover by its face
- It also costs, by size as a bonus effect (`bonus::Source`):
  - slower movement
  - lower Agility
  - a lower Defence power from the front
- One held and one slung is fine. A two-handed weapon works with a slung shield.
- Update `docs/context/shared/creature.md` (wearing) and `client: inventory`.

### PR 7: shield bash (built)

- The Bash ability:
  - learned on first holding a shield (as Fell Tree on first holding an axe)
  - Active, automatic-able
  - an unarmed blow on the Unarmed skill
  - harm between a fist and a club by the shield's weight: blunt, with stab added by a spiked boss, a point, prongs or horns (`combat::Split`)
  - a hit delays the target's next action a little
- Not dual wielding: the main hand's attacks are unchanged.
- Update `docs/context/shared/combat.md` and `ability.md`.

### PR 8: shields set on the ground (built)

- Dropping a held shield on the ground places it standing (or propped), facing where the bearer faces. It is not put in a bag: it becomes its own ground thing (`ground::Load::Shield` with its heading, kept by the server as ground items are).
- Placing it and picking it up each take about 2 s, with a progress bar (`common::ProgressAsk`). Meanwhile the bearer has no shield Defence and can't act; moving calls it off.
- A missile crossing the shield from its front is blocked by the shield's cover against the height of whoever is behind it: full for a pavise, part for a round shield. Blows are not blocked.
- It doesn't block walking (a step over it costs as furniture does). Anyone can pick it up.
- Client: drawn as itself from PR 2's model; hover names it.
- As built: `shield::PlacedShield` (`ShieldForm::placed`, the heading), `ground::Load::Shield`, `combat::placed_block` (sheltered within a cell behind it, the shot from in front crossing it within its half width and their radius; its height against 60% of theirs, at most `MOST_COVER`), the server's `ground/shield.rs` (`Act::Shield`, `ShieldNews`), the client's `ground/shield.rs` and `placing.rs`. Walking over it costing as furniture is left for later (a leftover below): the server's and client's level copies would all have to learn it.

### PR 9: mobs with shields (built)

- `shared::mob`'s gear (`gear.rs`, as `ranged_gear.rs`): goblins carry hide shields, orcs round shields, town guards heaters. Shown on their models.
- The server's choice scoring (`entities/choice`) uses Defend when attacked and recharging allows.
- Mobs' missiles and blows meet shields through PRs 3 and 4 already.
- Better mob and NPC equipment generation is later (in the leftovers TODO).
- As built: `shared::mob`'s `shield_gear.rs` (a file of its own beside `gear.rs`, which already held the rest of their gear): goblins 40 in 100 a round shield of rawhide, orcs 45 a round one of linden, last in their gear so it is held in the other hand (beside a two-handed weapon or a bow it is carried instead); `give_mob_shield` on the server. Towns have no guards yet, so heaters wait for them (a leftover). The server's `entities/choice/guard_up.rs`: Defend when whom it fights harmed it in the last 3 s and it isn't recharging, scored 70 with a shield, 20 without. Mobs' `Stat::MoveCost` isn't applied, so the recharge doesn't slow their steps (a leftover).

## Leftovers to record as TODOs when finished

- Shield harm and breaking (`todo-item-durability`, already noted)
- Shield walls (a neighbour's shield covering your weapon side)
- Hooking and trapping (isihlangu, salawaku, madu, hook shield)
- Arrows stuck in shields, adding weight
- Walking over a shield standing on the ground costing as furniture (PR 8 left it: `Level::move_cost_per_mille` on both sides, kept as felled trees are)
- Mounted shields (no mounts yet)
- Better mob gear, town guards with heaters once towns have guards
- Mobs' steps slowed by `Stat::MoveCost` (Defend's recharge, a slung shield)

## Verification

- `cargo xtask test` for each PR (unit tests in `shield/tests.rs`, `combat` tests for sectors, missile chances and the Defend guard).
- PRs 2, 5, 6 and 8 checked in the native build with screenshots through the debug API (`client.screenshot`): a shield held, slung and placed; the bar while Defend recharges; a blocked arrow. `HOW_DEBUG_TITLE=Dev:` and a scratch `HOW_DATA`.
- `cargo xtask latest` after each PR.
