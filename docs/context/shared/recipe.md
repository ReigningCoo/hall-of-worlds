# shared: recipe

Recipes (plan: `docs/context/design/food-gathering.md`): recipe scrolls as items, and each character's recipe book of learnt and own recipes. Cooking's recipes, Alchemy's formulas written on the Mix tab (crafting panels plan PR 6, the Codex), and item crafts' drafts (`shared::craft::Draft`, crafting foundations PR 2). A cooking recipe itself, and every real dish's, is `shared::cooking`'s `Recipe`.

## Files

- `crates/shared/src/recipe.rs`: the module list and re-exports. Tests in `recipe/tests.rs`.
- `recipe/craft.rs`: `Craft` (Cooking, Alchemy, Woodwork (woodwork plan PR 4: its Plans), Smithing (smithing plan PR 4: its Patterns), Leatherwork (leatherwork plan PR 4: its Templates), Tailoring (tailoring plan PR 6: its Designs), Jewellery (jewellery plan PR 4: its Designs too), Glassblowing and Pottery (glass and pottery plan PR 5: their Forms); new ones at the end; `name`; `takes_drafts`: every craft but Cooking and Alchemy). Woodwork, Smithing, Leatherwork, Tailoring, Jewellery, Glassblowing and Pottery have no scrolls: their `RecipeForm` is named "Recipe" and teaches nothing.
- `recipe/form.rs`: `RecipeForm`, `RECIPE_GRAMS`, `new_item`, `dev_recipe`, `Item::recipe`.
- `recipe/book.rs`: `RecipeBook`, `Entry`, `Own`, `Refused`, `Removed`, `MOST_OWN`.
- `recipe/favourites.rs`: `RecipeBook::set_favourite` (`FavouriteRefused::{NotThere, Full}`; at most `MOST_FAVOURITES`, 100, own recipes of each craft, its drafts apart), `tidy` (a loaded book held to the same limits: `storage`).
- `recipe/write.rs`: `RecipeBook::write`, `write_draft`, `fitting_name`, `MOST_NAME_CHARS`. Drafts' tests in `recipe/draft_tests.rs`.

## Public API

- `ItemKind::Recipe` (Other, 1 × 1, counted, no quality, `RECIPE_GRAMS` 20 g) with `ItemForm::Recipe(RecipeForm { craft, dish })`: stacks by craft and dish. `RecipeForm::cooking(dish)`, `name()` ("Recipe for Naan"), `is_known()` (its dish has a recipe), `shape()`. `new_item(form, count, id, made_at)`. `dev_recipe(dish, seed)`: Give Item's, the dish asked for or one rolled.
- `RecipeBook` (`Sheet::book`, saved and sent with the sheet, empty in older saves), latest first: `read(&scroll)` (learns it, `Refused::{NotAScroll, Unknown, Known}`; the caller uses the scroll up on `Ok`), `learn(form, scroll)`, `knows(form)`, `remember(Own)` / `remember_cooking(recipe, name)` (to the front, the same process replaced, own ones of the same craft past `MOST_OWN` (100 each, so formulas never push cooking's out, and a craft's drafts are kept apart from its other own ones) dropped oldest first), `write(formula, name)` (an `Own::Alchemy` remembered; the same formula renamed), `write_draft(craft, draft, name)` (an `Own::Draft`; the same draft renamed), `fitting_name(name)` (trimmed, 1 to `MOST_NAME_CHARS` (40) characters, no control characters), `remove(&entry) -> Option<Removed { scroll }>` (a learnt one read from a scroll gives it back), `set_favourite(&entry, bool)` (the entry as now marked, or `FavouriteRefused`), `listed` (favourites first, then the rest, each latest first: the Recipes tab's order), `iter` (latest first), `len`, `is_empty`. Favourites keep their mark when cooked again and are never dropped past `MOST_OWN`, nor counted towards it; at most `MOST_FAVOURITES` a shelf.
- `Entry::{Learnt { craft, dish, scroll, favourite }, Own(Own)}` (`same`: learnt by craft and dish, own by process, whatever the mark; `favourite()`); `Own::Cooking { recipe: cooking::Recipe, name: cooking::DishName, favourite }`, `Own::Alchemy { formula: alchemy::Formula, name: String, favourite }`, `Own::Draft { craft, draft: craft::Draft, name, favourite }` (`craft`, `same`: a draft by craft and draft, `favourite`); `Entry::craft`. `favourite` is `#[serde(default)]`: older saves load unmarked.

## Depends on

- `cooking` (`Dishes`, `dish_recipe`, `Recipe`, `DishName`), `alchemy` (`Formula`), `craft` (`Draft`), `item` (`Item`, `ItemKind`, `Shape`, `MadeAt`), `item_form`, `id`, `rng` (`Seed`), `serde`.

## Used by

- `sheet` (`Sheet::book`), `item` (`ItemKind::Recipe`'s row), `item_form` (`ItemForm::Recipe`, Give Item); the server (`connections/recipe_book.rs`: reading, removing and favourites; `cook.rs`: own recipes; `quests/prize.rs`: reward scrolls), `shop` (scroll shops, inns and taverns), `protocol` (`RecipeAsk`, `RecipeNews`), the client (`inventory`'s `read.rs`, `item_art`'s `scroll.rs`, `item_popup`'s `recipe.rs`, `cooking`'s reading panel and Recipes tab: `Entry`; `alchemy`'s Codex and Write); the server's `recipe_book.rs` writes formulas (`RecipeAsk::Write`).
