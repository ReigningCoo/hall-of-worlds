# Woodwork: plan

The owner's plan for Woodwork (agreed 2026-12-01), child 2 of the Crafting plan, built on the Crafting foundations (`shared::stock` planks by weight; `shared::craft` blanks, drafts, options by tool step, quench and quality; the drafts tab in `craft_panel`). Planned as 10 PRs; PR 6 split in two, so 11 in all, all built. Players' page: `docs/woodwork.md`.

## Owner's decisions

1. **Tools:** seven, one sub-skill each under `crafting/woodwork`: Saw (Sawing), Axe (Hewing: any one-handed axe), Froe (Riving), Drawknife (Shaving: planing and tillering too), Chisel (Carving: boring too), Lathe (Turning), Mallet (Joinery: joining the parts in its input boxes; at a fire also steam bending, fire-hardening, toasting). The Auger went into the Chisel, the Plane into the Drawknife, Heat into Joinery.
2. **Green and seasoned wood** on a clock: wood from a player's own logs is green and seasons on world time by thickness; shop planks are seasoned. Green is best for riving and shaving; joinery, casks and bows are worse from it.
3. **Linear:** one row of steps, as Alchemy's (no rows and joins, unlike Cooking).
4. **Metal parts** (arrowheads, hoops, steel prods, fittings, heads) come from Smithing; items needing them waited for its parts PR.
5. **Furniture as items:** every wooden piece that already exists, made, carried and placed in this plan; more kinds in a future plan. Stone ones wait for masonry. Placed only in the player's own Way Inn rooms at first, kept with them, taken back only by whoever placed them; generated furniture is never taken.
6. **Designs page:** "Plans".
7. **The Lathe** only at a Workbench; nothing better than Rare away from one.
8. **Bench:** `Craft::Workbench` (wood, 1 × 2) with its own Lathe; towns' virtual Workbench; placed in wooden buildings, farms, towers and castles (Claude's chances).
9. **Finish:** the last step a bottle of oil; a potion gives the foundations' weak lasting bonus.

## Built

- **PR 1** (#806): the Saw, Froe, Drawknife and Chisel items; the Axe any one-handed axe, the Mallet blunt weapons' Mallet; `crafting_bench`'s Workbench with its Lathe, towns' virtual one, Workbenches placed in sites; the sub-skills, old saves' path kept; carpenters selling the tools.
- **PR 2** (#807): the rules, `shared: woodwork`: processing logs into Boards, Staves, Billets and Shafts (cuts of plank stock), kindling back, seasoning, the all-wood products, the option table, chance and quality, the finish.
- **PR 3** (#808): the server's side: the Woodwork ability, the order checked against what is carried, lying in reach and the workshop, run times, practice, sub-skills learned by carrying a tool.
- **PR 4** (#809): `client: woodwork`, the Woodwork panel and its Plans tab.
- **PR 5** (#810): models of the tools, planks by cut, and the Workbench with its Lathe (`client: item_art`, `dungeon_map`).
- **PR 6** (#811): furniture as items (`shared: furniture`'s `FurnitureForm`), made by Woodwork.
- **PR 7** (#812): Place, putting furniture down in the player's own Way Inn rooms and taking it back (`shared: inn`'s `may_place`, `client: place_furniture`).
- **PR 8** (#813): wooden blunt weapons: clubs, staves, fighting sticks, mallets and mauls, flails.
- **PR 9** (#814): bare wooden shields (`shared: shield`'s `roll_wooden`).
- **PR 10** (#821): metal-fitted products joining Smithing's parts (`shared: part`) by Joinery: metal-headed arrows and bolts, hooped casks, crossbows from prods, hafted weapons with ferrules, butt spikes and langets, shields' bosses and rims, boxes' hinges and corner plates.
- **PR 11**: the players' page, `docs/woodwork.md`.

## Left over

- Taps' brass spigots and the remaining fittings are not joined yet.
- Shields' facings of hide or leather wait for Leatherwork.
- Claude's first guesses for the owner to tune are listed in `docs/context/shared/woodwork.md`'s Notes (yields, seasoning days, blanks' weights, each product's parts and tools, quality steps, waste).
