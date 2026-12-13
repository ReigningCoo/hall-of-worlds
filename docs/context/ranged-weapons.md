# Ranged weapons plan

Handheld weapons shot or thrown by muscle alone, their ammunition, holders and spanning tools, the shooting rules, and mobs using them. In 9 PRs, all built; PRs 7, 8 and 9 could land in any order once PR 6 was in. The owner's decisions (2026-11-29 and 2026-11-30), planned in chat local_3384dc26 ("Ranged weapons"); this file is now the source for them. Research: `research-ranged-weapons.md`. Marked **(built)** as each PR lands.

## Owner's decisions

- Handheld only. Siege engines and mounted engines are a separate later task (`todo-siege-engines`).
- Nets and bolas are in, catching rather than harming. Entangling: bolas trip or slow, nets hold until cut or struggled free, lassos hold while pulled.
- Poisons coat a weapon or ammunition: enough to cover its harming part, within reason. A sheaf of arrows, one weapon or a handful of darts is each one coating. For ranged and melee weapons alike (PR 8).
- Every projectile is a physical item. A miss flies on until it hits a creature, wall or floor or runs out of momentum, then drops to be picked up. Hitting something hard (a wall, armour) may break it: a "Broken arrow" and the like for now, real item health later. Broken arrows and deformed bullets can still be shot, much worse.
- Fire arrows are in, with little fire damage until there is more to burn.
- Ammunition stacks as its own items; a sheaf of arrows is 24. Reloading from the inventory is much slower than from a holder on the belt (a quiver for arrows, a bolt case, a shot pouch for stones, bullets and darts).
- Spanning tools (belt hook, goat's foot, windlass, cranequin) are their own items carried on the belt. They shorten reloading and are never required, even for the heaviest crossbows: without one, spanning is just very slow.
- One Ranged Attack ability for every ranged weapon (as Attack is for melee), learned the first time a ranged weapon is wielded.
- Metal bows exist, far rarer than other bows, asking much more Strength.
- Returning boomerangs are caught again; nets and harpoons come back on a line.
- Arrows left in a body are recovered when butchering or looting it.
- No slingshots, no kunai, no stringing action, no damp weakening composite bows, no recasting lead bullets (later, with smithing).
- Skill tree: blowguns under ranged; spear-throwers and entangling under thrown.
- Shields: pila and angons in a shield fall out at once, lowering its bearer's Defence for about 5 s; shields holding ammunition (plumbatae in the hollow) give storage shown in the middle of the inventory. Both built by the shields plan's PR 4 (`docs/context/shields.md`).
- Mobs use ranged weapons too (PR 9).

## Ranged weapons as items (PR 1, built: `shared::ranged`)

- `shared::ranged` built the way `shared::blade` is: families, designs (specific and generic names, each specific one with its generic), spans of length and draw weight per design, rolled properties (construction, profile, materials, spanning, weights), weights from size and material, grid cells, hands.
- Families with their own items: bows (self, longbow, flat, composite, recurve and reflex; laminated; metal bows far rarer), crossbows (by spanning class, hand to cranequin, and the repeating crossbow), slings and staff slings, darts (thrown darts, plumbatae, shuriken, chakrams, throwing irons), throwing clubs (throwing sticks, kylies, knobkerries, rungus, waddies, valari), boomerangs, bolas, throwing nets, lassos, blowguns and spear-throwers.
- As built (Claude's): javelins, pila, angons, harpoons, throwing knives and throwing axes are already blades (`shared::blade`: Javelin, Pilum, Harpoon, Assegai, Throwing Knife, Throwing Axe, Francisca, Tomahawk), so they stay blades, held and swung like any, and `ranged::thrown_blade` says which blades are made to be thrown and under which thrown skill. The Angon is added to blade's spears.
- Strength asked by draw weight (`shared::requirement`): a bow's draw at an ordinary size, a crossbow's divided by how much its spanning class helps; metal bows ask half again more.
- Skill tree: blowgun under ranged; dart, club, boomerang, spear-thrower and entangling (bolas, nets and lassos, one leaf: the tree goes no deeper) under thrown.
- Items: an `ItemKind` per family (Boomerang kept), `ItemForm::Ranged`, held in the hands (two for bows, crossbows, staff slings and blowguns), Give Item (main material asked for), shops (fletchers bows, weaponsmiths crossbows and darts, carpenters clubs, boomerangs and spear-throwers, leatherworkers slings, bolas and lassos), values from materials, and the popup's draw weight and spanning.
- New materials: Yew and Hazel (woods), Bamboo (plant), Sinew and Gut (as leather), Lead (metal).
- Placeholder pictures; models are PR 3.

## Ammunition, holders and reloading (PR 2, built: `shared::ranged`'s `ammo`, `takes`, `reload`)

- Ammunition as counted items: arrows by head (bodkin, broadhead, barbed, trilobate, blunt, fire, whistling, flu-flu), bolts (bodkin, broadhead, blunt, fire), sling stones, clay shot and lead bullets (one kind, Sling Shot), blowgun darts and clay pellets, spear-thrower darts; shafts of wood or bamboo; stacking by make; a sheaf of 24 arrows, which shops sell as one stack. Broken arrows, bolts and darts and deformed bullets still usable, much worse (40% accuracy, 50% harm, first guesses); stones never break and clay shatters (PR 4).
- Which ammunition each weapon shoots (a bullet crossbow shot and pellets), and where a shot comes from: a tied holder first, whole ones before damaged.
- Belt holders: quiver (arrows), bolt case (bolts), shot pouch (shot, blowgun darts, pellets), limited by weight; spear-thrower darts have none.
- Spanning tools as belt tools (belt hook, goat's foot, windlass, cranequin), only speeding spanning: the quickest of hands and tools is used.
- Reload rules: from a belt holder fast, from the inventory four times slower; spanning by draw squared over the tool's advantage, plus its set-up (first guesses for PR 4 to tune).
- Give Item (a make dropdown, the shaft as its material), shops (fletchers, weaponsmiths, leatherworkers, carpenters), values (shafts, lead, stones and clay as raw goods, damaged a quarter), popup lines (what shoots it, damaged, a tool's use). Placeholder pictures; models are PR 3.

## Models and wiki pages (PR 3, built: `client: item_art`'s `ranged`, xtask `wiki`'s `ranged_*`)

- 3D models for every family, its ammunition (broken and deformed ones too), the belt holders and spanning tools (`client: item_art`), black outlines as always.
- Weapons held on creature models (blades too, which weren't before): held blades and ranged weapons are in `Inventory::shown`, drawn in the hand on the 3D model only (as built, Claude's: a lone bow in the left hand, long ones upright, coils and nets hanging, the rest forwards).
- `cargo xtask wiki` pages: `docs/ranged-weapons/` (Ranged weapons under Items, after Weapons), a page per family and per named design with its picture (`--pictures`, `docs/assets/ranged-weapons/`), the ammunition, holders and tools on the overview.

## Shooting rules (PR 4, built: `shared::ranged`'s `held`, `timing`, `power`, `split`, `accuracy`, `flight`, `breaking`, `shot`; `shared::combat`'s `shot.rs`; `Ability::RangedAttack`)

- Ranged Attack, learned on first wielding a ranged weapon.
- Timing (draw, aim, loose; reloads), damage from draw weight or thrown weight and the head's split, accuracy by skill, range and Perception.
- Physical flight to a creature, wall, floor or the end of its momentum, then on the ground; breaking on hard hits.
- Ranged hit locations (`shared::hit_location`); fire arrows' little fire damage.
- As built (Claude's, first guesses): energy from draw (bows only as far as Strength draws them) or speed by muscle, harm by its square root; no Defence against shots, the rolled spread being the miss, so whoever is in the way is hit; flat flights at the shooter's height to a wall or the end of momentum (45° range, at most 64 cells; flu-flus 30 m); breaking by chance on walls, armour, flesh and floor; practice to the weapon's node (`HeldLauncher::skill`); thrown blades thrown by Ranged Attack too. Numbers in `docs/context/shared/ranged.md`.

## Server (PR 5, built: the server's `connections/combat/shoot`, `entities/shot.rs`; `protocol::ShotNews`)

- Flights in stretches like spell missiles, through armour, misses as ground items, ammunition left in bodies recovered by looting and butchering, practice, noise (`shared::noise`).
- As built (Claude's): with a target in sight the shot is aimed at it, with none the way the player faces (the client turns them first, PR 6); refused in The Way Inn. The ammunition (or the thing thrown) leaves the inventory only as it is loosed, so calling a wind-up off costs nothing. Another player met stops a shot but takes no harm (no fighting between players yet). Arrows, bolts, darts and thrown blades stay in a living mob they hit, falling with its things when it dies (by an animal's corpse rather than inside it); shot, clubs, boomerangs and bolas fall at its feet. Thrown things never break yet (item health later). Shots fly on if the shooter leaves the level, and are lost if they disconnect. Noise: loosing 4 cells, a shot striking anything but the floor 6.

## Client (PR 6, built: `client: abilities`' `shoot.rs`, `shot_bars.rs`; `dungeon_map`'s `shots/`; `ground`'s `ammo.rs`; `item_art`'s `flying.rs`; `shared::ground::Load::Ammo`)

- The action bar's Ranged Attack, aiming at a target or a spot, draw and reload bars, projectiles drawn in flight, picking them up.
- As built (Claude's): with a target it shoots at it from where the player stands (no walking into range); with none, using it starts choosing a spot (shown as on, with a bar saying so), the next click or tap on the ground turning the player to it and shooting that way; Esc, moving or using it again stops. Automatic like Attack: at an enemy targeted, in range (`ranged::shot_range`) with no wall between (`clear_shot`). Bars: "Drawing" (bows, slings, spear-throwers), "Aiming" (crossbows, blowguns) or "Throwing" for the wind-up, then "Reloading" ("Spanning" for crossbows) for the rest of the wait. In flight: the item's own model (`item_art::flying_pieces`) at shoulder height, point first, thrown things spinning, dropping at the end of a flight that runs out of momentum, seen only where the player sees. On the ground: a pile of nothing but ammunition is drawn as up to three of it lying (`Load::Ammo`, protocol 186), anything else (thrown clubs and blades too) as a bag; picked up as bags are.

## Boomerangs, lines and entangling (PR 7, built: `shared::ranged`'s `back.rs`, `entangle.rs`; the server's `combat/shoot/back.rs`, `hold.rs`, `entities/entangle.rs`; `dungeon_map`'s `shots/held.rs`, `lines.rs`; `effect_bar`)

- Boomerangs return to be caught; nets and harpoons on lines pulled back.
- Entangling effects: bolas trip or slow, nets hold until cut or struggled free, lassos hold while pulled.
- As built (Claude's, first guesses): every boomerang returns (there is one design): one that falls short of a wall flies back to where it was thrown from at 70% of its speed, caught by a roll on its skill and Agility (half at no skill, at most 95%) if the thrower is within 1½ cells, into the hands or else the pack; otherwise it lies there. One hitting a wall or a creature drops. Lines: nets 10 m, harpoons 12 m, lassos their length; whatever stops (or lets go) within reach of its thrower on the level is pulled in at 4 m/s, harpoons never staying in a mob. Bolas on the legs (or beasts' legs, up to Large) trip 2 s then slow 40% for 6 s more; elsewhere they only slow; they harm as clubs and fall at the feet. Nets and lassos harm nobody: a net holds still for 8 s (a lasso 6 s) × (100 + Entangling)% × quality ÷ Strength against the median, halved with a cutting blade held, 2 to 20 s, as struggling and cutting free; a lasso holds a second at a time only while its thrower stays on the level within its length. Held means no energy, as a spell's paralysis. Entangling effects are `bonus::Source::Entangled`, shown on the effect bar. Players are never caught yet: other players' shots don't touch them, and mobs throwing is PR 9. Lines are drawn as thin ropes from the thrower; a net or lasso holding someone is drawn lying over them.

## Poison coatings (PR 8, independent)

- Built (`shared: coating`): a Paste's harmful doses coat whatever cuts or stabs (blades, arrows and bolts but blunt heads, blowgun and spear-thrower darts, thrown darts and chakrams; never bows, slings, shot or blunt throwers), dropped on it in the inventory (`ClientMessage::Coat`). One paste a weapon, a sheaf (24) or a handful (6) of stacked thrown things; a larger stack is refused. A blade's coating lasts 3 hits, ammunition and thrown darts 1 each (Claude's proposal). A coated blow or shot that harms by a cut or stab lets the poison in: Health (and Mana) drained 5 a step over 10 s as from the striker, attributes a point lower a step for a potion's time by the paste's quality (`bonus::Source::Coated`). Mobs only for now (no fighting between players; mobs' weapons aren't items). The item popup says "Coated with poison: N hits left" and its doses as known. Coating a held weapon means taking it into a grid first (the clothes panel takes no drops onto worn items).

## Mobs with ranged weapons (PR 9, built: `shared::mob`'s `ranged_gear.rs`; the server's `entities/archer`, `connections/combat/shoot/mob.rs`, `on_player.rs`)

- Bandits and hunters with bows, slings and javelins: keeping their distance and shooting (`server`'s `entities/choice`).
- As built (Claude's, first guesses): there are no bandits, hunters or guards among the mobs yet, so the people kinds that go armed carry them: goblins (35% a sling or a bow), kobolds (35% a sling or a blowgun) and orcs (30% a bow or a crossbow), rolled apart from the rest of their gear and held before any blade, with ammunition for it (12 arrows, 10 bolts, 15 sling shot, 10 blowgun darts) in their pack, reached for as from a player's pack (four times slower than a belt holder). One going after an enemy shoots by the same rules as a player (timing, launch, spread by Strength and Perception, physical flights) at no skill, mobs having none yet, at anyone within its range (at most 16 cells) with nothing in the way, standing where it is; it walks nearer when out of range or sight, steps back to the furthest free cell from anyone within 2 cells, and fights hand to hand when cornered or out of ammunition: since the mob combat abilities plan's PR 1 with a sidearm it draws (a knife, dagger or axe, hung at its belt or in its pack), putting what it shoots with in its pack, or dropping it at its feet when too long for the pack (then only once out of ammunition), and swapping back once it has ammunition and room (more than 4 cells from its enemy). Since that plan's PR 2 it keeps a range by its weapon (a third of how far it shoots, 4 to 8 cells), backing off a step between shots, and is cornered when no free step takes it further (`entities/cornered.rs`). The scorer is unchanged: shooting is how an archer attacks. Shots meet anyone in their way; a player hit is harmed through their armour as by a blow (less on Easy, more on Hard), a mob as by a player's shot (its pack defending it). What a mob shot leaves its pack (`take_mob_ammo`), so only what is left is found on its body; what was shot lies where it stopped or stays in a mob it hit. Javelins, bolas, nets and lassos are not thrown by mobs yet (no throwing their only weapon away), so nothing entangles a player yet; poison coatings on mobs' ammunition are left for later.

## Later

- Siege engines (`todo-siege-engines`), stringing and damp, recasting bullets, archers' gear (bracers, thumb rings, tabs).
- Left by PR 9 (`todo-ranged-leftovers`): mobs throwing javelins, bolas, nets and lassos (needing an `entangle_player`, and players caught held as a spell's paralysis holds them), mobs cutting themselves out of nets, mobs' ammunition coated with poison and poison reaching players, mobs' skills for aim and reloading, belt holders on mobs, real bandits, hunters and guards. Left by the mob combat abilities plan (`todo-mob-combat-leftovers`): archers holding a launcher never judge better launchers or sidearms, and a launcher too long for the pack is dropped rather than slung.
