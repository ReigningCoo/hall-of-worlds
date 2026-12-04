# Glass and pottery plan

Glassblowing and Pottery as crafts on the Crafting foundations (`shared::stock`, `shared::craft`, the drafts tab in `craft_panel`), built like Cooking and Alchemy. Owner's decisions, 2026-12-01, planned in the Crafting chats (research: `glass-pottery-research.md` in their notes, 44 sources).

## Owner's decisions

1. **Two skill branches** under Crafting, a sub-skill per tool, learned on first carrying the tool (or first using a bench's own): Glassblowing (Melting: Glass Pot; Blowing: Blowing Iron; Shaping: Jacks; Finishing: Pontil; Annealing: the furnace's own lehr) and Pottery (Wedging: Wedging Wire; Throwing: the wheel's own; Turning: Turning Tool; Glazing: Glaze Mop; Firing: the kiln's own).
2. **Shops:** two new town buildings fitted in as millers were: the **Potter** (most towns) and the **Glassworks** (larger towns and cities).
3. **Benches:** virtual ones at Potter and Glassworks doors, and real ones by hash in some castles and towers: Glass Furnace (1 × 3, stone, fired by kindling, its lehr its own), Potter's Wheel (1 × 1, wood), Kiln (1 × 2, stone, fired).
4. **No waiting items:** drying and annealing are longer steps inside the run; leaving annealing out (or firing wet ware) lowers chance and quality.
5. The designs tab is **Forms**. The glassblower's tool is the **Blowing Iron** (Jewellery has a Blowpipe).

## The craft

- Glass, melt: Glass Pot with sand, a flux (Ash for green forest glass, Soda for clear, a Lead ingot for crystal), lime, cullet and a colourant into Glass stock by colour. Blow: Blowing Iron, Jacks, Pontil, Lehr, the item.
- Pottery, form: Wedging (clay of a body with sand or grog), Wheel, Turning, a Greenware blank. Fire: Kiln (bisque), Glazing (lead, tin, ash, salt, celadon on stoneware only), Kiln again, the item.
- Makes: in glass bottles, cups, goblets, wine bottles, jugs, flasks, the Retort, Alembic and Pelican; in fired clay cups, jugs, tankards, flasks, bowls, the Mortar and Pestle, the Cupel and the smith's Crucible. Later: lantern panes, beads, tiles.

## PRs

1. **Materials and stock** (built): materials Glass, Earthenware, Stoneware, Porcelain (and Pewter, vessels' usual), `material` on vessels and bottles and `shared::ware` for the apparatus and Bowl, Glass stock by colour (`shared::glass`) and Clay by body (`shared::clay`), Sand, Soda, Lime, Grog, colourants and glazes with values, names, pictures and Give Item; the Potter (villages up, 5 × 5) and Glassworks (towns and cities, 7 × 7) fitted in after the mills (`site/town/workshop.rs`), selling them (`shop/workshops.rs`). Claude's choices: cullet is any Glass stock; ruby glass's gold is a Gold ingot; wares keep a form only when not of their usual material; their pictures don't show the material yet (PR 5); pottery's and glass's tools join the shops' lists in PRs 2 and 3.
2. **Glass rules** (built: `shared::glassblowing`): the Glassblowing branch (Melting, Blowing, Shaping, Finishing, Annealing), the Glass Pot, Blowing Iron, Jacks and Pontil (sold by glassworks), `Craft::GlassFurnace` (stone 1 × 3, lit by kindling for the work, its lehr its own; towns with a Glassworks a virtual one; none generated until PR 4); melting (Sand, a flux per Sand: 25 Ash green, a Soda clear, 500 g of Lead crystal; Lime for soda glass; cullet; a colourant a kilogram, Manganese under its dose clearing green, a Gold ingot striking ruby in lead glass) into Glass stock; blowing in order Blowing Iron, Jacks, Pontil, lehr (a mould needing no Jacks but a step plainer; the Pontil for goblets, jugs and the apparatus), the moil back as cullet; the Blowing Iron deciding a vessel's kind, the only option. Leaving out the lehr halves the chance once more and costs a step; green glass a step; crystal, opaque white and ruby halve a melt's chance. Claude's choices: blown items don't keep their colour yet (PR 5 needs it); every amount, step and time a first guess.
3. **Pottery rules** (shared): the Pottery branch, tools, `Craft::PottersWheel` and `Craft::Kiln`, both processes, Greenware, glazes and firing.
4. **The server:** abilities, orders, runs, practice, sub-skills learned, benches placed.
5. **The client:** the two panels with the Forms tab, bench models, item art by material, colour and glaze.
6. **Wiki pages:** glass, pottery, the shops.
