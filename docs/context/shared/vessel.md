# shared: vessel

Vessels (drinks plan PR 2, `docs/context/design/food-gathering.md`): one item kind, `ItemKind::Vessel`, not counted, whose form says which vessel it is and the one liquid in it by the millilitre (`shared::potion`'s liquids, never a potion). Filled and emptied by `shared::pour`; water drunk from one does nothing, juice and cordial restore Mana (`shared::juice`), and a fermented drink twice as much, with its units of alcohol (`shared::alcohol`). Pictures are the client's `item_art` (`vessel.rs`).

## Files

- `crates/shared/src/vessel.rs`: the module list and re-exports. Tests in `vessel/tests.rs`.
- `vessel/any.rs`: `any_vessel`: which of a craft's own vessels a run makes when its draft asks for none, among those it can.
- `vessel/kind.rs`: `VesselKind`.
- `vessel/form.rs`: `VesselForm`, `Item::vessel`.
- `vessel/drink.rs`: `SERVING_ML`, `VesselForm::drinkable`, `drunk`, `Item::is_drinkable_vessel`.
- `vessel/roll.rs`: `vessel_to`, `vessel_for_shop`.

## Public API

- `VesselKind::usual_material()` (glass and pottery plan PR 1: Tankard and Goblet Pewter, Cup and Jug Earthenware, Drinking Horn Horn, Wine Bottle Glass, Flask and Waterskin Leather), `categories()` (what each may be made of: wood, metal, fired clay, glass, leather, horn by kind), `takes(material)`.
- `VesselKind` (Tankard 500 ml, Cup 250, Goblet 200, DrinkingHorn 300, WineBottle 750, Jug 1500, Flask 500, Waterskin 2000; `ALL` smallest first): `name`, `most_ml`, `empty_grams` (200 g to 1.1 kg, first guesses), `shape` (1 × 1, the horn and wine bottle 1 × 2, jug and waterskin 2 × 2), `seals` (only the wine bottle).
- `VesselForm { vessel, liquid, ml, sealed, glass, material }` (`material`: none for the kind's usual one and older saves, kept through pouring; `made_of(material)`, `material()`; named with it first when not usual, "Glass Tankard of Water") (`ItemForm::Vessel`; `glass`: a sealed drink's `ferment::GlassTime`, tavern furniture plan PR 2): `new` (empty), `holding(liquid, ml)` (clamped, unsealed, emptied keeping its material and finish, a new glass clock but for `opened_for`; none or 0 is empty), `full_of`, `sealed()` (if it seals and holds something), `is_empty`, `room`, `name` ("Tankard", "Tankard of Water"), `grams` (empty plus a gram a millilitre).
- Drinking: `SERVING_ML` (250); `drinkable` (it holds a water, juice, cordial, fermented drink or milk: `Liquid::is_drink`), `drunk()` (the form after one serving or what is left, and the millilitres; nothing for oil), `Item::is_drinkable_vessel` (which `bonus::usable_on_self` and `may_use_on_self` accept, so letting go of one on the clothes drinks).
- `vessel_to(rng, request)`: Give Item's and shops' vessel: which (`RollRequest::vessel`, `Field::Vessel`) rolled unless asked (among those that may be the material asked, `Field::Material`), empty or full of an asked liquid (milk and honey of a rolled animal, `shared::farmyard`); a potion is refused (`Field::Liquid`). `vessel_for_shop(shop)`: carpenters Tankard and Cup, leatherworkers Flask, Waterskin and Drinking Horn, jewellers Goblet, herbalists Wine Bottle and Jug, potters Cup, Jug, Tankard and Flask, glassworks Cup, Goblet, Wine Bottle, Jug and Flask (`shop::stock_request` asks for one). `vessel_material_for_shop(shop, seed)`: carpenters' of a plank wood, potters' of a clay body, glassworks' glass, else the usual one.

## Depends on

- `potion` (`Liquid`, `LiquidKind`), `item` (`Item`, `Shape`), `item_form` (`ItemForm`, `RollRequest`, `Refused`, `Field`), `site` (`BuildingKind`), `rng`, `serde`.

## Used by

- `item` (`ItemKind::Vessel`, Other; its form's cells and grams), `item_form` (`give_form_to`, `fields`, `choices`), `pour`, `bonus` (drinking), `shop` (`sells`, `stock_request`), server `connections/drink_vessel.rs`, client `item_art` (`Look::Vessel`), `item_popup` (what it holds), `inventory` (drinking shown at once), `debug_menu` (Give Item's vessel dropdown).

## Notes

- Not counted, so never stacks unless two look the same (both empty and of one material). Pictures don't show the material yet (glass and pottery plan PR 5).
- Only a wine bottle seals, when filled from a cask; any pour or drink from it unseals it.
- A sealed wine bottle of a fermented drink ages in its glass wherever it is (`ferment/glass.rs`, owner's decision 2026-11-22), 10% faster on a wine or spirit rack (`shared::bottle_rack`). Its glass clock is never shown and isn't compared for stacking.
