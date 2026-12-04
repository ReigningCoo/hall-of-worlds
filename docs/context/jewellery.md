# Jewellery: plan

The owner's plan for Jewellery (agreed 2026-12-01, every recommendation accepted), child 6 of the Crafting plan, built on the Crafting foundations (`shared::stock`, `shared::craft`'s blanks, drafts, options by tool step and the potion quench; the drafts tab in `craft_panel`) and Smithing's Crucible and Draw Plate. Research: `research-jewellery.md`. Built so far: PR 1 (`shared: jewellery`, `crafting_bench`'s Jeweller's Bench and Lapidary Wheel, the tool items, Cabochon, gems' hardness, abrasives), PR 2 (the rules in `shared: jewellery`; rings' and necklaces' own options in `RollRequest`), PR 3 (the server: `Ability::Jewellery`, `shared: jewellery`'s order, the server's `connections/jewellery.rs`) and PR 4 (the panel: `client: jewellery`, the Designs tab's ring and necklace dropdowns in `client: craft_panel`'s `jewel_value.rs`) and PR 5 (pictures, bench models and the wiki); all built.

## Owner's decisions

1. **Skills:** a branch **Jewellery** under Crafting (Agility, Perception), one sub-skill per tool, each learned on first carrying its tool: Casting (Crucible), Wiredrawing (Draw Plate), Forming (Jeweller's Hammer with its mandrel), Linking (Pliers), Soldering (Blowpipe), Engraving (Graver), Burnishing (Burnisher, setting gems too), Gem Cutting (the Lap).
2. **Tools:** eight. The Crucible and Draw Plate are Smithing's items; the Jeweller's Hammer, Pliers, Blowpipe, Graver and Burnisher are Jewellery's; the Lap is the Lapidary Wheel's own, as a hearth's Oven. The Blowpipe keeps its name (Glass uses "Blowing Iron").
3. **Benches:** the **Jeweller's Bench** (1 × 2) holds the seven carried tools, and its small charcoal furnace is lit with kindling, as a hearth not always lit, giving the Crucible and Blowpipe heat (a forge gives them heat too; the Blowpipe any flame). The **Lapidary Wheel** (1 × 1) is the Lap, with a storage place for abrasives. Towns with a Jeweller have a virtual Jeweller's Bench (always lit, every tool), towns with a Gem Cutter a virtual Lapidary Wheel. Generated ones stand in castles (rarely) and towers.
4. **Gems:** **Cabochon** is added as a cut, the oldest one and the usual cut for stones under Mohs 7 and for emeralds; the modern cuts stay. Hardness by material: amethyst and citrine 7, garnet 6 to 7.5, onyx and peridot about 6.5 to 7, aquamarine and emerald 7.5 to 8, topaz 8, ruby and sapphire 9, diamond 10.
5. **Abrasives** are stock: Emery and Diamond Dust. Emery cuts anything up to topaz, ruby and sapphire slowly at a lower chance, and never diamond; Diamond Dust cuts everything.
6. **Cutting:** uncut into the cut set in the Lap step. A faceted stone drops one size (diamonds lose at least half their weight); a cabochon keeps its size. The cut stone's quality is the least of the rough's and the work's.
7. **Rings:** crafted rings may be of any metal; rolled rings stay copper, iron, silver and gold.
8. **Cords** come from Leatherwork (Leather Cord) or shops, not a jewellery tool.
9. **Designs page:** "Designs".
10. **Sources first:** jewellers sell the tools and silver and gold ingots; gem cutters sell rough and cut gems and the abrasives.
11. **Processes** (two rows with joins, as Cooking's; blanks between): metal into a blank (Ring Blank, Chain, Torc Blank, Mount, Charm); finishing from a draft (blanks and cut gems, settings soldered, engraved, gems set and polished, a potion's weak bonus last); a gem cut (rough and abrasive, Lap, Burnisher). The Burnisher alone unsets and resets gems in any ring or necklace.
12. **Which step decides which option:** metal the Crucible's stock; profile, width, hammered and a torc's length and ends the Hammer (beast heads also a Graver step); twisted, links and a chain's length the Pliers; engraved the Graver; settings, mounts and stations the Blowpipe; gems the Burnisher; chain thickness the Draw Plate; pendant, amulet and charm the Crucible; a gem's cut the Lap.

## PRs

1. Data (built): the tool items, the skill branch and learning, Cabochon, gems' hardness, abrasives, the two benches with placement, starting tools and virtual town benches, ring metals, shops, values.
2. Rules (`shared::jewellery`, built): steps, the option table, blanks, gem cutting by hardness, setting and unsetting, heat, finishing from a draft on `shared::craft`.
3. Server (built): the Jewellery ability, orders checked, runs, practice, bench heat, learning Gem Cutting at a Lapidary Wheel.
4. Client (built): the Jewellery panel on `craft_panel` (two rows, joins, the Designs tab), previews.
5. Pictures and models (tools, blanks, benches) and the wiki (`docs/jewellery.md` gains Making). PRs 2 to 4 go in order; 5 any time after 1.

## Built in PR 1

- `shared::jewellery`: the eight `Tool`s with their names, sub-skills, items (none for the Lap) and heat; the sub-skills' paths; `learn_sub_skills` (each carried tool's, wired into the server's learning by carrying).
- `crafting_bench::Craft::JewellersBench` (wooden, fired but never kept lit by a household: `Craft::kept_lit`) with `JEWELLERS_BENCH_TOOLS` and `Craft::LapidaryWheel` (storage for abrasives); `jewellers_bench_percent`, `lapidary_wheel_percent` (castles rarely, towers); `town_jewellers_bench`, `town_lapidary_wheel` by a town's shops; starting tools. Both drawn as plain wooden benches until PR 5.
- The tool items (`item/jewellery_def.rs`), sold by jewellers with Smithing's Crucible and Draw Plate and silver and gold ingots (`stock::jewellers_ingot`).
- `item_form::Cut::Cabochon` (last in the enum; favoured for soft stones and emeralds, drawn as a smooth dome); `material::Material::hardness`.
- `stock::Stock::Abrasive` of the new minerals Emery and Diamond Dust (`Category::Mineral`), sold by gem cutters with gems, half of them rough.
- Rings asked for a metal (drafts, Give Item) may be any jewellery metal, as necklaces'.

## Built in PR 2

- Steps in two rows with one join (`JewelStep`, `Row`): the top row a ring's band, a necklace's strand, a rough gem or a ring or necklace to reset; the bottom a necklace's ornament; the join (Blowpipe, or Pliers for a jump ring) only when finishing an ornament onto a strand, finishing's tools (Pliers, Blowpipe, Graver, Burnisher) after it.
- Blanks (`Blank`: Ring Blank, Chain, Torc Blank, Mount, Charm) as work pieces (`craft::WorkForm::jewel`), cast from an ingot with the Crucible first and each blank's own tools; a making stopping short of the Burnisher gives each row's blank, one ending with it finishes the ring or necklace.
- Rings' and necklaces' own options became `RollRequest` fields (profile, band width, surface; strand, ornament, length, thickness, chain links, torc ends), as footwear's did for Leatherwork, so designs can ask them; `OPTIONS` and `request_for` give each to its tool (Claude's reading where the plan's table depends on a value or the strand: hammered, twisted and engraved bands by their own tools, a chain's length by the Pliers, a torc's by the Hammer).
- Gems: cutting by hardness at a Lapidary Wheel, the gems given set in the finished piece's settings (made round them), and the Burnisher alone taking every gem out and setting those given.
- Left for PR 4 the Designs tab's dropdowns for the new options (`client: craft_panel`'s `option_value.rs`).

