# Research: smithing (metalwork)

How smiths turn metal into weapons, armour, tools and hardware, for the Smithing craft: its bench, tools, steps, sub-skills, blanks and rules, built on the Crafting foundations (agreed 2026-12-01: `shared::stock` ingots by weight, `shared::craft` blanks, drafts, options by tool step, quench, quality; the drafts tab in `craft_panel`) and the Cooking and Alchemy step panels. Researched 2026-12-01 for the owner's review. The owner's answers and the agreed plan are `design/crafting.md`; where they differ from the proposal here, they win, and the code wins over both.

## Method

120 Wikipedia articles on smithing in general (Blacksmith, Forging, Forge, Armourer, Swordsmith, Whitesmith, Locksmithing, Coppersmith, Tinsmith), smelting and refining (Bloomery, Finery forge, Cementation process, Crucible steel, Wootz, Tamahagane, Tatara, Wrought iron, Bronze, Brass, Slag, Charcoal, Cupellation), forging operations (Forge welding, Pattern welding, Upsetting, Swaging, Raising, Planishing, Sinking, Repoussé, Riveting, Wire drawing), heat treatment (Quenching, Tempering, Annealing, Differential heat treatment, Case hardening, Decarburization), tools (Anvil, Hammer, Tongs, Hardy hole, Swage block, Bellows, Slack tub, Fuller, File, Grindstone, Whetstone, Draw plate, Mandrel, Vise, Chisel, Punch, Shears), finishing (Polishing, Bluing, Gilding, Damascening, Etching, Engraving, Niello, Sharpening), armour making (Mail, Plate, Lamellar, Scale, Brigandine, Splint, Helmet), casting (Lost-wax, Sand casting, Bell-founding, Crucible) and hardware (Nail, Lock, Key, Lantern, Horseshoe, Hinge, Chain, Wire, Sheet metal). Claude Opus read each through the API for facts as `{subject, kind, value, quote}` in 16 kinds (process, step, tool, heat, time, yield, loss, input, product, quench, finish, defect, quality, skill, workshop, other). A script checked every quote against its article: 3,013 checked, 1 failed. Modern industry (CNC, presses, gas quenching) was read past by hand. Tools and data: `~/.claude/research-tools/smithing/` (`facts.py`, `collate.py`, `data/facts_checked.json`).

## What the sources say (the parts a game can use)

**The workshop.** A smith's set is hammers, anvil, tongs, the forge hearth and bellows. The anvil stands within one step of the forge so the work keeps its heat, on a heavy log or stand; the slack tub (a tub of water) stands by it, used to harden steel, cool work for handling and damp the fire. The light is kept dim and even: direct sunlight hides heat colours, and quenching is done in low light (Japanese smiths at night). A forge's fire is controlled by air, fuel and the fire's shape; more air burns hotter, cleaner and faster. Charcoal is the traditional fuel (burns above 1,100 °C); a campfire is about 200 °C too cool to smelt copper.

**Heat by colour.** Iron glows red, orange, yellow, then white; bright yellow-orange is the forging heat; hardening is at cherry red (about 750 to 870 °C); forge welding at intense yellow to near white (900 to 1,500 °C by carbon: the purer the iron, the hotter). Tempering colours on polished steel run straw, brown, purple, blue (205 to 595 °C): hard tools straw, springs blue. Overheating grows coarse, weak grain, and burning (sparks) spoils a weld.

**Metals behave differently.**
- Wrought iron is soft, tough, easily forge welded, but **cannot be hardened** by quenching; a wrought-iron knife blunts and bends.
- Steel (more carbon) can be hardened by quenching, then must be tempered, as hardened steel is brittle. High carbon holds an edge but can shatter; low carbon bends.
- Copper, bronze and brass are **not hardened by quenching** (copper even softens); they harden by **cold hammering** (work hardening), and crack if worked too far without annealing (heating and cooling to soften again). Copper is soft enough to work cold; bronze casts well (expands slightly as it sets, filling fine detail); brass is softer than bronze, unsuited to most weapons, easy to cast.
- Copper and its alloys forge weld poorly; even a little copper in iron spoils welding. Iron and steel weld together only when their carbon contents' welding heats overlap.
- Bronze is copper with tin (bell metal about 1,100 °C, over 25% tin brittle); brass is copper with zinc (cementation: zinc ore and copper in a sealed crucible at about 900 °C). Tin melts at 232 °C, zinc at 420 °C.

