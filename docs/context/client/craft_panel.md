# client: craft_panel

What the crafting panels share (owner, 2026-11-28: the Magic, Cooking and Alchemy panels made consistent, future crafts built the same; crafting panels plan PR 1 of 6): a moving panel with a design tab and a book tab, the book tab's rows, the Name box, the tools as octagons of one size (locked ones pale), the gold insert mark, and the column of buttons on the right with the picture of what is made under them. Markup pieces are macros for each panel's own `html!`, so every panel keeps its own form and ids (several can be open at once); the rest are helpers and spawners each panel calls with its form. Not any craft's rules, drag logic or documents: those stay in each panel's module (`spell_design` now; `cooking` and `alchemy` from PR 2). Native and web.

## Files

- `crates/client/src/craft_panel/mod.rs`: `CraftPanelPlugin` (the octagon material, `give_octagons` in `PostUpdate`), the re-exports.
- `markup.rs`: the macros, each a string literal for `concat!` inside `html!` (crate-wide, `#[macro_export]`): `craft_tabs!(design, book)` (the `tabs` tab bar; pages `design_page` and `book_page`), `craft_name_box!()` (`name_row`, `name_box`, 40 characters), `craft_side!(inner)` (the `side` column, 150 wide), `craft_book!(form, words, empty, removing, picture type, load words)` (a whole book tab as a form of its own, for `dom::document_in` into `book_page`: `book_empty`, `book_scroll`, `book` from the `book_row` template (`picture`, `name`, `about`, `favourite`, `load`, `remove`), the `asking` dialog with `question`, `really_remove`, `keep`).
- `tabs.rs`: `DESIGN`, `BOOK`, `show_tab(dom, form, names, tab)`, `chosen_tab(event, form)`.
- `book.rs`: `BookRow { picture, name, about, favourite }`, `show_book(dom, form, rows)` (in the order given: favourites first is the book's own order), `show_asking(dom, form, question)`, `BookPress` (`Favourite`, `Load`, `Remove` by row; `ReallyRemove`, `Keep`) and `book_press(event, form)`.
- `name_box.rs`: `show_name_box(dom, form, value, automatic)` (the automatic name as the grey placeholder).
- `tool.rs`: `TOOL` (56 px), `ToolLook { icon, colour, tip, locked, shape }`, `ToolShape` (`Octagon`, the default, or `Square` with rounded corners: the Magic panel's effects, owner 2026-11-29), `spawn_tool(parent, look, wrong, marks)` (its shape, its icon on its colour; locked: washed towards the parchment, icon faint; red edge when wrong), `spawn_insert_mark`, `WRONG`, `DRAG_PIXELS`.
- `octagon.rs` (moved from `spell_design`): `Octagon` (fill and edge), `OctagonMaterial` (`assets/shaders/octagon.wesl`, 48 bytes of uniforms for WebGL 2), `give_octagons`.

## Public API

- `CraftPanelPlugin`.
- The macros `craft_tabs!`, `craft_name_box!`, `craft_side!`, `craft_book!` (at the crate's root).
- `DESIGN`, `BOOK`, `show_tab`, `chosen_tab`; `BookRow`, `BookPress`, `book_press`, `show_book`, `show_asking`; `show_name_box`; `TOOL`, `ToolLook`, `ToolShape`, `spawn_tool`, `spawn_insert_mark`, `WRONG`, `DRAG_PIXELS`.

## Depends on

- `dom` (`Dom`, `UiEvent`, `UiValue`, `Solid`), `widgets` (`HoverTip`, `ITEM_EDGE`).

## Used by

- `spell_design` (the Magic panel: tabs, tools, Name box, side column), `abilities` (the Grimoire's rows, `craft_book!`).

## Notes

- Owner's decisions (2026-11-28): every tool an octagon of one size (2026-11-29: but the Magic panel's effects stay square, only wheres octagons); locked ones pale and neither draggable nor clickable (each panel's spots refuse them); click adds, drag down into steps, drag off removes, a gold insert mark; Save / Replace (and later Write) beside a Name box; the side column of buttons with the product under. Book rows: picture with its popup, name, star, a load button (Edit, Make), Remove with its question, favourites first.
- What is dragged is still drawn as an ability (`dom::HeldObject`): wheres round, effects square while held.
- Plan: PR 2 moves Cook and Mix onto this (tabs Cook / Recipes, Mix / Codex), PR 4 adds a generic input box per step, PR 6 the Codex (`docs/context/decisions.md`, the parent chat's plan).
