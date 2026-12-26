# shared: stock

Stock: the in-between materials crafts work from (crafting foundations PR 1, owner 2026-12-01): ingots of a metal, abrasives (jewellery plan PR 1: emery and diamond dust), leather of an animal by its tannage, cloth of a fibre and weave, thread of a fibre, planks of a wood, and raw fibre (tailoring plan PR 1, its traits in `shared::fibre`). Not processing (smelting, tanning (`shared::tanning`), weaving, sawing), which belongs to each craft, and not the crafting rules (`shared::craft`, foundations PR 2).

## Files

- `crates/shared/src/stock.rs`: the module list and re-exports. Tests in `stock/tests.rs`.
- `stock/kind.rs`: `Stock` (Ingot, Leather, Cloth, Thread, Plank, Fibre, Abrasive, Glass, Clay; `ALL`, `kind`, `of`, `materials`, `takes`, `usual_grams`, `most_grams`, `shape(grams)`), `TANNAGES`, `FIBRES`.
- `stock/form.rs`: `StockForm`, its name and cells, `Item::stock`.
- `stock/pieces.rs`: `new_item`, `new_pieces`, `joins`, `take_grams`, `Item::join_stock` (crate only).
- `stock/dev.rs`: `dev_stock` (Give Item's and shops'), `hide_animals`, `glass_colour` (glass's colour by `GlassColour::often`), cloth's weave rolled (twill too since tailoring plan PR 1), raw fibre's fibre.
- `stock/shop.rs`: `shop_material`: what town shops keep of each (common metals, Tin and Zinc since smithing plan PR 1, tannages, fibres, woods, abrasives, weighted); `jewellers_ingot`.

## Public API

- `Stock`: one per `ItemKind` (`Ingot`, `Leather`, `Cloth`, `Thread`, `Plank`, `Fibre`, `Abrasive`, `Glass`, `Clay`). Glass (glass and pottery plan PR 1): material Glass, its colour by key in `source` (`glass::GlassColour`, `StockForm::glass_colour`), cakes of 1 kg up to 10 kg, cells as ingots, named "Green Glass", worth its colour's `value_percent`; cullet is any glass. Clay: material its body (`clay::BODIES`), lumps of 2 kg up to 20 kg, named "Stoneware Clay", worth a quarter of its fired material. Abrasives (jewellery plan PR 1, `ABRASIVES`) are Emery or Diamond Dust, pouches of 100 g, at most 1 kg, named for the mineral, put in a Lapidary Wheel's storage. Raw fibre's material is the thread it spins into (the thread's materials), its fibre by key in `source`; pieces of 500 g, at most 10 kg, bulkier than cloth. Materials: every metal; Leather, Suede, Rawhide, BuffLeather, Fur, Parchment (leatherwork plan PR 3, tanned in a Tannery: `shared::tanning`); the fibres Linen, Hemp, Ramie, Cotton, Wool, Silk, Haircloth (cloth also Felt); every wood (`material::WOODS`). Usual pieces 1 kg, 1.5 kg, 1 kg, 100 g, 3 kg; most 10 kg (thread 1 kg, planks 20 kg). Cells grow with grams (planks long: 2 to 8 cells, then two rows).
- `Stock::DragonScales` (dragons plan PR 1): material DragonScale, only from butchering dragons (`butchery/item.rs`) and Give Item; never in shops, though `shop::kept` has a row for it. Worked by `smithing::workable`.
- `StockForm { stock, material, source, weave, grams, wood, pattern, textile }` (`ItemForm::Stock`): `source` is leather's animal by key (`livestock::Carcass::of_key`) or raw fibre's fibre (`fibre::Fibre::of_key`; `StockForm::fibre()`), `weave` cloth's (`clothing::Weave`), `wood` a plank's cut and green day (`woodwork::WoodCut`, woodwork plan PR 2; none for shop planks and older saves: seasoned Boards), `pattern` a pattern-welded ingot's (`smithing::Pattern`, smithing plan PR 2; none for the rest), `textile` what Tailoring did to fibre, thread or cloth (`tailoring::Textile`, tailoring plan PR 3: carded, combed or tow, thread's grade and plies, a dyed colour, cloth's pattern, lawn or net, a narrow band, fulled; none for shop stock and older saves), its words before the name ("Crimson Striped Wool Twill Band"). `name()`: "Iron Ingot", "Pattern-welded Steel Ingot", "Cow Suede" (the animal from its hide's cured name), "Silk Velvet Cloth", "Wool Thread", "Oak Plank" (a Board), "Sheep's Wool" (raw fibre, by its fibre), "Yew Stave", "Ash Billet", "Ash Shaft". `shape()`.
- `new_item(form, quality, id, made_at)`; `new_pieces(form, quality, made_at, new_id)`: the same in as many pieces as `most_grams` needs (what tailoring and tanning make); `Item::stock()`.
- `joins(piece, adding)`: whether two pieces become one: both alone, alike but for grams (`Item::looks_like`, which ignores stock's grams), together within `most_grams` and in the same cells as `piece` (so the joined piece still fits where it lies). `StackLimits::room` answers 1 or 0 by it and `Item::put_on` adds the grams; `StackLimits::most_of` is 1, so Give Item makes separate pieces.
- `take_grams(piece, grams, id)`: a new piece of `grams` cut off, the rest left; `None` for all of it or none.
- `dev_stock(stock, asked, seed)`: a usual piece of the material asked for (refused for one it can't be) or rolled; leather's animal, raw fibre's fibre (`Fibre::often`) and cloth's weave rolled from the seed. `hide_animals(material)`: kept then hunted animals with hides, fur only from pelts.
- `shop_material(stock, seed)`: a shop's piece's material (`shop::stock_request` asks for it); abrasives emery 80, diamond dust 20; clay earthenware 70, stoneware 25, porcelain 5. `jewellers_ingot(seed)`: a jeweller's ingots, silver (70) or gold (30) (jewellery plan PR 1).

## Depends on

- `item` (`Item`, `ItemKind`, `Shape`, `Quality`), `fibre` (`Fibre`), `glass` (`GlassColour`), `clay` (`BODIES`), `item_form` (`ItemForm`, `Refused`), `material`, `clothing` (`Weave`), `livestock` (`Carcass`, `Livestock`, `Hunted`, `Cure`), `woodwork` (`WoodCut`), `smithing` (`Pattern`), `rng`, `id`, `serde`.

## Used by

- `craft` (`take_material` through `take_grams`; work pieces drawn as stock), `smithing` (ingots welded and alloyed), `item` (the five kinds: Materials, with quality, little labour, `stock_def.rs`; stacking in `stack.rs`), `item_form` (name, shape, grams, `choices`' materials, `give_form_to`), `value` (material by weight × `per_kg` + a few minutes' labour), `shop` (blacksmiths ingots, carpenters planks, tailors cloth and thread, leatherworkers leather), client `item_art` (`StockLook`), `item_popup` (`about-ingot` and the rest).

## Notes

- Each piece is its own item, never counted: a stack is one piece, its weight its grams (owner: counted by weight, partly used).
- No precious or magical metals in shops yet; Give Item makes any.
- Saves and messages name leather's animal by key.
