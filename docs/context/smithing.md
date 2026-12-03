# Smithing: plan

The owner's plan for Smithing (agreed 2026-12-01), child 5 of the Crafting plan, built on the Crafting foundations (`shared::stock` ingots by weight; `shared::craft` blanks, drafts, options by tool step, quench and quality; the drafts tab in `craft_panel`) and fitted to the Woodwork and Leatherwork plans. Research: `research-smithing.md`. Built so far: PR 1 (`shared: smithing`, `crafting_bench`'s Forge, the tool items, the Cupel), PR 2 (the rules in `shared: smithing`), PR 3 (the server's Smith ability), PR 4 (`client: smithing`, the panel), PR 5 (`shared: part`, the part items), PR 6 (tools and hardware: `shared: smithing`'s `Hardware`), PR 7 (weapons: `shared: smithing`'s `hilt.rs`, `made_whole`, `Item::pattern`), PR 8 (plate: `shared: smithing`'s `strap.rs`), PR 9 (mail, scale and lamellar: `shared: smithing`'s `fitting.rs`, torso parts in `RollRequest`), PR 10 (models: `client: item_art`'s `tool/smithing*` and `blank.rs`, `dungeon_map`'s `furniture/forge.rs`), PR 11 (the players' page `docs/smithing.md`).

## Owner's decisions

1. **Skills:** Smithing has six leaves. Three general ones, **Precision, Power, Endurance** (the owner's "accuracy, strength, endurance", renamed so "Strength" doesn't clash with the attribute). Every tool step draws on a mix of them, and practice goes to the ones it uses. Three product ones, **Weaponsmithing, Armoursmithing, Blacksmithing** (tools), checked when a pattern is used (beyond skill: the note and a lower chance). This is an exception to the foundations' "one sub-skill per tool". Old saves' Smithing leaves map as they are.
2. **Steps** (eleven, each a tool) and their mix (Claude's, accepted with the plan): Forge (anvil and hammer: Power + Precision), Weld and fold (anvil, two pieces in its input boxes: Endurance + Precision), Swage (swage block and fullers: Precision), Raise (stakes and raising hammers: Power + Endurance), Draw (draw plate and mandrel: Endurance + Precision), Weave mail (mail pliers and rivet set: Endurance + Precision), Harden (slack tub: Precision), Sharpen (grindstone and whetstone: Precision + Endurance), Finish (files and polishing: Precision), Fit (bench vise and fitting tools: Precision), Found (crucible and moulds: Power + Endurance). Tongs and a hammer are needed for hot steps but are not steps.
3. **Bench and anvils:** `Craft::Forge` (stone, 1 × 2), fired as hearths are; the full anvil, slack tub and grindstone live only on it. Towns give a virtual forge (as their hearth); castles and forts have one. A carried **Small Anvil** works only small pieces (up to about 500 g of metal: knives, arrowheads, rivets, buckles, nails, keys, repairs) until carts exist. Hot steps need a lit forge (a campfire is too cool); cold steps work anywhere with the tools.
4. **Fuel:** kindling until a charcoal item exists; charcoal later.
5. **Metals:** add **Tin** and **Zinc** (materials and ingots, blacksmiths sell them). Alloying in the smith's Crucible: copper + tin → bronze, copper + zinc → brass, iron + charcoal (kindling stands in for now) → steel. Real mining for ores later, kept simple.
6. **Crucible:** Alchemy's Crucible item is renamed **Cupel**, its description "an alchemist's crucible" (saves keep loading: serde alias); the smith's Crucible is a new item.
7. **Failure:** a failed quench lowers quality; the piece can go back through the steps (reworked, quenched again) as a new start.
8. **Order:** historical: quench, then hilt.
9. **Scope and order:** tools first, then armour, all in this plan.
10. **Metals' requirements:** every metal needs its own Smithing level, worked out from its melting point and workability (first guesses: tin and lead 0%, copper 5%, gold and silver 10%, zinc and brass 15%, bronze 20%, iron 25%, steel 40%, mithril 70%, adamantine 90%). Special materials ask more: mithril tools of at least Rare quality, adamantine at least Epic and an always-lit forge.
11. **Pattern welding:** two ingots welded and folded again and again make an ingot of **pattern-welded <the stronger metal>**: more work (each fold more time and Endurance, helping up to 20 folds), a higher quality, its strength from both metals by a whole-number rule (by-weight mean plus a little per fold, the same on client and server); some pairs are weaker (copper alloys weld poorly: mokume-gane style) but worth more for their looks (a value multiplier). It is the stock's own pattern, not a decoration.
12. **Designs page:** "Patterns".
13. **Linear:** one row of steps, as Alchemy and Woodwork; welding takes two pieces in one step's input boxes.
14. **Production line:** heads (axe, mace, hammer, spear, polearm), arrowheads and bolt heads, cask hoops, steel prods and fittings leave the forge as **part items** (material, quality, any quench bonus carried) for Woodwork's Joinery to haft (Woodwork PR 9). Sword and knife hilts stay Smithing's Fit, taking wood and leather stock directly. Smiths could make handles, but the game shows a production line.
15. **Leatherwork's decisions:** buckles and rivets are Smithing part items and go first (Leatherwork's goods PR waits for them); brigandines and anything mainly leather with metal are Leatherwork's; plate's Fit takes Leatherwork's **Strap** part items; scabbards and sheaths are Leatherwork's, so hilting makes none.

