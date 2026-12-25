# client: character

What the character is like: the Character panel's Character tab, which `inventory` opens, in words for now: gender, kind and size, the nine attributes a row (Body, Mind, Spirit) to a line, Health and Mana (most of each and where it comes from), carrying and speed, looks. Skills are on the Skills page (`skills_page`). Abilities have their own tab (`abilities`). Native and web.

## Files

- `crates/client/src/character/mod.rs`: `CharacterPlugin`, `CharacterSheet`, `WithBonuses`, `describe` (what the panel says; unit tested).
- `crates/client/src/character/attribute_lines.rs`: the nine attributes a row to a line, each with what bonuses make of it: "Agility 95 (-5)", from the server's `Attributes` (as they are until it has said).
- `crates/client/src/character/collapse.rs`: `spend_holds` (after `publish_speed`): when the server says its tick (`ServerMessage::Clock`, after every sheet), for each effect on the sheet that holds the player still (`Effect::held_for`) and wasn't seen before, or now lasts longer; a `Welcome` forgets what was seen, so what is left is owed again, writes `SpentEnergy` of the player's speed for every tick it lasts (`WorkEnergy::Paralysed` for a spell's paralysis, which can be given back), as the server spends, so nothing is tried meanwhile; a spell's paralysis ending sooner than it was writes `WorkEnergy::LetGo` for the rest. Speed itself (`publish_speed`) already goes by drink's stage through `Sheet::speed`.
- `crates/client/src/character/listed.rs`: `describe_listed(ListedCharacter)`: what the tab would say of a character offered to choose from, as far as their save tells (gender, kind, attributes, carrying, difficulty, looks; no Health, Mana or speed), for `character_select`.
- `crates/client/src/character/recipe_news.rs`: `ServerMessage::Recipe` (`RecipeNews`): a recipe written or marked put into the sheet's book as the server did, a refusal told as a notice.
- `crates/client/src/character/vitals_lines.rs`: "Health 31 (Toughness 26, +5 bonuses)": the most from the last `Vitals`, its parts from the sheet with what is worn and its effects' bonuses (`Sheet::totals`); playtime isn't sent, so its part ("play") is what the others leave. The server sends `Sheet` again when practice or effects do, so the parts stay right.

## Public API

- `CharacterPlugin`.
- `CharacterSheet(Sheet)` (resource): what the server last said.
- `WithBonuses(Option<Attributes>)` (resource): the attributes with every bonus, as the server last said (`ServerMessage::Attributes`).
- `describe_listed(&ListedCharacter) -> String`.

## Depends on

- `common` (`PlayerSpeed`, `PlayerMoveCost`, `ServerTick`, `PlayerGait`, `CarryLimit`, `OwnVitals`, `SpentEnergy`), `connection` (`FromServer`), `inventory` (`Carried`), `widgets`, `shared::sheet`, `shared::item`, `shared::protocol`.

## Used by

- `dungeon_map` (`CharacterSheet`: which herbs' names the character knows, for the hover box).
- `character_select` (`describe_listed`), `item_popup` (`CharacterSheet`, `WithBonuses`: requirements against the player's attributes).

## Notes

- It writes `common::PlayerSpeed` for `player`, from the sheet and what is carried, and `common::PlayerMoveCost` (by the effects lasting at the server's tick, each frame), and `common::PlayerGait` (`movement::Gait` from the skills), and `common::CarryLimit` (the most that can be carried, `Sheet::capacity`) for `inventory`, which shows it under the inventory's grid, so `inventory` needn't depend on `character`.
- The panel shows only the most the character can carry (`Sheet::capacity`); what is carried now is shown under the inventory (owner's choice). Speed is worked out here from `Carried`, so it follows a move before the server answers.
- Appearance is shown here as words; the token's picture (in `entities`) is the kind's body in colours from it.
- `publish_field` keeps `common::PlayerField` (`Field::for_player` by the kind carried, Observation's value and `common::PlayDifficulty`: all round on Easy and Normal; `Field::of`, the cone, until a difficulty is told), for the player's cone.
