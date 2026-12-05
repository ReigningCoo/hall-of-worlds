# Durability, decay and repair: plan

The owner's plan of 2026-12-03 (chat local_8075d823), in 7 PRs, all built (#855–#860 and PR 7, the players' page `docs/durability.md`): PR 1, the core and display (`shared: durability`, the item popup's condition line, the grids' bar and crack, `server.condition`); PR 2, decay (its clock carried and lying, warmth, preserving and salting by holding Salt over meat or a hide, `ItemKind::Spoiled`, food and materials by condition, hides rotting by it, the popup's freshness line); PR 3, combat wear (`combat::Met` on every hit, `WeaponWear` and shields' and armour's working by condition, `durability`'s `wear.rs`, `shield_wear.rs`, `combat_wear.rs`, the server wearing players' weapons, kicking boots, bashing shields, armour, shields and parrying weapons, and mobs' own gear dropped at 90–100%); PR 4, other wear (tools by each crafting step, felling blow and kindling cut, the bench's when it counted, worn tools a quality step worse below 75%, 50% and 25% effectiveness and broken ones unusable; footwear by the ground walked; clothes worn and bags worn or carried by playtime; footwear's and clothes' bonuses by effectiveness; a move in or out of a bag a quarter of a second more, ÷ the bag's effectiveness up to 4×, with a "Rummaging in a bag" bar from a second; `durability`'s `tool_wear.rs`, `walk_wear.rs`, `time_wear.rs`, `owed.rs`, `bag_wear.rs`, the server's `bench/tool_wear.rs`, `playtime/walk_wear.rs`); PR 5, repair (the Whetstone, sold by blacksmiths; `Ability::Repair`, learned when something carried can first be repaired or cleaned with what is carried; `durability`'s `repair/`: each item's method, tools, material, how much comes back by sub-skill, time; crafting tools cleaned in 4 s back to their ceiling; the server's `connections/bench/repair.rs`, the item named by `UseAbility`'s target or the worst chosen; the client asking for the worst with Repair on the bar until the panel (PR 6), its bar in flavour words); PR 6, the Repair panel (`client: repair`: four tabs, rows coloured by effectiveness, the item chosen with its tools, material, time and what comes back; `durability::RepairPlace` with items lying in reach and a town's virtual Forge, the server repairing both). The wear formula follows the owner's table, so my own hardness counts twice: `base × H_other × 100 × 100 ÷ (H_mine² × T_mine)`. The effectiveness curve's power (2: 50% works at 75%) is still the owner's to confirm; 2.3 would give about 80%.

## Context

Items never wear or go off. The game has clocks that make things *better* (casks and bottles ageing, green wood seasoning, food resting, yeast developing). The only damage is ammunition's one-off `damaged` flag ("Real item health later" in `shared/src/ranged/breaking.rs`). Several things are waiting for durability:

- `todo-item-durability`: blunt heads (flanges, split faces, beaks) should wear plate faster, and shields should take the harm they block.
- Raw hides should rot after 7 h (`livestock::HIDE_ROTS_AFTER_SECONDS` existed, but nothing ran the clock; done in PR 2).

**Owner's decisions:**
- Durability is a percentage: how good the item is compared with perfect.
- It has two causes:
  - **wear** from direct damage, repairable with the right tools;
  - **decay** over time, never undone.
- Its effect depends on the kind of item.
- Improving clocks (maturity, seasoning, fermenting) stay separate and are shown apart.
- At 0% a wearable item is **broken but repairable**.
- Counted stacks join at the **count-weighted average**, rounded down.
- Repair brings an item back to its **ceiling**. Repairing never lowers the ceiling; only decay does.
- Wear also comes from **tools used in crafts, footwear by walking, and clothes and bags** while worn or carried.

This is the design other chats build from. Every craft's carried tools wear as tools (`durability::Wears::Tool`): Woodwork's, Smithing's, Leatherwork's, Tailoring's, Jewellery's, Glassblowing's and Pottery's, the kitchen's and Alchemy's; their wear amounts and how each is cleaned come with PRs 4 and 5.

## The model (shared, `crates/shared/src/durability/`)

- **`Condition`** on `Item`, kept in hundredths of a percent (`u16`, 0–10 000), so 87.45% is exact.
  - `condition` is what the item is now.
  - `ceiling` is the most repair can bring back. Decay lowers both; wear lowers only `condition`.
  - Saved through `item/saved.rs` with a serde default of 10 000/10 000, so old saves load as perfect.
  - It is left out of `as_compared` for counted kinds, so they still stack, and joining averages by count (stack.rs, stock joins). Single items keep their own value.
- **Rules by kind:** `durability::rules(&Item) -> Rules { wear: Option<WearRule>, decay: Option<DecayRule> }`. They come from the kind, form and material (steel vs bronze vs wood vs leather vs cloth), with quality slowing both: each step above Common lasts longer, and Poor less.
- **Decay rule:**
  - a lifetime at Common, slowed for each quality step above Common;
  - which clock it runs on, the same as the existing ones (playtime while carried, world time on the ground via `lying_since`, scaled by food's `warmth_percent` where warmth matters);
  - what preserves it: salted, dried, smoked or sealed items stop or slow;
  - what it turns into at 0%: **Rotten food** (one generic item, its weight kept), **Waste** for hides and offal, a murky "spoiled" potion. Opened drinks already turn to vinegar, and that can move onto this rule.
- **No decay while maturing:** an item whose improving clock is still running (sealed cask, green log, resting dough, developing yeast) does not decay. Decay starts when maturing ends (opened, seasoned, done resting).
- **Effectiveness curve** for anything used (weapons, armour, shields, tools, clothes, footwear, bags): `effectiveness = 1 − (1 − condition)²`, in whole numbers on hundredths. This weights it towards the top end:

  | Condition | 100% | 75% | 50% | 25% | 10% | 0% |
  | --------- | ---- | --- | --- | --- | --- | -- |
  | Effect    | 100% | 94% | 75% | 44% | 19% | 0 (broken) |

  - Players needn't keep things topped up.
  - Colours (popup, grid bar, Repair panel) follow effectiveness, not condition.
  - If 50% should give nearer 80%, the power can be 2.3 instead of 2, worked out from a small table. Owner's call at PR 1.
- **Effects** (`durability::effectiveness`, then one hook per family):
  - **Weapons:** harm × effectiveness in `combat/damage.rs` `blow`, carried on `Weapon` beside `quality_factor`. Broken: no harm.
  - **Armour:** `Reduction::scaled` by effectiveness in `protection/layers.rs`, the same path as "Working at N%". Broken: no protection.
  - **Shields:** block power and shot-block chance × effectiveness (`combat/block.rs`, `shot_block.rs`). Broken: no blocking.
  - **Tools:** a crafting step's tool quality is lowered by effectiveness steps. A broken tool cannot be used.
  - **Footwear and clothes:** their bonuses and warmth × effectiveness.
  - **Bags:** putting items in and taking them out takes longer, by the time ÷ effectiveness (capped, say at 4×).
    - A loose bag uses its own effectiveness.
    - For bags worn (belt, back), the inventory's moves use the average effectiveness of the worn bags.
    - If moves into bags are instant today, PR 4 adds a short base time with a progress bar, the same as changing clothes.
    - A broken bag still opens, at the slowest.
  - **Raw materials:** `craft/materials.rs` `least_material_quality` takes off one quality step below 75%, two below 50% and three below 25%. Alchemy's and cooking's own `least_quality` do the same.
  - **Food and drink:** healing, Well Fed and effects × condition (fruit, vegetables, fungi and herbs through `eating`, dishes through `WellFed::effect`).
  - **Value:** × condition in `shared::value`.
- **Hardness of materials:** every material has a hardness `H`, with steel = 100. Some rough values:

  | Material | H   |
  | -------- | --- |
  | Wood     | 25  |
  | Leather  | 30  |
  | Bronze   | 70  |
  | Iron     | 80  |
  | Steel    | 100 |
  | Mithril  | 150 |
  | Adamantine | 200 |

  Quality adds toughness `T` (Common 100, +15 per step, Poor 85).
- **Wear when two things meet** (a blade on armour, a weapon parried, a shield blocking): the wear on me is

  `base × H_other × 100 × 100 / (H_mine² × T_mine)` — that is, `base × (H_other / H_mine) × (100 / H_mine) × (100 / T_mine)`, as the table below needs (built so in PR 3).

  - The ratio `H_other / H_mine` puts the wear on the softer side.
  - Dividing by my own hardness again (the steel = 100 scale with `T`) means two hard things both wear less. Ignoring quality:

    | Meeting | Wear on the first | Wear on the second |
    | ------- | ----------------- | ------------------ |
    | Steel on steel | 1× | 1× |
    | Adamantine on adamantine | ½× | ½× |
    | Adamantine sword on steel armour | sword ¼× | armour 2× |
    | Steel sword on adamantine armour | sword 2× | armour ¼× |

  - Flesh, cloth and natural hides count as soft (`H` ≈ 10), so a blade meeting only flesh barely wears.
  - Everything is whole-number maths on hundredths, so the client and server agree.
- **Wear rules** (base amounts in hundredths of a percent):
  - **Weapon:** each blow that lands, against whatever it met (armour hit, else flesh). A parried or blocked blow counts against the weapon or shield.
  - **Armour piece hit:** the formula above × the harm it took off × the head kind from `shared::blunt` (flanged, split faces and beaks wear plate faster).
  - **Shield:** the formula × the harm blocked × damage type against its construction. Cuts split planks along the grain, stabs pierce, and blunt dents and cracks. Rattan and hide don't split; rims and layering slow it.
  - **Tools:** a small amount for each crafting step or felling, divided by `T`.
  - **Footwear:** per cell walked, by the ground under it and the shoe's material (leather, wood, cloth):

    | Ground | Wear per cell | Walking speed |
    | ------ | ------------- | ------------- |
    | Grass, garden, low growth | 0.2× (barely) | |
    | Bare ground, floors of buildings | 1× | |
    | Roads (paths, tracks, stone roads, highways) | 1.5× | faster, as now |
    | Rough stone: cave and dungeon floors, rubble | 2.5× | |
    | Water and shallows | 1×, wet leather 1.5× | |

  - **Clothes and bags:** slowly by playtime worn or carried.
  - **Natural weapons and armour** never wear.
- **Monster loot** (owner): items mobs drop that can wear (weapons, armour, shields, clothes, footwear, bags, tools) get a random durability of 90–100%. It is rolled on the server when they drop, from the project's seeded RNG, with the ceiling left at 100%.

## Server

- **Combat wear:**
  - `combat::Hit` gains which items were involved:
    - `Guard` gets an `item: Id`;
    - `through` reports the layers it met;
    - the blocking shield's `Id` is taken from `HeldShield`.
  - The server applies wear where coatings are already handled:
    - player hits a mob: `connections/combat/coated.rs` `after_blow`;
    - player struck: `connections/combat/struck.rs`;
    - shots on players: `shoot/on_player.rs`;
    - kicks and bashes: `kick.rs`, `bash.rs`.
  - It then calls `send_inventory`.
  - Mobs have no inventory, so their gear does not wear. Wear only comes into play for what players carry.
- **Decay:** stepped beside `age_yeast`, `rest_food` and `age_casks` in `connections/playtime.rs`, and beside `settle_lying_food` in `ground/tell.rs`, using the same `Settled`/`seen()` pattern so the client hears at most about once a game hour. Items that reach 0% turn into their spoiled form there.
- **Hides:** `ButcheredForm` gets the decay clock, salting stops it, and `Tanning.rotten` is set from it. This closes that TODO.

## Repair

- One **Repair** ability, learned when an item first wears and a fitting tool is carried. It works on a worn item in the inventory with the right tool:
  - **Whetstone** (new, carried) or a Forge's Grindstone for edges;
  - the smith's Hammer with a Small Anvil or a Forge for peening plate and blunt heads;
  - mail pliers and rings for mail;
  - Awl and thread for leather, cloth and footwear;
  - Chisel or Drawknife for wood (shafts, wooden shields).
- How much comes back depends on the matching sub-skill (Smithing's Precision for sharpening, Power for peening, Leatherwork's Stitching, Woodwork's), up to the ceiling. Small materials are used for some repairs (rings, thread, a little wood). It takes time with a progress bar, and the server is authoritative.
- **Crafting tools are cleaned, not repaired.** This covers tools on benches (anvil, apparatus, kitchen tools) and carried ones (saws, awls, knives). It goes under the same Repair ability:
  - no skill or materials needed, only a short time;
  - flavour words on the progress bar, such as "Scouring the cauldron…" or "Oiling the saw…";
  - the tool goes back to its ceiling.
- **Repair panel** (the Repair ability opens it, built on `craft_panel` / `dom`):
  - **Tabs:** Everything, Wearing, Carrying, Nearby. Nearby covers bench tools and items lying within reach.
  - **The list** shows only items that can be repaired or cleaned. Each is drawn on a background coloured by its effectiveness, red to green, with its condition and ceiling.
  - **Choosing an item** shows the tool it needs (outlined red when you don't have it), what it uses, the time, and how much will come back. Repair or Clean starts it.

## Client

- **Item popup:** a "Condition 87.4%" line, coloured from green to red by effectiveness, with "Broken" in red and "Spoiled in about N h" for decay. It sits apart from the existing maturity lines (cask ageing, seasoning, resting). New file `item_popup/condition.rs`, words in `item.ftl`.
- **Inventory grids:** a thin bar under worn items, and a cracked look on broken ones.
- **Wiki:** a players' page, `docs/durability.md`.

## PRs (in order)

1. **Core (built):** the `Condition` type and save compatibility; rules by kind; stacking averages; value; popup line and grid bar. Nothing changes condition yet. The server's debug API `server.condition` sets it for testing.
2. **Decay (built):** server clocks carried and lying, preservation, spoiled forms (Rotten food, Waste); food and raw-material effects; the hide clock with salting. The vinegar rule stays its own (it changes a liquid in a cask or vessel, which don't decay).
3. **Combat wear (built):** `Hit` names its items; weapons, armour and shields wear and lose effect; blunt head multipliers; broken at 0%; monster loot dropped at 90–100%.
4. **Other wear (built):** tools in crafts and felling, footwear by walking and the ground, clothes and bags by playtime, and slower bag moves. Moves into bags were all but instant (only handling by weight), so a short base time (a quarter of a second, Claude's guess) was added for the bag's slowing to act on. Clothes have no warmth yet, so only their bonuses follow effectiveness.
5. **Repair (built):** the Whetstone item, the Repair ability and the server action, by tool and sub-skill, with cleaning for crafting tools. Claude's choices: half of what is missing comes back at no sub-skill, all at 100%; 5 s plus 25 s for a whole 100%; materials as a share of the item's weight (rings 10%, thread 2%, wood 5%); Carving for wood; Precision for mail as well as edges. Left for PR 6: repairing items lying in reach, and a town's virtual Forge.
6. **Repair panel (built):** the four tabs, effectiveness backgrounds, and choosing and starting. Repair on the bar now opens the panel (it no longer picks the worst item; the server still does with no target). Items lying in reach are repaired where they lie, and a town's virtual Forge lends a Grindstone and Anvil that never wear.
7. **Players' page and tidying (built):** `docs/durability.md` (Condition and repair, under Items), linked from `items.md`.

## Left over

- Ammunition keeps its own one-off `damaged` flag (`shared/src/ranged/breaking.rs`); it could become condition.
- Items in chests and wardrobes, on racks and on bench tools other than storage never start their decay clocks, so they keep.
- The effectiveness curve's power (2, or 2.3 for 50% working at about 80%) is still the owner's call.
- Wear, decay and repair amounts, times and materials are first guesses; clothes have no warmth yet; mobs' own gear never wears; moves into the belt's tied bags and from the ground into a bag pay no bag time.

Each PR updates its context files, `decisions.md`, and the `todo-item-durability` memory with `TODO.local.md`.

## Files most touched

PR 1 put the rules in `crates/shared/src/durability.rs` and `durability/` (see `shared/durability.md`).

- `crates/shared/src/item/item.rs`, `item/saved.rs`, `item/stack.rs`
- `crates/shared/src/combat/` (`damage.rs`, `weapon.rs`, `landing.rs`, `block.rs`, `shot_block.rs`, `struck.rs`)
- `crates/shared/src/protection/` (`layers.rs`, `reduction.rs`)
- `craft/materials.rs`, `food/eat.rs`, `fruit/eating.rs`, `value/`
- Server: `connections/playtime.rs`, `ground/tell.rs`, `connections/combat/coated.rs`, `struck.rs`
- Client: `item_popup/`, `inventory/`

## Verification

- Unit tests (in `tests.rs` files) for:
  - decay over carried and lying time, with warmth and preservation;
  - average on stack join;
  - wear amounts by weapon against armour and head kind;
  - effect factors;
  - repair capped at the ceiling;
  - old saves loading as 100%.
- `cargo xtask test` passes.
- Native build with the debug API:
  - give a sword and armour, fight mobs, and check the popup percentage falls and harm drops;
  - repair with a whetstone;
  - leave meat on the ground or carry it, and see it turn into Rotten food.
- Screenshots of the popup and grid bar.
- `cargo xtask latest` for the owner.