## Built in PR 1

- `shared::smithing`: the eleven `Step`s with their tools, skill mixes and heat; the sub-skills' paths; `metal_needs` (decision 10); the smith's hammer as blunt weapons' Hammer or Sledgehammer (as Woodwork's Mallet is theirs); `SMALL_ANVIL_GRAMS`.
- `crafting_bench::Craft::Forge` with `FORGE_TOOLS`, `forge_percent` (castles and forts), `town_forge`; generated forges start with an Anvil, a Slack Tub and mostly a Grindstone, always lit in castles and forts. Drawn as a hearth until PR 10.
- The tool items (`item/smithing_def.rs`), sold by blacksmiths; Tin and Zinc as metals with ingots in blacksmiths' shops (kept out of necklaces, so those roll as before).
- Alchemy's Crucible renamed the Cupel (`ItemKind`, `Apparatus`, the process steps), sold by herbalists and potion shops with the other apparatus.

## Built in PR 2

- `shared::smithing`'s rules on `shared::craft`: blanks with their routes (shaping, then finishing), the option table, metals' hardening and cold-work cracking, the quench's steps and risks with a failure lowering the blank, alloying (bronze, brass, steel from iron and kindling), pattern-welded ingots (`StockForm::pattern`: strength per mille, value, quality steps), waste and times, the checks (lit and always-lit forge, tool quality, Small Anvil), chance and quality, and the items each process gives. `WorkForm::construction` keeps which blank armour is. Protocol 206.

## Built in PR 3

- `shared::smithing`'s order (`SmithingOrder`: shape, finish, weld, alloy) checked against what is carried and the smithy (`check_smithing`: the Forge's tools, carried ones, a town's, the Small Anvil, hot steps' hammer, tongs and lit forge), practice to each step's general sub-skills and the draft's product one, general sub-skills learned on first carrying a step's tools; `Ability::Smith` (given to everyone for now, as Woodwork); the server's `connections/smith.rs` (`ClientMessage::Smith`, `Landed::Smith`), the Forge lit and fed with kindling as a hearth (always lit in castles and forts, towns' virtual one). Protocol 207.

## Built in PR 4

- `client: smithing`: the Smithing panel on `craft_panel`, opened by the Smith ability: the eleven steps' tools along the top (pale until their general sub-skills are known, outlined red when not to hand, else in the quality of the poorest used, a Forge's own first), one row of steps, input boxes for carried ingots, blanks, kindling and a quench bottle; with a pattern an ingot shaped or a blank finished, with none Weld and fold (with its Folds) or Found; the product at its least quality with its chance and the beyond-skill note by the blank's product sub-skill; a run's wash and fill; the Patterns tab (`recipe::Craft::Smithing`, protocol 208).
- Left for later PRs: wood, leather and Straps in Fit's boxes (the order has no field for them yet: hilting is PR 7, plate's Straps PR 8); the tools' own pictures (PR 10).

## Built in PR 5

- `shared::part`: part items, one `ItemKind` a part (Buckle, Rivets, Weapon Head, Arrowheads, Bolt Heads, Cask Hoops, Crossbow Prod, Fittings) with `ItemForm::Part`, keeping metal, quality and a quench's bonus; rivets, arrowheads and bolt heads counted, a run making a batch (20, 12, 12). A weapon head (axe, spear, polearm, mace, hammer) and a prod carry the whole weapon they become, shaped at the anvil (`Fitted`, `with_wood` for Woodwork's hafting). Their design is a new option (`Field::Part`) the Anvil decides, as it decides hoops' cask size. Weapon heads, arrowheads and bolt heads are worked from the head blank (Weaponsmithing), the rest from a bar (Blacksmithing). Blacksmiths sell buckles, rivets, arrowheads, hoops and fittings. Pictures in `item_art/part.rs`. Protocol 209.
- Re-checked against blunt weapons and blades: heads are those of the Axe, Spear and Polearm (blades) and Mace and Hammer (blunt) families, rolled by those families' own rules; flails, chains and wooden heads stay whole weapons.

