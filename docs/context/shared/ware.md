# shared: ware

What plain made things are made of (glass and pottery plan PR 1, owner 2026-12-01): the apparatus and tools with no form of their own, and through their own forms vessels and bottles. One open field for every craft (Woodwork's wooden bowls, Smithing's pewter and metal mortars, Pottery's stoneware, Glassblowing's glass). Not how any of them look by material (glass and pottery plan PR 5).

## Files

- `crates/shared/src/ware.rs`: the module list and re-exports. Tests in `ware/tests.rs`.
- `ware/kinds.rs`: `ItemKind::{usual_material, ware_categories, ware_takes}`, `materials_in`, `vessel_materials`.
- `ware/form.rs`: `WareForm`, `ware_to`, `Item::made_of`.
- `ware/finish.rs` (PR 5): `Finish`, `Item::finish`, `Item::set_finish`.

## Public API

- `ItemKind::usual_material()`: a ware's material when nothing says (Retort, Alembic, Pelican Glass; Cupel Earthenware; `SmithsCrucible` Stoneware; `MortarAndPestle` Bronze; Bowl Wood); `None` for any other kind. `ware_categories()` (Retort and Alembic glass, fired clay or metal; Pelican glass; Cupel fired clay or bone; Crucible fired clay; Mortar metal, fired clay or wood; Bowl wood, fired clay, glass or metal), `ware_takes(material)`.
- `WareForm { material }` (`ItemForm::Ware`): kept only for another material than the usual one, so usual ones stack and look as before. `Item::name` puts it first ("Stoneware Bowl"). `ware_to(kind, asked)`: `Ok(None)` for nothing or the usual one, refused (`Field::Material`) for one it can't be.
- `Item::made_of()`: a ware's, vessel's (`VesselForm::material`) or bottle's (`BottleForm::material`) material, else the kind's usual one; `None` for other kinds. `value` prices them by it.
- `Finish::{Glass(GlassColour), Glaze(pottery::Glazing)}` (PR 5): a blown piece's glass colour or a fired pot's glaze, kept on `VesselForm::finish`, `BottleForm::finish` and `WareForm::finish` (older saves none). `Item::finish()`; `Item::set_finish(finish)`: on a vessel's or bottle's form, a ware's (one of its usual material getting a `WareForm` for it, named as the plain kind: "Retort"). `glassblowing::blow` and `pottery::fire` set it; the client draws by it (`item_art`'s `skin.rs`).
- `materials_in(categories)`, `vessel_materials(vessel)`: Give Item's choices.

## Depends on

- `glass` (`GlassColour`), `pottery` (`Glazing`), `item`, `item_form` (`ItemForm`, `Field`, `Refused`), `material`, `vessel` (`VesselKind`), `serde`.

## Used by

- `item_form` (`give_form_to`, `fields`, `choices`), `value` (`material` by `made_of`), `shop` (potters' and glassworks' wares), crafts through `fields` (Woodwork's bowls and Smithing's mortars now keep their wood or metal).

## Notes

- A ware's weight is its kind's whatever its material, for now.