**Steps and their order.**
- *Blades:* forge to shape (draw out, fuller, bevel), rough grind, harden (quench edge first, vertically, or it warps), temper, finish grind and polish, hilt (tang through guard, grip and pommel, peened or nutted). Japanese work: a soft core wrapped in a hard jacket, folded and welded many times (more than about 20 folds gives no more benefit), clay on the back for a hard edge and soft spine (the hamon), polishing as long as forging. Pattern welding: rods of iron and steel layered, twisted and welded into a blade, a visible pattern, tougher than either alone. Up to a third of swords were ruined in quenching.
- *Plate:* sheet hammered out, then **raised** over stakes and blocks in courses of hammering and annealing (no metal lost), **planished** smooth, articulated in lames and riveted; fitted to the wearer like a tailor. Fluting stiffens a plate. A full harness of well-tempered steel weighs 15 to 25 kg.
- *Mail:* wire drawn through a draw plate (about three draws between anneals; each draw 15 to 45% thinner), coiled on a mandrel, cut into rings, each ring linked with four others and riveted (unriveted mail is pierced by most thrusts). Very slow and expensive.
- *Scale and lamellar:* plates punched, dished, laced in rows (lamellar, no backing) or sewn or riveted to a leather or cloth backing (scale). Brigandine: small plates riveted inside cloth, simple enough for the wearer to repair.
- *Wire:* hammered plates slit into strips and drawn, or a forged rod drawn.
- *Nails:* a square rod drawn to a point, cut off, set in a nail-header and the head hammered.
- *Keys and locks:* filing, the whitesmith's work; locks made by hand took hours.
- *Casting:* pattern pressed into sand or modelled in wax, mould dried (a damp mould can throw molten metal), metal poured through a sprue; sprues and risers cut off and melted again. Bells and bronze parts were cast.

**Tools a game could use** (one sub-skill each, foundations rule): the forge with bellows, anvil (hardened face; a good one returns 50 to 99% of the blow; face marks go into the work), hammers (hand hammer by the smith, sledge by a striker; raising, planishing, chasing hammers), tongs (smiths make their own, often 20 or more pairs), hardy tools and swages in the anvil's hardy hole (fullers, top and bottom swages, hot cut), swage block, slack tub, punches and drifts, chisels hot and cold, shears and snips, files (rough to dead smooth; skilled filing gives fine tolerances: the whitesmith's hallmark), grindstone (friction heat can ruin a temper) and whetstones, draw plate and draw tongs, mandrel and triblet, stakes and dollies, rivet sets, the vise, crucibles and moulds.

**Losses.** Forging moves metal rather than removing it (punching rearranges it), losing only scale; each welding heat burns some carbon; grinding a fuller wastes what forging one keeps; raising, swaging and wire drawing lose nothing; cast sprues are melted again; folding loses carbon and scale. Making tamahagane, only about a third of the bloom suits swords.

**Quality.** Better anvil and hammer; a clean weld (scale or dirt in it weakens it); the right heat (not overheated); the right quench (fastest to slowest: brine, water, oil, air: water hardest with a small risk of cracks, oil gentler); tempering after; folding evens carbon and removes voids; grain worked along the piece; polishing (an unskilled polisher spoils the geometry). Skill appears again and again: accurate hammering needs practice; tempering by colour needs much practice; the hamon's clay was a school's secret.

**Specialists.** Blacksmith (iron and steel), armourer, swordsmith and bladesmith (bladesmiths also do woodwork for handles and leather for sheaths), whitesmith (filing, polishing, locks and keys), coppersmith and brownsmith (copper, brass), tinsmith, locksmith, nailer, farrier, bellfounder, mail maker. Japanese smiths split forging, folding, polishing and hilting between specialists.

## What the sources didn't say, and what to do