## Built in PR 6

- `shared::smithing`'s `Hardware` (`hardware.rs`): plain tools and hardware worked from a Bar (Blacksmithing), each of its own metals (`check_metal`, `SmithRefused::WrongMetal`) with the finishing steps it needs: pans and cauldrons raised or cast and filed (Raise or Finish), brass, bronze or copper taps (Finish, Fit), lanterns (Raise, Fit; all metal until Glass and Leatherwork give horn and glass panes), keys (Finish), the smith's tools (anvils, tongs, swage block, stakes, draw plate and files of hardened steel, mail pliers, vise), the woodworker's (saw, froe, drawknife, chisel) and Alchemy's mortar and pestle. Not smithed: the Slack Tub (wood), Grindstone (stone), Crucible and Moulds (clay and stone). The Bar may now be raised. Knives and axes were already blades (`Blank::Blade`), and axe heads parts (PR 5).
- Keys are filed to a carried key's lock (`SmithWork::Finish`'s `copy`, kept; `OrderRefused::KeyToCopy`; `filed_to`, `key_lock`): never to a door, so smithing can't open locks no key was found for. The panel takes the key to copy in a box (`Kind::Key`). Protocol 210.
- Left: pewter vessels wait for Glass and pottery's `material` field on vessels (its PR 1) rather than adding a second one; plain tools keep no metal of their own (no form), so a brass tap and an iron one look and are worth the same for now.

## Built in PR 7

- Blades are made of any metal a smith works that holds an edge (steel, bronze, brass, mithril, adamantine...; not tin, lead or zinc), the random rolls unchanged (`blade::takes_blade_metal`).
- Hilting at Fit (owner: quench, then hilt; wood and leather stock): the order's `Hilt` takes a carried plank and a piece of leather; the handle is the leather wrapped outside, else the wood, else the weapon's own metal; the wood is taken by the grip's weight in it, the leather as a wrap (or the whole handle with no wood). Whole blunt weapons (flails, chains, sticks, fist weapons, metal clubs and whips...) have their haft fitted the same way, Fit optional.
- Axes, spears, polearms, maces and hammers are made only as heads (PR 5's weapon heads) for Woodwork's Joinery to haft (decision 14), never whole; knives and swords are whole.
- A pattern-welded ingot's pattern goes through its blank onto the weapon (`Item::pattern`), whose blows hit by the pattern's strength instead of its metal's. Protocol 211.
- Left: a pattern-welded weapon's name and value (still a plain one's); Woodwork's hafting doesn't carry a head's pattern yet.

## Built in PR 8

- Plate: every piece and set of armour smithed from a sheet (plate, laminar, splint, mirrors, mail and plate; any location) is strapped and riveted at Fit: the order's `Hilt` takes a carried stack of Leatherwork's Strap parts (`hilt.leather`; leather stock until leatherwork plan PR 5) and a carried stack of rivets (`shared::part`'s), both needed, by the piece's weight (a rivet a 200 g, a strap a 2.5 kg and at least 2: Claude's first guesses), the server taking them when the run lands. The vise (Fit) decides armour's style and now its dye, the files (Finish) its finish, the blank its construction, the ingot its metal. The panel has a rivets box. Protocol 212.
- Plate's straps are Leatherwork's Strap parts, counted by weight (swapped in by leatherwork plan PR 5; until then they were cut from leather stock).

## Built in PR 9

- Mail and ring mail from rings (ingot → Draw → rings; rings → Weave mail), for every location with them: the mail pliers decide a torso's links, weave, rings and sleeves (`RollRequest`'s new torso parts, the Patterns tab's dropdowns) and, as mail has no Fit, its style and dye. Weaving is slow: 2 minutes and a second a 10 g of rings (a 9 kg hauberk 17 minutes), drawing three times a step (the research: drawn about three times between anneals). Ring mail's rings are sewn onto leather at Fit.
- Scale and lamellar from scales (ingot → Forge → Swage, the swage block deciding a torso's scale shape and plate size): scales backed with leather or cloth and riveted at Fit (owner), the backing shown on the coat (a Classical coat only on cloth); lamellae laced with leather (Claude's). All by the piece's weight, as plate's straps (`Fitting`). Protocol 213.
- Brigandines stay Leatherwork's.

## Built in PR 10

- The Forge's own model (`dungeon_map`'s `furniture/forge.rs`): a raised stone hearth with coals, a hood and chimney, bellows on an oak stand; its second cell the working floor, the Anvil on an oak stump, the Grindstone and Slack Tub standing beside; a lit one's fire on the coals. Furniture parts may now be of another material than their piece's.
- Every tool's picture (`item_art`'s `tool/smithing*`), the Forge's three standing on it; the Smithing panel draws each step as its tool's picture (Weld and fold keeps its icon, as it uses the Anvil too).
- Blanks' pictures (`item_art`'s `blank.rs`) by blank and metal; parts already had theirs (PR 5). Item Pictures' Smithing page.