## Built in PR 3

- `Ability::Jewellery` (from Jewellery, given to everyone for now; the gems icon), `ClientMessage::Jewellery(JewelleryOrder)`, `Landed::Jewellery { made: Jewelled, left }`; protocol 225.
- The order (`shared::jewellery`'s `order.rs`, `shop.rs`, `order_check.rs`): steps by tool and row, the design, each row's piece, the gems, the abrasive, the cut and a potion; tools from the Jeweller's Bench faced before carried ones, else a town's (with a Jeweller: every tool at Common, always lit); the Lap at a Lapidary Wheel faced or a town's with a Gem Cutter.
- Heat: a Jeweller's Bench's furnace lit by Make Campfire and fed with kindling as a hearth (PR 1's `Craft::is_fired`, tested here); a Forge asked for heats the Crucible and Blowpipe; a lit campfire within 2 cells of a bench, or a lit fire faced away from one, is a flame for the Blowpipe.
- Runs (the server's `connections/jewellery.rs`, `jewellery/`): practice for each step's sub-skill; Gem Cutting learned on first working at a Lapidary Wheel.
- Claude's choices for the owner to check: the abrasive may be carried or lie in the Lapidary Wheel's storage (every other input carried); a failed cut or making uses up the metal, blanks, abrasive and rough stone, never the gems to set; a failed reset changes nothing; towns' virtual benches only within a town's own site, as the other crafts'.

## Built in PR 4

- `client: jewellery`: the Jewellery ability opens a panel with tabs Make and Designs (owner's name). The eight tools along the top as octagons (pale until their sub-skills are known; the Lap offered at a Lapidary Wheel before Gem Cutting is known, as the server teaches it there), outlined in the quality of the tool used or red when not to hand; the Lap drawn as a stone wheel, being no item.
- Two rows of steps as Cooking's: a tool clicked goes to the end of the top row, dragged into either row where it is let go; a Blowpipe or Pliers step clicked becomes the join over both rows (clicked again, a step again), the top row's steps after it working the joined piece; no bottom step after the join.
- Boxes under each step take carried ingots, blanks, leather cords, rough gems, rings and necklaces (what a row works: one a row, in its own steps before the join), cut stones (eight at most), an abrasive (only the Lap's, carried or in the Lapidary Wheel's storage) and a potion (only a Burnisher's). The Lap's cut is a dropdown under the steps while the Lap is on them.
- The workshop as the server finds it (a Jeweller's Bench, Lapidary Wheel or Forge faced, its furnace lit or not; a town's virtual benches by its Jeweller and Gem Cutter; carried tools, a lit fire faced a flame). What one run makes (the cut stone, the piece reset, each row's blank, or the finished ring or necklace) at its least quality with its chance and the beyond-skill note; Start, the count, Clear; the run's wash and gold fill.
- Designs: the foundations' drafts tab for `recipe::Craft::Jewellery` (protocol 226); Use on empty rows lays out a ring's or necklace's usual steps. The ring and necklace options' dropdowns (`craft_panel`'s `jewel_value.rs`, the writer's markup).
- Claude's choices for the owner to check: the cut as a dropdown under the steps rather than on the Lap's step itself (as Tailoring's loom); a piece in a row's first step's boxes or any of its steps before the join; the usual steps Use lays out.

## Built in PR 5

- Pictures of Jewellery's own five tools (`client: item_art`'s `tool/jewellery.rs`), lying flat on a Jeweller's Bench; the Crucible and Draw Plate keep Smithing's.
- Pictures of the five blanks (`item_art`'s `jewel_blank.rs`, `Look::JewelBlank`), checked before stock in `look_of` (which also lets Smithing's blanks show at last: stock had been drawing every work piece). The Item Pictures debug panel has a Jewellery page.
- Abrasives and the Cabochon cut already had pictures from PR 1.
- Bench models (`dungeon_map`'s `furniture/jewellers_bench.rs`, `lapidary_wheel.rs`): the Jeweller's Bench's furnace with flames on its coals while lit, its bench pin and tool places; the Lapidary Wheel's Lap, drip pot, drive wheel and crank.
- `docs/jewellery.md`'s Making jewellery (tools, benches, blanks, cutting, setting); the Jewellery panel's tool icons (`client: jewellery`'s `spaces.rs`) are these pictures.