| Gap | Decision proposed |
| --- | --- |
| Times in game terms (real forging took hours to weeks) | Game times by step and grams, like Cooking's run seconds: about 20 to 90 s a step, mail much longer (a long progress bar), all first guesses to tune |
| How much scale a heat loses | Worked out: forging 3% a step, each fold 2% more, grinding 10% of the blade, raising, swaging, drawing and fitting 0%, casting 2% (sprues back as a smaller piece) |
| Exact heats and timing | Simplified: no temperature mini-game; heat is the forge being lit, and the sub-skill stands for judging colour |
| Charcoal | No charcoal item yet: the forge burns kindling for now; charcoal later (Woodwork's charcoal pile, sourced at 5 days a stack), maybe better heat |
| Ore and smelting | Waits for the gathering plan (owner: shops first); refining iron to steel and alloying can come before |

## Proposal for the owner

**The bench: a Forge** (`Craft::Forge`, stone, 1 × 2: hearth with bellows and an anvil beside it), fired as hearths are (lit with kindling by Make Campfire, always lit in households: castles, forts, towns), holding the heavy tools: anvil, slack tub, grindstone. Heat steps (forging, welding, raising hot, hardening, casting) need a lit forge; cold steps (grinding, filing, wire, mail, riveting, cold hammering of bronze) work anywhere with the tools to hand, as Cooking's cold steps do. A campfire is too cool. Towns give a virtual forge, as they give a virtual hearth; castles and forts have one, perhaps villages' smithies when they exist.

**Tools as steps, a sub-skill each** (Smithing's leaves):

| Tool (item) | Step | Sub-skill | Heat | What it decides |
| --- | --- | --- | --- | --- |
| Anvil with hammer | Forge: draw out, upset, bend, flatten to sheet, fold | Forging | hot (cold for bronze, copper: work hardening) | a blade's build, length, width, curve, point, shape, section, tang; a head's shape; a sheet's thickness |
| Anvil with hammer, a join of two rows | Weld (pattern welding, core and jacket) | Forging | hot | pattern-welded or laminated blank |
| Swage block and fullers | Swage: fuller, ridges, rods, nail heads | Swaging | hot | fuller, section ridges, ricasso |
| Stakes and raising hammers | Raise and planish | Raising | hot or cold | armour pieces' shape (style, breast, fluting, bowls), pans, cauldrons, bosses |
| Draw plate and mandrel | Draw wire, coil rings | Mailmaking | cold | wire gauge, ring size |
| Mail pliers and rivet set | Weave and rivet mail; rivet plates and lames | Mailmaking or Fitting | cold | mail's links and weave; plates' rivets and lacing |
| Slack tub | Harden and temper (quench) | Hardening | hot | the quench liquid (water, brine, oil, a potion: foundations); steel only, iron and bronze gain nothing; a crack chance by skill |
| Grindstone and whetstone | Grind and sharpen | Sharpening | cold | edges, points, ground fullers (losing grams) |
| Files and polishing | File, polish, decorate | Finishing | cold (bluing warm) | finish (Bright, Blackened, Russet, Blued, Tinned, Gilt, Etched; Painted and Lacquered later with dyes), engraving and inlay |
| Bench vise and fitting tools | Hilt and fit | Fitting | cold | guard, pommel, grip (wood, leather, bone, from other crafts' stock), straps and buckles on armour |
| Crucible and moulds | Melt, alloy, refine, cast | Founding | hot | ingots of a new metal (bronze, brass, steel), cast pieces (pommels, guards, mace heads, buckles, bells, cauldrons) |

Tongs and a hammer are needed for every hot step but are not steps themselves (as a tap is for casks).

**Blanks** (foundations: a few steps make a blank, the next process's input):
- *Blade:* Process 1 at the forge: ingot (or a pattern-welded billet from two rows joined) → Forge → Swage → **blade blank** (its length, width and profile from the draft). Process 2: blade blank → Grind → Harden (the quench) → Fit (hilt from wood or leather stock) → the weapon. History hilts after the quench; the quench's potion bonus stays on the blade.
- *Plate armour:* ingot → Forge → **sheet blank**; sheet → Raise → Harden (steel) → Finish → Fit (rivets, leather straps) → the piece.
- *Mail:* ingot → Draw → **ring blank** (a coil of rings by weight); rings → Mail pliers (weave, rivet) → the shirt, coif or chausses.
- *Scale, lamellar, brigandine:* sheet → Swage (punch, dish) → **scale blank**; scales with leather or cloth stock → Fit → the piece.
- *Heads* (axes, maces, war hammers, flail heads from Blunt weapons): ingot → Forge (or Cast) → **head blank**; head → Grind → Harden → Fit (haft from wood stock).
- *Tools and hardware:* knives and axes as blades; pans, cauldrons and taps raised or cast; lanterns from sheet (horn or glass panes from other crafts); keys filed to a lock; arrowheads, bolt heads and crossbow prods (Ranged); spanning tools; the smith's own tools (anvils, hammers, tongs, files), as smiths made their own.

**Rules worth having (all from the sources):** iron can't be hardened, steel must be tempered after quenching, bronze and copper harden by cold hammering and crack when overworked; up to a third of quenches fail at low skill; folding helps up to about 20 folds; each weld or fold costs a little metal; the anvil's quality counts (rebound); hilting and straps use other crafts' stock directly, not their blanks.

**Skill leaves:** keep Weaponsmithing, Armoursmithing and Blacksmithing as the skills a draft is checked against when used (a sword draft beyond your Weaponsmithing gets the note and the lower chance), and add the tool leaves (Forging, Swaging, Raising, Mailmaking, Hardening, Sharpening, Finishing, Fitting, Founding) for steps' quality, as Cooking's and Alchemy's are. Alchemy already has a "Grinding" leaf, so the grindstone's is "Sharpening".

**Designs page:** "Patterns" (the foundations' suggestion).

## Questions for the owner

1. **Product leaves:** keep Weaponsmithing, Armoursmithing and Blacksmithing as the skill a draft is checked against, with the tool leaves beside them for quality (14 leaves under Smithing)? Or tool leaves only, the draft checked against Smithing itself?
2. **Tools:** are the eleven steps and nine tool leaves above right, or fewer (Swaging into Forging, Fitting into Finishing, Founding left to Jewellery or a later casting plan)?
3. **Heavy tools:** the anvil, slack tub and grindstone only on a forge (never carried), the hand tools carried? And a virtual forge in towns, as their hearths?
4. **Fuel:** kindling until a charcoal item exists (Woodwork or gathering), charcoal then burning hotter or longer?
5. **Alloying and refining:** add Tin and Zinc as metals (ingots in shops) so bronze and brass can be made, and iron + charcoal → steel in the crucible? Or buy bronze, brass and steel only for now, until gathering?
6. **The crucible:** Alchemy already has a Crucible item (calcining). Share the item with a different sub-skill per craft, or give smiths their own (a "Melting Pot")?
7. **Failure:** a cracked quench ruins the blank (lost, the metal back as scrap stock), or only drops quality?
8. **Hilting order:** the quench before fitting the hilt (historical), with the potion bonus kept on the blade, or the quench last as the foundations' example?
9. **What it makes first:** blades, blunt heads, plate, mail, scale, kitchen tools, lanterns, keys, ammunition heads, the smith's own tools: all in this plan, or weapons and armour first and hardware later?
10. **Mithril and Adamantine:** worked like steel at higher Smithing (by `Material::tier`), or needing something more (a hotter forge, a special quench)?
11. **Pattern welding:** a look (a patterned blade, a new `Decoration`) with a small quality bonus, or a property of its own (tougher: fewer breaks once durability exists)?
12. **Designs page name:** "Patterns"?

## PR plan (draft, after the answers; needs Crafting foundations merged)

1. **Smithing data:** `Craft::Forge` (fired, its heavy tools), the tool items (anvil, slack tub, grindstone, smith's hammer and tongs, swage block, stakes, draw plate, mail pliers, files, vise, crucible and moulds as agreed), the sub-skills, where forges stand (towns' virtual forge, castles, forts) and what they start with; blacksmiths sell the tools.
2. **Smithing rules** (`shared::smithing`): the step table (which tool decides which option, for blades, heads, armour, tools), blanks, metals' rules (hardening, work hardening, cracking), waste and times, alloying and refining as agreed, on `shared::craft`'s quality and chance.
3. **The server:** the Smith ability, a forge lit and fed, running steps, practice and the draft check.
4. **The Smithing panel** on `craft_panel` (rows and joins for welding, drop spaces for ingots, blanks, stock and quench liquids, the Patterns tab).
5. **Models and pictures:** the forge, anvil and tools on it, blanks' pictures (independent after 1).
6. **Armour processes:** plate, mail, scale, lamellar and brigandine through the steps (after 2 and 3; perhaps two PRs, plate and mail).
7. **Hardware and the wiki:** kitchen tools, lanterns, keys, ammunition heads, the smith's own tools; a players' Smithing page.

Blunt weapons and Shields, queued ahead, add head and boss grids this plan makes: their steps are re-checked when those land.

## After the Woodwork plan (agreed 2026-12-01)

- Woodwork's PR 9 waits for Smithing's metal parts and joins its hafts and handles to Smithing's heads, and fits metal arrowheads and bolt heads, iron cask hoops and steel crossbow prods. So Smithing makes **part items** (heads for axes, maces, hammers, spears and polearms; arrowheads, bolt heads, hoops, prods, fittings), carrying material, quality and any quench bonus into the joined piece, in an early PR (5b, after the server). Sword and knife hilts stay Smithing's Fitting, taking wood and leather stock directly.
- Woodwork is linear (one row, as Alchemy). Proposed for Smithing too: welding takes two pieces in one Forge step's input boxes, as Woodwork's Mallet joins parts, instead of Cooking's rows and joins.
- Questions 13 (linear) and 14 (the parts split) added to the review page.

## After Leatherwork's decisions (owner, 2026-12-01)

- Buckles and rivets come from Smithing as part items and go first (Leatherwork's goods PR waits for Smithing's parts PR, 5b).
- Brigandines and anything mainly leather with metal in it are Leatherwork's, taking Smithing's rivets.
- Plate stays Smithing's; its Fit step takes Leatherwork's Strap part items, not leather stock.
- Scabbards and sheaths are Leatherwork's belt items; hilting makes no sheath.
