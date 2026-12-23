# Magic: plan

All built (PR 13 the last). Owner's decisions (2026-11-23), worked out in conversation. Spells stop being abilities. One **Magic** ability, known by everyone from the start, opens a spell design panel. In it, a spell is built from **steps** the way an Alchemy process or a Cooking grid is: where it happens, and what it does there. Designed spells are kept in each character's **spellbook**, named, favourited, and dragged onto the action bar to be cast by hand or automatically.

Every rule is a whole-number formula in `shared` (a new `shared::spell`, beside `shared::magic`), so the panel's cost and preview always match what the server does. The client sends a spell's design; the server checks it against the caster's skills and does everything else. Mobs cast designed spells by the same rules (the grimoire's: mob combat abilities plan, `docs/context/shared/grimoire.md`).

Today's Heal becomes two spells: **Heal** (a Heal step alone, on yourself) and **Healing Missile** (Missile → Heal).

## A spell

- **Up to 10 steps** (a safety net against recursion; total Mana is the real limit).
- **A step** is either:
  - **a where step:** one or more wheres in order, each with a count (Missile ×2, or Missile then Surround merged), plus, in the first step only, filters (below); or
  - **an effect step:** one or more effects with counts, read in order (so Void knows what comes after it).
- **A spell with no where before its first effect step** happens on the caster.
- **Steps resolve one at a time.** The effects after a where land on the same tick as it (owner, 2026-11-28: a fireball's harm came a second after its burst); only after an effect step does the next where wait, a second at Magic 0% down to half a second at 100% (`spell::step_millis`), and the wind-up quickens alike (`cast_wind_up`). A missile's flight is its own delay: the next step starts when it lands.
- **What a step hits becomes the target of the next step.** The next where starts from each hit, facing away from where it came from, and follows the creature hit if it moves. If nothing was hit, the next where starts from the spot itself.
- Only the first where can make use of the caster's target. Later ones start from the earlier step's hits.

So:

| Spell | What happens |
| ----- | ------------ |
| Heal | You are healed |
| Missile → Heal | A missile flies to the target's spot and heals whoever it hits first |
| Touch → Missile → Fire | A missile flies on in the direction you face, burning what it hits |
| Missile → Surround → Fire | Fire round whoever the missile hits, but not them |
| Surround → Missile → Fire | 8 missiles fly outward from round you |
| Missile → Heal → Surround → Fire | Heals the target, then a step later burns everything round them |

## Wheres

Each unlocks in this order (see Unlocks). Its tier is also its cost (see Mana cost). Ranges and numbers are first guesses, to balance by playing.

| Where | Tier | What it hits | Stacked (×2, ×3 ...) |
| ----- | ---- | ------------ | -------------------- |
| Touch | 1 | Touching distance in the direction faced | A wider arc each |
| Missile | 2 | Flies at about 4× running speed to a fixed spot (the target's when cast; it doesn't follow), hitting the first creature in its way, stopped by walls | Faster each |
| Surround | 3 | A ring round its centre, not the centre itself | A larger outer ring each |
| Beam | 4 | A line to the target and everything along it, stopped by walls | More beams at angles either side |
| Point | 5 | Exactly the target, instantly, nothing in between; needs a clear line of sight | One more creature each: the nearest on the same side (friend or enemy) as the first |

- Only within the same where step does a count stack; the same where in two steps, with or without an effect between them, is two hops.
- **Merged wheres** (owner, 2026-11-23; PR 10): different wheres in one step each lead on from what the one before hit, and the effects land on everything any of them hit: Missile + Surround → Fire burns the target and the ring round it; Touch + Missile → Fire what is touched and what the missile hits; Surround + Missile → Fire the creatures round you and what the 8 missiles hit. Separate steps (Missile → Surround → Fire) stay as they were: only the last step's hits take the effects, a second apart. Only the first where of the first step uses the caster's target; at most 5 wheres in a step.
- Hits need a clear line from where the where starts (as sight does), so nothing reaches through walls.

## Filters

**Self**, **Friend** and **Enemy**: free, allowed only in the first step, and always together with a where. They limit what the first step can hit, and only that step: later steps hit everything as usual.

- **Filters choose the first where's aim** (owner, 2026-11-23): **Self** is "do me instead", aimed at the caster whatever is targeted, and limits nothing it hits (Self + Surround is a ring round you). **Friend** and **Enemy** ask "is my target one?": the target if so, else the nearest of that side in the where's reach; none, and the spell fizzles. They still limit what the first step hits.
- **Self + Point ×2:** you and two friends. **Friend + Point ×2:** two friends, not you.
- **Friend + Surround → Heal:** heals only the friends round you.
- **A missile or beam with a filter** passes through what doesn't match: Enemy + Missile flies past a friend in the way.
- **A spell whose first step has no valid hit fizzles:** nothing happens, no Mana is paid, only the wind-up's time is lost. Enemy + Point ×2 with no enemy in sight fizzles.
- **Friends** are to be group members (built: groups plan PR 4), hirelings and pets; other players outside the caster's group are neutral. **Enemies** are anything hostile to the caster. Neutral creatures (timid animals, players outside the group) are neither, so only unfiltered spells reach them.
- Filters never add the +1 for an extra part (Mana cost).

## Effects

Each effect has its own skill (Skill tree) and does more the better that skill. Several of the same in a step make it stronger, exactly as casting it that many times. Mixed together in one step they may make something else, from a combination table (`shared::spell`, data like Alchemy's `TRANSFORMATIONS`): fire + water = steam is the first row, the rest filled in by the owner in the effects PRs. A mixture not in the table does each effect.

**Steam** (owner, 2026-11-23, PR 11): scalds and blinds: harm by the Fire and Water skills together, half again a fire's, resisted as fire is and not lessened by being wet; it puts out fires as water does, and leaves a short cloud over each spot and round it that blocks sight.

**Fog** (owner, 2026-12-19, fog plan PR 4, `docs/context/fog.md`): Water + Air, the second row of the table: harmless cover, cooler and longer-lasting than steam, thinning sight and muffling sound for sneaking. **Claude's choices**, for the owner to check: one pair is density 128 (`fog::FogDensity`; steam 255), so one cell thins sight and two hide; each pair after adds 32, up to 224, never as thick as steam; it lasts 20 s a pair (steam 5 s), over the same cells as steam (within the count's cells, at most 5); it is Neutral (never cast by itself from an automatic slot) and gives mobs no role; it practises Water and Air; where it meets steam each keeps its own end and the thicker shows; drawn as steam's puffs in a cooler white until the fog layer (fog plan PR 5); named "Fog", adjective "Misting". Found while building it: spell fog had only reached players' levels, so mobs saw through steam; it now lies on mobs' copy too. Spell ice still doesn't reach mobs' copy (a follow-up).

**Claude's choices in PR 11**, for the owner to check: harm before resisting follows Heal's line (12 to 120 a count) by the effect's own skill; resisting works as Defence does against blows, power ÷ (power + resistance) of it getting through (equals take half), power being the caster's attributes and skill (`combat::power`) and resistance the target's Aura with their Warding skill; ice's chill, which can't be shared out, is the ratio contest itself. Wet lasts 30 s a count and halves fire's harm, which dries; the chill lasts 10 s a count, a third slower; ice keeps water frozen 60 s a count within the count's cells; steam's cloud lasts 5 s a count. Fire lights a fireplace with kindling in its basket (a piece taken from it); a campfire only exists while it burns, so Fire has none to light (Water and steam put them out), and lanterns have no unlit state yet, so spells leave them alone. A first step that hits nobody lands on its spots instead of fizzling when the spell's first effect step does something to the place (Touch → Fire at a fireplace). Mobs keep no effects, so they can't be wet; a chill only slows them. Practice: Void's skill too when a reversed effect does something; steam's Fire's and Water's.

**Claude's choices in PR 12**, for the owner to check: lasting effects grow with the effect's own skill and stack by count, each count lasting as long again: Stoneskin and a Curse take 15% off blows a count (30% at 100% skill, never more than 75% in all), an Illusion adds 25% to Defence and Warding 25% to resistance to magic (50% at 100%), for 30 s a count; Earth holds still for 3 s a count; Poison drains Heal's line by the Poison skill (12 to 120) over 10 s a count. These are new bonus stats only effects give (`Defence`, `BlowHarm`, `HarmTaken`, `Resistance`), shown in the effect bar's popup. Paralysis is the energy it lasts spent at once, as a drunken collapse is, so it stops moving, attacking and casting alike; it takes hold by the ratio contest of the caster's Earth against Will and Warding, a Curse against Aura and Warding; a poison's harm a second is shared out by resisting as harm is, and so is Air's distance (a cell a count, two at 100%, at most 5 cells; the target's circle goes as far as walls let). Air pushes away from where the where came from (on yourself with no where, the way you face), a vacuum the other way. Cure ends eaten poison, a fungus's begun poison and a spell's (not one still hidden and to come); lifting curses ends a Curse and the curses on everything you wear (now known not to be cursed); Disillusion ends Illusions; Dispel ends every spell's effect, good and bad (wet, chill, all of these), not food's or potions'. Removing is never resisted. Mobs keep spells' effects too now (not saved): a spell's poison on a mob harms it each second as the caster's blow would, so it can die of it. Spells on players never kill (poison's drain stops at 1 Health).

**Claude's choices in PR 13**, for the owner to check: Haste adds 25% to speed a count (twice at 100% skill, at most double) and Slow takes 15% off (at most 75%), Blessing and Weakness the same on every attribute, a Light glows 6 cells (12 at 100%, at most 16), each for 30 s a count; Calm, Fear, Levitate, a Teleport waiting for its move and being held from teleporting 15 s a count. These lie on creatures as PR 12's do (new bonus stats `Speed` and `Light`). Slow and Weakness take hold by the contest against Aura and Warding, Calm and Fear against Will and Warding. Calm and Fear work on mobs only (players have no feelings for them to change): a calmed mob is unfriendly to nobody, stops fighting and fleeing and keeps nobody apart, until any harm (poison and bleeding too) takes the Calm off (owner, 2026-12-17), a frightened one flees the caster as far as from an enemy; mobs take Haste, Slow, Blessing and Weakness too, but not Light, Darkness, Levitate or Teleport. Light on a creature makes it glow, carried with it (its own light, as a lantern's, whichever reaches further); on spots with nobody, they glow for as long, drawn only (the server keeps none, so later comers see nothing). Darkness leaves a creature with no light of its own, a lantern's swallowed too, and ends a Light (a Light ends Darkness); Darkness on spots does nothing yet. Levitate makes holes and water footing (`clearance::Footing::Floats`), and a move no longer needs footing where it starts, so someone left over water or a hole when it ends can jump out. A Teleport's move is the player's next click on a cell they have seen, within 10 cells, in a clear line and with room to stand (`spell::may_teleport_to`), sent as its own message and checked again by the server, using the Teleport up; being held refuses a Teleport landing and its move. Mana gives the spell's cost shared between its targets, half at no skill and all of it at 100% (so Mana on yourself never gains you any); reversed, it drains Heal's line by the Mana skill a count from each, resisted as harm is, the caster getting back what was drained up to the cost; players only, as mobs keep no Mana to speak of. Identify finds out whether what players wear is magical, blessed or cursed (known to everyone from then on), and Conceal hides it again; it also finds the secret doors within its count's cells (at most 5) of where it lands (yourself, cast with no where), known to the caster from then on as one seen open is (`sites::find_secret_doors`), so a first step hitting nobody lands there. There are no traps yet, Conceal doesn't hide a found door again, and mobs show nothing.

**Claude's limits**, for the owner to check (2026-12-23): Mana remains the real limit; these only keep one spell to what a server can work through and clients can draw. An effect step holds at most 100 effects; a step passes on at most 500 hits, those nearest to where the spell was aimed (two exactly alike count once); at most 200 wheres a step are drawn, the rest hitting all the same. Mobs' spells too.

**Void** reverses every effect after it in its step; a second Void puts them back to normal. A step of Void alone dispels (owner, 2026-12-09): each Void cuts one count's time off the spell effect ending soonest, removing it once spent (2 Voids on 3 Lights leave one Light); spells' effects only, never potions, food, drink, coatings or fungi. A Void after the step's other effects still does nothing.

**Lasting effects cast again** (owner, 2026-12-09): on someone a spell's effect still lies on, the new time is added to what is left and each bonus keeps the stronger (`bonus::Effect::stacked_on`). A Light lasts 120 s a count (spots too). A spell with no where can be cast off levels (the world map, the Hall), on the caster alone; spells with wheres are still refused there.

| Effect | What it does | Reversed |
| ------ | ------------ | -------- |
| Fire | Flame damage; lights things that burn (campfires, fireplaces, lanterns) | Cold damage |
| Water | Gets things wet; puts out fires | Ice (freezes water to walk on, slows) |
| Air | Knocks back from the centre | A vacuum, pulling towards the centre |
| Earth | Paralysis for a time | Stoneskin: less harm from blows for a time |
| Identify | Learns about the target; cast on yourself, reveals what is secret about what you wear (magical, blessed, cursed); cast at an item (Identify ▸ on it), that item's alone; cast at the ground, finds secret doors and traps | Conceal: hides those secrets again |
| Curse | On a creature, less harm done by its blows for a time; on an item, it can't be taken off | Lifts curses |
| Illusion | Harder to hit: more Defence for a time | Removes illusions |
| Warding | Protection against magical effects, stronger the more stacked | Removes every effect, good and bad |
| Heal | Restores Health | Direct damage |
| Poison | Damage over time | Removes poison |
| Teleport | The target's next move goes there at once: a known cell in sight and in range, on floor, checked by the server | Prevents teleporting for a time |
| Light | Lights the place for a time | Darkness |
| Haste | Actions take less energy for a time | Slow |
| Calm | Calms a creature (the way into taming animals later) | Fear |
| Blessing | Attributes up for a time | Weakness: attributes down |
| Levitate | Floats over holes and water for a time | Brings floating things down |
| Mana | Gives Mana | Drains Mana; never giving back more than the spell cost |

- **Combat has no hit or miss roll**, so Curse lowers the harm a creature's blows do, and Illusion raises its Defence.
- **Effects for a time** are timed effects (`shared::bonus`), shown in the effect bar.
- **Resisting:** harmful magic is contested by the target's Aura, plus their Warding; paralysis, Calm, Fear and illusions by Will (the ratio contest from `abilities-skills.md`).
- **Friendly fire is allowed, never to death:** harm from a spell never takes the caster or a friend below 1 Health. Players can't kill each other with spells (no PvP yet).
- **Curse on an item** needs a way to target items, which comes later; casting on yourself covers what you wear for now.
- **Heal's amount** keeps today's line by Healing (12 Health at 0%, 120 at 100% for one Heal), whatever it costs.

## Mana cost

All in thousandths of a point, as Mana is kept.

- **An effect** costs 5, less the cube root of its skill's percentage, never below 1: 5 at 0%, 3 at 8%, 2 at 27%, 1 from 64%.
- **An effect step** costs its effects added up, plus 1 for each effect after the first: Heal 5, Heal ×2 11.
- **A where** costs its tier × its count, plus 1 for each extra. Its Form skill takes off up to 50%. It never costs less than 1, so Touch → Heal is never cheaper than Heal.
- **A where step** costs its wheres multiplied together, as the steps are (Claude's choice in PR 10, for the owner to check): Missile + Surround 2 × 3 = 6.
- **The spell** costs its steps multiplied together, paid all at once when the first step lands:

| Spell | Cost at 0% skill |
| ----- | ---------------- |
| Heal | 5 |
| Heal ×2 | 11 |
| Missile → Heal | 2 × 5 = 10 |
| Point ×3 → Heal | (5 × 3 + 2) × 5 = 85 |
| Missile → Heal → Surround → Fire | 2 × 5 × 3 × 5 = 150 |

A median character starts with about 20 Mana (`shared::vitals`), so long spells come with Mana grown and skills learned.

## Unlocks

The number of wheres a caster can use is ⌊∛(Magic% × 6)⌋, Magic being the `magic` node's own value. Practice halves as it flows up, so Magic gets a quarter of what a leaf gets; Form practice feeds it too, which roughly halves these.

| Unlock | Magic | Casts at 8 practice, one leaf |
| ------ | ----- | ----------------------------- |
| Touch | 0.17% | 1 |
| Missile | 1.3% | 2 |
| Surround | 4.5% | about 46 |
| Beam | 10.7% | about 600 (under an hour) |
| Point | 20.8% | about 4,500 |

Filters are known from the start.

## Practice

- **An effect's skill is practised only when it changes something:** Health restored, harm done, a fire lit or put out, a secret found, an effect added or removed. Heal on yourself while whole teaches nothing.
- **A where's Form skill** is practised when an effect it carried did something.
- 8 a time, as Heal is now, at most once per skill every 5 seconds (`skill::Windows`). Familiar foes don't reduce it, as now.

## Casting

- A wind-up before the first step, as other abilities have; cancelled by moving or Esc until it lands. After that the steps go on whatever the caster does.
- Refused when there isn't enough Mana (the bar shows it as unusable).
- **The Way Inn:** anything beyond self is refused there, as fighting is.
- **Automatic casting**, worked out from the effects:
  - helpful effects only: when the first step's target (yourself, or a friend) is below a quarter of their Health;
  - harmful effects only: when an enemy is targeted and in reach;
  - mixed: by hand only.

## Spellbook, panel and action bar

- **Spellbook** on the sheet, kept by the server like the recipe book (`shared::recipe`'s `RecipeBook`): each spell with a name (the player's own, or an automatic one) and a favourite mark. Favourites stay at the top of the list. 100 spells (first guess).
- **Automatic names** from the steps, worded through `shared::lang`: Heal, Healing Missile, Ball of Fire.
- **Editing:** removing a spell puts its design back into the panel; adding it again stores it anew.
- **New characters' books** start with Heal and Healing Missile, and bars holding the Heal ability hold the Heal spell instead.
- **The design panel**, as Alchemy's and Cooking's: what can be used along the top (the wheres unlocked, the filters, the effects), dragged down into a row of steps, a where step taking filters in the first place, an effect step taking effects in order; no counts on the panel (owner, 2026-11-23): a where or effect used more than once is added again, and each step holds wheres or effects, never both, one under another (the rules still count them: Missile, Missile in one step is Missile ×2); wheres drawn round, filters as octagons, shown only when used, only ever in the first step above its where; reordered, dragged off; the cost, the unlocks and what is wrong shown as it is built; Save, which asks for a name or keeps the automatic one.
- **The action bar** takes spells from the spellbook (a new `BarThing::Spell`), by hand or automatic.
- **On screen:** each where drawn as it happens (sparkling bolts in flight, beams, rings and spheres, a flash at a point), coloured by its effects.

## Skill tree

Magic's Wild branch goes. Draft of the new branch (attributes as `skill/branches/magic.rs`):

| Branch | Leans on | Leaves |
| ------ | -------- | ------ |
| Arcane | Intellect | Fire, Water, Air, Earth, Void, Teleport, Haste, Levitate, Mana |
| Divine | Empathy | Healing, Warding, Blessing, Curse, Poison, Calm |
| Insight | Perception, Intellect | Identify, Illusion, Light |
| Form | Intellect, Will | Touch, Missile, Surround, Beam, Point |

Wild's practice moves when saves load: Beasts to Social's Animals, Plants to Earth, Weather to Air. Illusion's moves with it to Insight.

## PRs

1. **Skill tree:** Form and Insight, the new leaves, Wild gone with its practice moved; this plan, the decision and the context table. Shared only (built).
2. **The rules** (`shared::spell`): a spell's steps, wheres, filters and effects as data, checking a design (unlocks, 10 steps, filters only first and with a where), costs, automatic names, the combination table, the automatic casting rule. Needs 1 (built).
3. **Where hits** (shared): Touch's arcs, Beam's lines, Surround's rings, Point's targets, a missile's path, filters and sides, line of sight; pure functions both sides use (`shared::spell`'s where hits, built). Needs 2.
4. **Spellbook and the Magic ability** (shared and server): the book on the sheet, messages to store, rename, favourite and remove spells, new characters' book. Needs 2 (built).
5. **Casting on the server:** steps a second apart, Self, Touch, Beam, Surround and Point, Heal as an effect, fizzling, Mana, practice, the inn, never to death; the Heal ability gone and bars moved onto the Heal spell, and the client's bar taking spells (by hand and automatic). Needs 3 and 4 (built: server `connections/cast/`, `shared::spell`'s `SpellKey`, `cast.rs`, `spare.rs`, client `abilities/spells.rs`; missiles land at once until PR 6; harm to the caster and friends stopping at 1 Health is `spared_harm`, used once there is harm, PR 11).
6. **Missiles in flight** (server, client following them); Healing Missile in new books. Needs 5 (built: `shared::spell`'s `flight.rs`, server `cast/flight.rs`, `MissileNews`, client `common::Missiles` and `dungeon_map/missiles.rs`, a glowing ball until PR 7; several missiles in one step: the next step starts once the last lands).
7. **Drawing wheres** (client): bolts, beams, rings, points, sparkles. Needs 6 (built: `shared::spell`'s `Look` and `Shown`, `protocol::SpellNews`, client `dungeon_map/spell_fx/`; the debug API's `client.cast` and `client.set_skills`).
8. **The spellbook page** (client): the list with favourites at the top, names, removing, dragging to the bar. Needs 5; any order with 7 (built: the Character panel's Spells tab, P, `abilities/spellbook/`; Remove asks first; since PR 9 the design goes back to the design panel; since 2026-11-28 the Magic panel's Grimoire tab, Edit loading a spell to change and Replace keeping the change, crafting panels PR 1).
9. **The design panel** (client). Needs 8 (built: client `spell_design/`, opened by Magic; Remove on the Spells tab put the design back there, `EditSpell`; since 2026-11-28 the Magic panel on `craft_panel`, Grimoire's Edit does).
10. **Merged wheres** in one step (added after PR 9). Needs 9 (built: `WhereStep::more`, `part_hits`, `step_hits`, `launch_part`, `shown_part`; the server's casting a where at a time within a step; the panel merging a where dragged onto a where step).
11. **Effects: Void, Fire, Water** (and cold, ice, steam), resisting by Aura and Warding's place in it. Needs 5 (built: `shared::spell`'s `harm.rs`, `acts.rs`, `condition.rs`; `dungeon::Cell::Ice` and clouds; server `cast/harm.rs`, `conditions.rs`, `place.rs`, `sites/spell_marks.rs`, `spell_fires.rs`; Heal reversed harms too).
12. **Effects: Air, Earth, Poison, Curse, Illusion, Warding.** Needs 11 (built: `shared::spell`'s `lasting.rs`, `ending.rs`, `knock.rs`; `combat::Guard`; bonus stats `Defence`, `BlowHarm`, `HarmTaken`, `Resistance`; server `cast/lasting.rs`, `ending.rs`, `knock.rs`, `entities/spells.rs`; the client holding still while paralysed).
13. **Effects: Identify, Teleport, Light, Haste, Calm, Blessing, Levitate, Mana**, and a players' wiki page on magic. Needs 11; any order with 12 (built: `shared::spell`'s `utility.rs`, `under.rs`, `teleport.rs`, `mana.rs`; `clearance::Footing` and `Gait::of_sheet`; `ClientMessage::Teleport`, `SpellNews::Light`; server `cast/identify.rs`, `mana.rs`, `messages/teleport.rs`, mobs' pace, Calm and Fear; client `player/teleport.rs`, spell lights among the fixed lights; `docs/magic.md`).

## Left for later

- Curse on items chosen from the inventory; Darkness on spots. (Identify on items is built: FAB menu on items PR 2, Identify ▸ on an item, `SpellbookAsk::CastAtItem`; traps for Identify to find: traps plan PR 10.)
- Calm and Fear on players; Light and Darkness kept on levels for later comers.
- Parties, hirelings and pets as friends.
- Mobs designing spells. Mobs casting is built (mob combat abilities plan PRs 3 to 5: they cast the grimoire's spells, `docs/context/shared/grimoire.md`, choosing when by a style of their own, `docs/context/mob-behaviour.md`), at a quarter of the harm, by hand-written scores (the casters' brain was trained but not switched on); Escape spells are never chosen yet (`todo-mob-combat-leftovers`).
- Learning rare effects (Teleport, say) from books or trainers, if not every effect should be open from the start.
- The rest of the combination table.
