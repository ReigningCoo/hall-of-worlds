# shared: woodwork

Woodwork (woodwork plan, owner 2026-12-01; its 10 PRs are in the Crafting chats' notes, `woodwork-plan.md`): one row of steps, as Alchemy's, each step with one of seven tools, each tool with its own sub-skill under `crafting/woodwork`. PR 1 has only the tools and their sub-skills; the rules (processing, seasoning, blanks, the option table) come in PR 2, on `shared::craft`. The Workbench that holds the tools and has the Lathe is `crafting_bench`'s (`Craft::Workbench`).

## Files

- `crates/shared/src/woodwork.rs`: the module list and re-exports. Tests in `woodwork/tests.rs`.
- `woodwork/tool.rs`: `Tool`, the sub-skills' paths, `MALLET`, `is_mallet`.

## Public API

- `Tool::{Saw, Axe, Froe, Drawknife, Chisel, Lathe, Mallet}` (serde; new ones at the end): `ALL`, `name()`, `sub_skill()` (Sawing, Hewing, Riving, Shaving, Carving, Turning, Joinery), `item()` (its kind: `ItemKind::Saw`, `Axe`, `Froe`, `Drawknife`, `Chisel`, `Hammer`; `None` for the Lathe, a Workbench's own), `of_item(item)` (the tool an item serves as: the four new kinds themselves, any one-handed axe the Axe by `woodcutting::HeldAxe`, blunt weapons' Mallet the Mallet), `index()`.
- `WOODWORK`, `SAWING`, `HEWING`, `RIVING`, `SHAVING`, `CARVING`, `TURNING`, `JOINERY`: the paths.
- `MALLET` ("Mallet", `blunt::table`'s hammer row), `is_mallet(item)`.

## Depends on

- `item` (`Item`, `ItemKind`), `item_form` (`ItemForm::Blunt`), `woodcutting` (`HeldAxe`), `serde`.

## Used by

- `crafting_bench` (`Craft::takes_item`, `new_tool`), `shop` (`give_stock_form`'s Mallet).

## Notes

- The Mallet is blunt weapons' Mallet rather than a new item (found on re-checking the plan against blunt weapons, already merged): a carpenter's Hammer is always one. The Axe is any one-handed axe, as Cooking's Knife is any knife.
- Sub-skills aren't learned or practised yet: the server's side is PR 3.
