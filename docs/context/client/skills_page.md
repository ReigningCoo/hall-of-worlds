# client: skills_page

The Skills page: the Character panel's Skills tab (K), showing the skills the character knows as nested accordions (`dom`'s `details`), one row per skill under its parent, with a popup on each row's circle. Not the skills themselves (`shared::skill`) nor the panel and its tabs (`inventory`, which spawns the page as a `common::SkillsPage` node). Native and web.

## Files

- `crates/client/src/skills_page/mod.rs`: `SkillsPagePlugin`.
- `skills_page/markup.rs`: `SKILLS` (form `skills`): the empty note, a `scroll` 640 × 480 with its bar always shown (the panel fits its pages, so the tab keeps its size whether or not the rows overflow) holding the `list`, and two templates: `branch` (a `details` whose body is a `kids` div, so it opens) and `leaf` (nothing to open; a 12 px space where the chevron would be, so values line up). A summary is a 32 px `canvas` (`icon`), the name (filling) and the value. `FORM`.
- `skills_page/rows.rs` (pure, unit tested): `SkillRow { id, under, depth, branch }`; `known_rows(skills)`, one for each known skill that isn't hidden, parents first, each under its nearest known skill above it; `all_rows()`, every skill but the hidden ones under its parent (Learn Skills').
- `skills_page/row.rs`: `fill_skill_row` (a row copied from a form's `branch` or `leaf` into its `list` or the parent's `kids`, `name="d<depth>"`, `open`, name and value) and `show_skill_value` (to a tenth, a dash when not known), for any form with those templates and ids.
- `skills_page/show.rs`: `SkillsTab` (resource: the document, what it lists, the values shown), `spawn_tab` (`document_in` each new `SkillsPage`), `show_rows`: copies the rows in again (`dom.empty`, then `fill_skill_row` each, open as remembered) when which skills are known changes, or into a new document.
- `skills_page/circle.rs`: `SkillCircle { skill, value }` (on any canvas: its circle), `tag_icons` (the tab's canvases get one at the character's value, and `SkillIcon` for the popup), `draw_circles` (each new `SkillCircle`: a round coloured by `widgets::attribute_colour(leans, Shade::Skill)`, the icon in white with a black outline (`widgets::spawn_outlined_icon`), the ring (`widgets::skill_ring`)), `follow_circles` (rings follow their circle's `value`; `RingOf` the canvas), `tenths`.
- `skills_page/values.rs`: `show_values`: each value and the tab's circles that differ, in place, so practice from every blow builds nothing again.
- `skills_page/remember.rs`: `open_paths` (all kept), `open_skill_rows` and `remember_skill_row` (a list's own by key: the tab's `""`, plain paths; another's kept as `<key>:<path>` beside them, Learn Skills' `learn`), `remember_open` (each row's `Flag` by `skills/row.<n>` into `Preferences::open_skills` under `common::CurrentCharacter`), `set_open`. Unit tested.
- `skills_page/popup.rs`: `SKILL_POPUP` (form `skill_popup`), `SkillPopup`, `forget_closed`, `follow_pointer` (resting on a circle 0.15 s opens a `popup hover`, kept open by `dom::KeptOpen` while on it; a locked one stays when another circle is rested on), `keep_up` (its words as the skill is practised).
- `skills_page/details.rs`: `describe` (unit tested): the popup's words.
- `skills_page/icons.rs`: `icon_path(id)`: each skill's game-icons.net icon from a table by path (`ICONS`), or the nearest above it that has one, so single weapons and kinds show their type's unless they have their own; every icon is listed in `xtask/icons.txt` (a test checks every skill has a drawn one). The owner may change any.

## Public API

- `skill_icon(SkillId)`: a skill's icon path in the assets, its own or the nearest above it's (`spell_design`'s wheres and effects).
- For another list of skills as the tab's rows (`debug_menu`'s Learn Skills): `all_rows`, `known_rows` (also `companions`' sheet), `fill_skill_row`, `show_skill_value`, `SkillCircle` (put on each `icon` canvas, its `value` kept up to date by whoever put it), `open_skill_rows` and `remember_skill_row` (its own key in `Preferences::open_skills`).
- `SkillsPagePlugin`. It fills `common::SkillsPage`; `inventory` opens the panel on that tab by `Action::Skills` (K).

## Depends on

- Assets: `icons/` (game-icons.net, drawn by `cargo xtask icons`).
- `common` (`SkillsPage`, `CurrentCharacter`, `Preferences`), `character` (`CharacterSheet`), `dom` (`document_in`, `Dom`, `UiEvent`, `Hit`, `KeptOpen`, `Popup`, `HeldObject`), `widgets`, `shared::skill`.

## Used by

- `inventory` spawns its page; `spell_design` (`skill_icon`); `debug_menu`'s Learn Skills (its rows, circles and open rows).

## Notes

- Only known skills are shown (owner, 2026-11-06: learned by doing), and never the hidden ones, runes (owner). Only one row is open at each level (`name="d<depth>"`; `dom` closes the open sibling). A press anywhere on a row opens or closes it; resting on its circle only opens the popup. In the scroll area open rows stick at the top under their parents (`dom`).
- The rows left open are remembered per character and per server (owner, 2026-12-09), by skill path in `Preferences::open_skills`, saved on each open or close and read when the list is built. A closed row's open rows inside it stay open, as HTML's do.
- When which skills are known changes, the rows are copied in again (open ones staying open, the scroll area keeping its place): a leaf that gains a skill under it must become a row that opens, which a copy can't change. Values and rings change in place.
- The popup says the skill's path, its own value, what a check with it counts, its practice and the attributes it leans on: "Athletics › Climbing: 10.0 (17.9 in checks), from 1000 practice. Leans on Strength and Agility."
- Each skill's circle has a ring round the inside of its edge for its own value (`widgets::skill_ring`, full at 100, coloured by fifths Common to Legendary); a specialisation's second, thinner ring inside it waits for specialising to be built.
- Ids: `skills/row.<n>` (a row's `details`: the debug API's press on `skills/summary.<n>` opens it), `summary.<n>`, `icon.<n>`, `name.<n>`, `value.<n>`, `kids.<n>`, each by `SkillId::number`; `skills/list`, `skills/scroll`, `skills/empty`; `skill_popup/box`.
- Not yet: the gamepad.