## Rules from the research (for PR 2)

Wrought iron can't be hardened by quenching; steel hardens and must be tempered; copper, bronze and brass harden only by cold hammering (work hardening) and crack when worked too far without annealing; quench liquids fastest to slowest brine, water, oil (foundations: a potion gives a weak lasting bonus); up to a third of quenches fail at low skill; folding evens carbon and removes voids, past about 20 folds no more gain; copper alloys forge weld poorly; the anvil's quality counts (rebound). Waste (first guesses): forging 3% a step, each fold 2% more, grinding 10% of a blade, raising, swaging, drawing and fitting 0%, casting 2% (sprues back as a smaller piece). Times about 20 to 90 s a step by grams, mail much longer. No temperature mini-game: the lit forge is the heat; the skills stand for judging colour.

## Blanks

Blade: ingot (or pattern-welded ingot) → Forge → Swage → blade blank; blade blank → Sharpen → Harden → Fit (hilt) → weapon. Plate: ingot → Forge → sheet blank; sheet → Raise → Harden (steel) → Finish → Fit (rivets, Straps) → piece. Mail: ingot → Draw → ring blank (a coil by weight); rings → Weave → shirt, coif, chausses. Scale and lamellar: sheet → Swage (punch, dish) → scale blank; scales with leather or cloth → Fit. Heads: ingot → Forge or Found → head blank → Sharpen → Harden → head (a part).

## PRs (all need Crafting foundations merged)

| # | PR | Needs | Order |
| - | -- | ----- | ----- |
| 1 | Data: `Craft::Forge` and the Small Anvil; tool items; Alchemy's Crucible renamed Cupel; the six skill leaves; Tin and Zinc with ingots in shops; metals' requirements; where forges stand and what they start with; blacksmiths sell tools; this plan and the research into the repo (built) | foundations | first |
| 2 | Rules (`shared::smithing`): the step table (which step decides which option), blanks, metals' rules and special tool needs, quench and rework, alloying and refining, pattern-welded ingots (strength and value rules), waste and times, on `shared::craft` (built) | 1 | in order |
| 3 | Server: the Smith ability, forges lit and fed, the order checked, steps run, practice to the three skills, the pattern check by product skill (built) | 2 | in order |
| 4 | The Smithing panel on `craft_panel` and the Patterns tab (built) | 3 | in order |
| 5 | Parts: buckles and rivets first (Leatherwork), then heads, arrowheads and bolt heads, cask hoops, steel prods, fittings (Woodwork PR 10) (built) | 3 | in order |
| 6 | Tools and hardware: knives, axes, kitchen tools (pans, cauldrons, taps), lanterns, keys, the smith's own tools (built) | 5 | in order |
| 7 | Weapons: blades through both processes with hilting, and blunt heads finished (re-check against Blunt weapons) (built) | 6 | in order |
| 8 | Plate armour, taking Leatherwork's Straps (built; Straps since leatherwork plan PR 5) | 7 | in order |
| 9 | Mail, scale and lamellar (built) | 8 | in order |
| 10 | Models and pictures: forge, anvils, tools, blanks, parts (built) | 1 | independent |
| 11 | Players' Smithing wiki page (built: `docs/smithing.md`) | 9 | last |

Blunt weapons and Shields add head and boss grids: PRs 5 and 7 re-check against them.

## From Glass and pottery's plan

- Pottery makes the Cupel and Smithing's Crucible from refractory clay: PR 1 defines the Crucible item; how it is made may come from Pottery.
- Pewter vessels stay Smithing's (PR 6; pewter is tin and lead, so a Pewter material with Tin).
- Glass and pottery's PR 1 adds a `material` field to vessels, bottles and apparatus (old saves get a default per kind). If Smithing's pewter vessels land first, coordinate with it rather than adding a second field.
