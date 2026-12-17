# Companions plan

Creatures that follow a player: **hirelings** (people of the playable races, hired at town Inn and Tavern doors, paid, told how to behave within their skills) and **pets** (animals with instinct only, protecting their owner, with a little training). Both follow their owner everywhere, are shown under them down the left of the screen, are knocked out rather than killed, and are kept at The Way Inn by beds and pet beds. Escort quests' escortees become quest hirelings. It leaves room for later companions (mounts, beasts of burden, legendary followers). 15 PRs.

What it builds on:

- **Escorts** (`quests.md`, PR 9): a mob following one character inside sites and onto the world map at the slower's pace, with a "lost" dot: the core of a companion's following.
- **Groups** (`groups.md`): members down the left (`client: group`'s `entries.rs`, `bars.rs`), minimap dots (`group_dots.rs`), spells' Friend (`connections/group/mates.rs`), shared inn instances.
- **Mob behaviour** (`mob-behaviour.md`): the scorer (`entities/choice`), bands and `relation`, archers keeping range, casters choosing spells by role, drinking, desire and looting, `Intention`s. A companion is a mob whose band is its owner's.
- **The skill tree:** `social` has **Animals** (Empathy) and **Leading** (Presence), the homes of taming, training and the limits.
- **The FAB menu** (talk, trade, group ▸ on creatures) for orders; **The Way Inn** and town doors for where hirelings are found and kept; **trade** for paying and equipping.

## Owner's decisions (2026-12-16)

### One core: the companion

Pets and hirelings share one layer (`shared::companion`): an owned mob (owner's character id, kind Pet or Hireling, name, stance, learned tricks or orders, wage), **saved with the owner's character** (not with a site), leaving and arriving with them (logging out takes it from the world, logging in brings it back beside them), following across levels, stairs, the world map, the Hall and the Inn (the escort code). It is Kin to its owner and Ally to the owner's group: never harmed by their spells' Friend filter, fighting the owner's enemies, never attacking them.

### Stances (both) and orders (hirelings)

- Stances for every companion: **Follow**, **Stay here**, **Guard me** (defend only), **Assist** (attack my target), **Free** (fight what it would), **Passive** (flee, never fight).
- Pets get only stances and their trained tricks; they choose *how* to fight by instinct (the race's behaviour).
- Hirelings get a **behaviour script**, in the manner of Baldur's Gate 1 and 2's AI scripts: each starts on a **default that fits its skills and equipment** (its rolled sheet, gear and spells decide: a bow and Ranged → Archer; healing spells → Healer; a shield and Defence → Guardian; a heavy weapon and little fear → Berserker; offensive spells → Caster; a light blade and Sneak → Skirmisher), and the owner can **override** it from a dropdown in the Companions panel. Scripts are built on the mob brains there are (the `entities/choice` scorer, archers' `keep_range`, casters' roles by `MagicStyle`, drinking, `Intention`s, brain nets per category): a script is mostly a set of weights and switches over those (which roles to cast, range to keep, when to drink, courage, whom to protect), so more specialised ones can be added later as data. A script needing what the hireling lacks (Healer with no healing spell) is greyed with a reason.
- Per-hireling toggles in the panel (as Baldur's Gate's): use potions, cast spells, pick up coins, hold position.
- Given from the FAB menu on the companion (stances) and from the Companions panel (stances, script, toggles; also a section of the Group panel). Sent as intents; the server checks them.

### Finding hirelings: town inns and taverns

A **hireling board** in towns' **Inn** and **Tavern** buildings (`site/town/kind.rs`), reached by clicking the door as shops and quest givers are (`client: talk`): the door's panel gains a Hirelings tab. Refreshed each world-time day, rolled by the server from the town's seed, the building and the day (deterministic, like dailies). A handful of candidates (more in larger towns), each with race, default script, a rolled sheet, skills and gear, a quality, wage and a line of flavour (`shared::story` names). Not in The Way Inn (it only keeps them). Talking to any NPC (a TODO) can later add one-off hirelings met in the world.

### Paying hirelings

A **daily wage** (per world-time day, paid up front from carried coins when hired and each day after) **plus an optional coin share** of coins picked up while they are with you (agreed when hiring; a higher share, a lower wage). Items stay the player's. **Morale** (0–100) feeds their courage in the scorer; at zero they leave.

- Falls: a missed wage, being left at low Health, being knocked out.
- **Gifts** raise it, up to a cap (Claude's guess: 75): a coin **bonus** given through the trade window, or equipment (below), by its value against their wage.
- **Deeds** raise it to the top (100): battles won with them, bosses killed, puzzle safeties solved, quests handed in while they are with you.

### Equipping hirelings through trade

The trade window (T, `client: trade`, NPC trades already built) works with your hirelings: offer gear and they show interest only in what is **better for them** (the mob looting rules: `combat::ideal_damage` 10% more for weapons, 5% more cover or protection for shields and armour, potions they would drink); **significantly worse** items are refused in the window. On completing, they change into what they took (`Mob::regear`, with the changing-clothes time) and hand back what it replaced into the receive box. Given gear is theirs; when they leave or are dismissed they keep it.

### Taking gear back: only while they are knocked out

A knocked-out hireling can be looted like a body (the Character panel opening on what it holds and wears, as `client: butcher`'s corpses do); this is the only way to take back what was given. The owner can't attack their own hirelings to bring this about (the server refuses it), though they may hold back in a fight.

- **Morale on being knocked out** falls more when the owner wasn't fighting at the time (no blow or cast by the owner in the last few seconds), in proportion to the harm the hireling took in that fight.
- **Morale on losing items** falls by the gift value in reverse (what the item would have raised it by, without the gift cap), so taking gear hurts as much as giving it helped. It never falls below 1 from this, so they don't walk out at once, but they will leave soon unless made up to quickly (the wage missed or a knock-out next takes it to 0).

### Escorts become hirelings

An escort quest's escortee joins as a **hireling for the quest's duration** (no wage: the quest pays), shown, ordered and knocked out like any hireling.

- **Needs a free hireling slot:** accepting an escort quest (or meeting the escortee) is refused with a reason if your hireling limit or the group's slots are full.
- **Won't leave its planet:** it refuses the Hall's gates (and The Way Inn's way in); trying says so and it stays behind, waiting.
- **Grows angry when it takes too long:** morale falls with time since it joined (Claude's guess: past twice the walking time home, a step every few minutes), and when knocked out; gifts raise it as usual. At 0 it sets off home alone and the quest fails (Claude's choice).
- Never kept at The Way Inn, never looted, gone when the quest ends.

### Pets: bought or tamed

- **Bought** from towns (a kennel or stable seller, or farms first as eggs and livestock are), already tame: dogs, cats, birds; limited by what `livestock` keeps.
- **Tamed** with a Tame ability: a wild animal that is Unaware or calm, food it eats (its diet from `livestock` and `behaviour`), a check of Animals against its Will and temper; young animals easier, predators harder, never hostile monsters or peoples.
- **Training:** tricks learned per pet over repeated sessions (practice on the pet, like a skill), capped by the kind's Intellect: **Fetch coins** (picks up coins in sight and brings them), **Scout** (ranges ahead, comes back, marks found things), **Search / Track** (finds hidden things and trails by its nose), **Guard spot**, later **Carry** for beasts of burden and **Ride** with riding.
- Pets have no magic: only a Health bar.

### Limits

- **Skill limits** (how many of each you can have with you): pets `max(1, ⌊∛(Animals %)⌋)` → 1 at first, 2 at 8%, 3 at 27%, 4 at 64% (5 at a specialised 125%); hirelings the same from **Leading**, practised once every 2 minutes while a hireling is with you (a longer window than `skill::Windows`' 5 s). Taming and Training are leaves under Animals.
- **With you at once:** pets and hirelings together at most the group size (`HOW_GROUP_SIZE`, 6).
- **Hirelings take group slots:** players + pending invites + every member's hirelings ≤ the group size. A solo player is a group of one for this. Pets take no slot.
- **Left at The Way Inn:** companions you own but don't bring stay in your own room, one hireling a **bed**, one pet a **pet bed** (basket). Room tiers give more beds and floor; beds and pet beds are furniture (Woodwork makes them, Place puts them down), so a bigger room means more companions kept. This makes **buying room tiers** (a Way Inn leftover) part of this plan. Left companions are seen in your room (sitting, sleeping, as inn folk) and are called to you or left there from the Companions panel while you are at the inn.
- Owning: you may own as many as you can keep (with you + beds); hiring or taming one with no room is refused with a reason.

### Knocked out, not dead

At 0 Health a companion is **knocked out where it falls** and stays with you (lying, as `common::Lying`; enemies leave it be; following you if you leave the level, carried along as an escortee is). It gets up once healed (a Heal spell, a potion given) or by natural recovery (Health refilling as out of combat; Claude's guess: stands at 25%). If it stands while a fight is still going on, its **flee threshold is much higher** for the rest of that fight (fear from being hurt counts double, Claude's guess), unless its script ignores fear (Berserker, and pets of fearless races). Being knocked out lowers a hireling's morale; no trip to the inn.

### On screen

- Down the left: each companion under its owner, smaller (about 32 px picture), indented so it sits right-aligned; hirelings with Health and Mana (Mana only if they have any), pets with Health only; effects as members'.
- Not in a group: the player's own companions show at member size, as if they were members.
- Minimap dots in a companion colour; name over the token; hover says whose it is ("Brindle, Ana's dog").

## Claude's choices (owner may change)

- **Wages while kept:** a hireling left at the inn takes half wage (a retainer, `Pay::retainer`, rounded up); missed, morale falls as with you.
- The gift cap 75, a new hireling's morale 60 (`HIRED_MORALE`), the largest coin share 50% (`MOST_SHARE`).
- Pets keep morale at 100 and no pay; scripts and toggles are hirelings' only (`Companion::script` `None` means the default its skills and gear suit).
- Escortees count as hirelings for Leading's limit and group slots (`CompanionKind::is_hireling`).
- Taming and Training lean on Animals' Empathy.
- PR 2: a companion follows beyond 3 cells (`FOLLOW_GAP`); Stay keeps to the cell it was on when told, but still comes along when its owner changes level; it is never harmed by its side (owner, group mates, their companions) and Heal's spells see it as Friend; Assist goes for whoever its owner harmed in the last 10 s; shaken on getting up always (unless fearless: a race with full courage), until 20 s with no enemy seen; brought along as it is (Health too) across levels, the world map and the Hall, but made again from its save at full Health (or knocked out) after its owner changes planet or logs in; not shown on the world map or in the Hall yet.
- PR 3: in a group the player's own companions come first, small (the player isn't in the list); their colour on the maps is teal (`COMPANION_RGB`), drawn only for companions seen (one kept out of sight on Stay has no dot); every companion seen is named over its token, anyone's; seen companions are told whose they are to everyone (`EntityLook::companion`), so strangers also see one lying when knocked out and hover "Brindle, Ana's wolf"; a hireling's hover is "Tom, Ana's hireling", an escortee's "Tom, escorted by Ana"; companions are not players to the client (no Trade, Tell or Group on them).
- PR 4: the stance it holds is greyed in Stance ▸ (with what it does) rather than marked; own and group mates' companions are never `Hostile` in the menu (no Attack on them); the Companions panel has no key of its own (it opens from the Group panel and the menu); refusals are short notices at the top.
- `CompanionAsk::Rename` and `Dismiss` (a hireling leaves with what it was given, a pet goes free) from the start; calling and leaving at the inn come with PR 5.
- PR 5: the pet bed is a **Pet Basket** (`furniture::Bed::Basket`, 1 × 1, 2 kg), a bed's design, so Woodwork makes it as any bed and Place puts it down; every bed, single or double, keeps one hireling (owner: "one hireling a bed"), so a new character keeps one hireling (tier 1's single bed) and no pet until a basket is put down. Kept pets lie in their basket; kept hirelings stand on the free cell beside their bed (`inn::KeptSpots`), on Stay there. They are on the level only while their owner is upstairs in the inn, and seen by their owner alone (`Mob::seen_by`, as Garrick's welcome). Leave here and Call work anywhere in the inn (ground floor too), greyed elsewhere; one left while its owner is upstairs walks to its bed, one called walks to them. A new companion that can't be with you goes to a free bed or basket, else it is refused (`NoRoomForHireling`, `NoRoomForPet`); escortees are never kept (`NotKept`). A bed or basket keeping someone can't be lifted. Kept ones aren't shown down the left. Dismiss has a panel button asking first; Rename came with PR 7's naming.
- PR 6: prices a first guess (tier 2 50 silver, tier 3 2 gold, tier 4 5 gold), each tier bought on its own in any order, once for good (no rent); sold by Garrick and the barkeeps alike, from a list on their talk panels (no trade window item); a bought tier's door opens for its owner as if they had its key and locks itself again whoever shuts it; nobody steps into an own room they haven't bought, even through a door someone else left open (they stop in the doorway); its own bed keeps one more hireling, its furniture (chests, wardrobe) theirs as tier 1's.
- PR 7: pets are sold by the stable of every town's **Inn** (no building of their own; taverns don't), one in its stock as any shop item (`ItemKind::Pet`, `shared::pet`); the animals are `shared::livestock`'s with a creature kind, insects never (bees, silkworms), weighted by how often each is kept as a pet and kept in the town's biome where any is; **dogs and cats aren't sold yet: there are no creature kinds for them**. Prices are a first guess (`pet/price.rs`: a horse 30 silver, a sheep 3 silver, a chicken 30 copper, before the shop's 150%). A pet in stock already has a name (`story::animal_name`); once bought the client asks what to call it (a requester, OK keeps the name typed, Cancel the one it came with), and **Rename** in the Companions panel asks the same for any companion. A pet is never carried: completing the trade makes it a companion at once (`Completed::pets`), and when not every pet bought fits with you or in a Pet Basket the whole trade is refused (`Refusal::NoRoomForPet`) and nothing moves. A pet sold to a shop isn't possible (it is a companion, not an item); Dismiss lets it go free.

- PR 8 (Claude's choices, first guesses to check): Tame works on beasts on four feet, birds and serpents whose temper isn't Hostile (peoples, monsters, insects and fish never), not already someone's. It is calm when Unaware of everyone, Calmed by a spell, or at rest (idle, settling, going home, eating, looking about) and not unfriendly to the tamer. Food: a kept animal by its `livestock` diet (omnivores both), predators meat and eggs, bears, boars, crows and ravens both, the rest fruit, vegetables and herbs; one is used each try, offered for 3 s from a fist's reach. The chance is 40% + Taming % + a quarter of the tamer's Empathy over 100 − half the animal's Will over 100; Friendly +20, Timid −10, Territorial −20, a predator −25, young +30, juvenile +15; between 5% and 95%. Failing, a predator or a territorial one is angered half the time and scared the rest, a timid one always scared, any other scared half the time and unmoved the rest; an angered one counts as harmed by the tamer, so fighting it back is self-defence. A try is refused before any food is used when no Pet Basket or room with you is left (`NoPetBed`). The tamed animal keeps its id (so it grows up from its age), gender and looks; its attributes are rolled again from its id when it is next made. It is named by `story::animal_name` and the client asks for a name as for a pet bought. Its site forgets it as if it had died, with no body left. Tame is given to everyone for now (as the crafts are).

## PRs

Each needs the one before unless said.

1. **The plan and the shared rules** (built): this file and its row in CLAUDE.md's table; `shared::companion` (`docs/context/shared/companion.md`): the record, stances, tricks, scripts and toggles, pay and morale, limits from skills and the group size, hirelings in group slots (`may_bring`), `CompanionAsk` / `CompanionNews` (`ClientMessage::Companion` ignored by the server until PR 2), refusals in `companion.ftl`; Taming and Training leaves under Social › Animals.
2. **Server** (built): companions as owned mobs (the server's `entities/companion`, `companions`, `storage::CompanionSave`; `server/server.md`), following everywhere (from escorts), saved with the character, relations to owner and group, stances in the scorer, knocked out where they fall and getting up; the debug API's `server.companion` gives one.
3. **Client** (built): companions down the left (under their owner, or full size solo; `client: group`'s `entries.rs`, `entry.rs`, told by the server's `companions/shown.rs` as `CompanionNews::Shown`), minimap dots (`client: minimap`'s `group_dots.rs`), names over tokens and hover names (`client: entities`, `shared::companion::CompanionLook` in `EntityLook`), knocked out lying (`common::KnockedOut`, `client: butcher`'s `lay_down`).
4. **Orders** (built): Stance ▸ and Companions in the FAB menu on one's own companion (`client: companions`' `fab.rs`, `FabCategory::OwnCompanion` from `entities`), the Companions panel (`client: companions`, `common::companions::OwnCompanions` from `CompanionNews::All` and `Changed`, refusals as notices) and its section in the Group panel (`client: group`'s `companions.rs`).
5. **Way Inn keeping** (built): beds and pet beds as furniture (`furniture::Bed::Basket`), companions kept in your room (`shared::companion`'s `keeping.rs`, `shared::inn`'s `keeping.rs`; the server's `companions/inn.rs`, `room.rs`, `CompanionSave::at_inn`), called or left there from the Companions panel (Leave here, Call, Dismiss).
6. **Buying room tiers** (built): tiers 2–4 bought per character for coins from Garrick or a barkeep (`shared::inn`'s `tiers.rs`: `RoomTiers`, `room_price`; `InnAsk::BuyRoom`, `InnNews::Rooms`; the server's `quests/tutorial/rooms.rs`, `sites/inn/tiers.rs`, `CharacterSave::inn_tiers`; `client: talk`'s room buttons), a bought tier's door opening for its buyer alone, its bed and furniture theirs (`inn::own_furniture` by tiers).
7. **Pets bought from towns** (built): pets in Inns' stock as items (`shared::pet`, `docs/context/shared/pet.md`; `shop::sells`, `produce::suit_to_place`), bought through the trade window and made companions on completing (`trade::Completed::pets`, the server's `companions/bought.rs`), refused over the limit or with no room (`Refusal::NoRoomForPet`); naming on purchase and Rename (`client: companions`' `naming.rs`), the pet's picture (`client: item_art`'s `pet.rs`).
8. **Tame ability** (built): `shared::companion`'s `tame.rs` (who, what each eats, the check), `Ability::Tame` from Social › Animals › Taming, `protocol::Landed::Tamed`; the server's `connections/tame.rs` and `entities/companion/tamed.rs` (the animal made a pet where it stands, its spawn forgotten, `CompanionSave::looks`); the client's `abilities/fab/tame.rs` (Tame in the FAB menu, `fab_slot::TAME`), the bar's icon, notices.
9. **Training and tricks** (built): `shared::companion`'s `training.rs` (`tricks_most` by Intellect, `session_gain`, `Trained`, `may_train`, `train`, `take_up`) and `report.rs` (`TrickReport`, `Compass`), `Companion::trick` (the one it does now) and `training`; `CompanionAsk::Train` and `Trick`, `CompanionNews::Trained` and `Report`; the server's `companions/training.rs` (a session beside the pet) and `companions/tricks.rs` (handing over, telling, sniffing for traps and doors), `entities/companion/tricks.rs` (scouting, fetched coins), `sniff.rs`, `entities/desire/fetch.rs`; the client's `companions/tricks.rs` and `fab_tricks.rs` (a pet's trick and Train dropdowns in the panel, Tricks ▸ in the FAB menu, the training bar, notices).
   Claude's choices, to check: a session is 10 s beside the pet (within 2 cells, Training practised by 20), gaining 10 + Training/4 + Intellect/4 points (5 to 50) of 100; at most Intellect ÷ 10 tricks (1 to 4); one trick at a time, a stance order ending Scout and Guard spot; Fetch coins: a pet takes nothing from the ground but coins while fetching (and nothing at all otherwise), handing them over beside its owner (into the pack, else at their feet); Scout: 15 cells the way the owner faces, at most 30 s, telling the kinds of creature it saw and the way, then the trick ends; Search and track: Search's own rolls for traps and secret doors round the pet each second (by its owner's place on the map), and creatures it smells within 16 cells but over 8 from its owner, each told once with the way and distance; Guard spot: stays on its cell and fights what its race would within 4 cells.
10. **Hireling board** (built): `shared::companion`'s `board.rs` (`Board`, `Hireling`, `Hire`, `board` from the town's seed, building and world day, `board_size`, `has_board`; `board/quality.rs`, `suits.rs`), `QuestAsk::Hire`, `QuestNews::{Hirelings, Hired, HireRefused}`; the server's `quests/hirelings.rs` (today's board, those hired) and `companions/hire.rs` (the first day's wage paid, made a companion by `give`), `CompanionSave::quality`; the door panel's Hirelings tab (`client: talk`'s `hiring.rs`, `hirelings.rs`, `hirelings_page.rs`).
   Claude's choices, to check: only town Inns and Taverns have a board (not The Way Inn); a hamlet's Inn 2, a village's 3, a town's 4, a city's 5, a Tavern one fewer (at least 1); a new board each world day (1,440 game minutes), the same for everyone; one hired is gone from it for everyone until the next day, kept only in the server's memory (a restart puts them back); any playable people, named by `story::Household` (given name as the companion's name), with one of 12 flavour lines; quality rolled apart from attributes (Poor 15%, Common 50, Uncommon 22, Rare 9, Epic 3, Legendary 1) and raising every attribute by −10%, 0, 5, 10, 15 or 20%, kept on the save; a day's wage 10, 20, 40, 80, 160 or 320 copper by quality; the coin share offered 0, 10, 25 or 50%, lowering the wage by as much (at least 1 copper); the first day's wage paid on hiring, later days left to PR 11; the board's script from gear and attributes only (ranged Archer, shield Guardian, short blades Skirmisher, larger weapons Berserker, Intellect over Strength Caster, else Guardian; never Healer, as magic is rolled from the mob's id, unknown until hired); refusals as `TooDear { wage }`, `NoRoomForChange`, `NotAtBoard`, `HirelingGone` and the limits' own.
11. **Wages, coin share, retainer, morale** (falls, gifts to the cap, deeds to the top), leaving.
12. **Behaviour scripts:** defaults from skills and gear, override and toggles, built on the mob brains; Leading practice.
13. **Trading with hirelings:** interest only in better gear, changing into it, extras back; looting a knocked-out hireling and its morale cost.
14. **Escorts as hirelings:** the escortee joins as a quest hireling, needing a free slot, refusing to leave its planet, morale falling with time, the quest failing at 0.
15. **The players' wiki page** `docs/companions.md`, the quests page's escorts, context files, decisions.

## Verification (when built)

`cargo xtask test`; server tests for following across levels and the world map, saving and loading companions, limits, wages; in-game checks through the debug API (spawn a hireling, set stances, screenshot the left strip solo and in a group).
