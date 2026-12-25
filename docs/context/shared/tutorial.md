# shared: tutorial

The Way Inn's tutorial, told as quests from Garrick Tailor, the innkeeper (tutorial plan PR 1 of 5; owner's decisions 2026-12-06): a fixed chain, the same for every character, each quest teaching one thing. Nothing is generated (unlike `shared::quest`): the chain is data, its giver a mob by `mob::Occupation` rather than a door, and progress one `TutorialBook` per character, not per planet. The server raises a `Deed` where each thing is confirmed (PR 2); the client words everything from `tutorial.ftl` (PR 3).

## Files

- `crates/shared/src/tutorial.rs`: `mod` lines, re-exports, `TUTORIAL_DISH` (`egg_drop_soup`: a Boiled Egg's recipe asks 10 ml of water, which the Cooking panel can't measure out, adding a 100 ml bottle at a time), `TALK_CELLS` (2: how near, any way, the player must be to talk to the inn's folk; the client walks into it), `TALK_CELLS_ALLOWED` (one more: what the server allows, as they may have walked on).
- `tutorial/quest.rs`: `InnQuest` (the chain's order, `chain`, `next`, `key`, `is_offered`, `is_story`).
- `tutorial/chapter.rs`: `Chapter`, `TutorialStep`, `Handout`; `InnQuest::chapter` (every quest's steps, chest, handout, spell and reward).
- `tutorial/deed.rs`: `Deed`, `Whose`.
- `tutorial/gift.rs`: `Gift`.
- `tutorial/spell.rs`: `given_spell`.
- `tutorial/book.rs`: `TutorialBook`, `TutorialStage`.
- `crates/shared/src/lang/en/tutorial.ftl`: Garrick's, the cook's and the barkeep's words; each quest's reward in words (`inn-quest-<key>-reward`), the Quest Log's heading, giver and return lines (`inn-log-heading`, `inn-giver`, `inn-return`; PR 3).

## Public API

- `InnQuest::{Welcome, Room, Cooking, Ale, GivenSpell, OwnSpell, Hall, Wild}` (serde by place, new ones at the end; `ALL` in order): the note, then "A Room of Your Own", "Something to Eat", "A Drink at the Bar", "A Little Light", "A Spell of Your Own", "Out into the Hall", "Into the Wild". Then `BrokenGates` ("The Broken Gates", endgame; `is_story()`), no part of the chain: never offered, begun by seeing a dark gate, with no steps (so ready at once) and no reward: the server hands it in when the character talks to Garrick. `chain()` leaves it out, `ALL` has it. `chapter()`, `next()`, `key()` (`tutorial.ftl`'s), `is_offered()` (all the chain's but the note).
- `Chapter { quest, giver, steps, chest, handout, spell, reward }`: `steps` one after another (`TutorialStep { deed, count }`); `chest` put into the player's own room's chest when taken (Room: belt, keyring, `Pouch`, 2 `Candles`; one `TookFromChest` a thing); `handout` given by the staff named when talked to (Cooking: the cook's 4 eggs, 5 bottles of water (the recipe asks 410 ml, and bottles go in whole; the inn has no water to face; a test checks both against the recipe) and an Egg Drop Soup recipe scroll, as its recipe asks); `spell` written into the spellbook when taken (GivenSpell: `given_spell()`); `reward` on handing in (Cooking a kitchen knife, Ale a waterskin (the tankard bought is theirs), GivenSpell and OwnSpell a Mana potion each (owner, 2026-12-06), Hall a `HerbPouch`, Wild a Mortar & Pestle; Room none).
- `Deed::{TookFromChest, TalkedTo(Occupation), ReadRecipe(dish), Cooked(dish), Ate(dish), Bought, Drank, Cast(Whose), Designed, ReachedHall, ThroughGate, BackIn, Picked}` (dishes by key), `Whose::{Given, Own}`; `key()` (`inn-step-<key>`), `dish()`.
- `Gift::{Item(ItemKind), Candles(n), KitchenKnife, Waterskin, ManaPotion, Eggs(n), Water(n), Recipe(dish)}` (`Water`: bottles of plain water): described here, made by the server (ids, forms); `kind()`, `count()`, `quality()` (Common).
- `given_spell()`: Light on the caster, effects only, so it works inside the inn.
- `TutorialBook { taken, counts, done }` (serde defaults: old saves load empty): `offered()` (the first not done after the note while none is under way; characters who never read the note are offered Room too), `stage()` (`TutorialStage::{Offered, UnderWay, Ready, Finished}` for Garrick's marker; the server also puts a "?" over every cook or barkeep while the step under way is `TalkedTo` them, or `Bought` for barkeeps), `read_welcome()` (the note done, Room taken), `take`, `step_at`, `deed(&Deed)` (moves the step under way on when it waits for that deed; nothing else), `is_ready`, `turn_in`, `abandon` (offered again from the start), `is_done`.
- `TutorialBook`'s `story` (the story's quest under way, beside `taken`) and `story_given_up`: `begin_story(quest)` (if not done, under way or given up since they last left the inn, which `Deed::ReachedHall` forgets), `is_under_way`, `can_turn_in`; `stage()` is the story's before the chain's, so code after the chain's own step uses `taken` and `step_at`. `turn_in` and `abandon` take either.
- Messages are `protocol::inn_quest` (`QuestAsk::Inn`, `QuestNews::Inn`, `AnyQuest`, `InnAsk`, `InnNews`; `protocol.md`).

## Depends on

- `shared::mob` (`Occupation`), `shared::item` (`ItemKind`, `Quality`), `shared::spell` (`Spell`, `Effect::Light`).

## Used by

- `shared::protocol`'s `inn_quest.rs`; the server's `quests/tutorial/` (PR 2: saves, offers, deeds, rewards, markers); the client (PR 3): `quests` (`InnBook`, `InnMarks`, `InnDots`, the words), `talk`'s `inn/` (the panels), `quest_log`, `tracked_quest`.

## Notes

- One quest of the chain at a time, in order; a step's deed counts only while it is the step under way, so doing things early never counts.
- `TalkedTo` is any staff of that occupation in the player's instance (names differ between instances).
- Rewards and chest contents are Claude's suggestions from the plan, for the owner to change; the lantern and oil left the starting kit in PR 2 (Light replaces them). `Gift::Candles` is made as one Candles item (a furniture piece to place, not a carried light); the server gives Garrick's Mana potion a dose step of 3.
- `inn-welcome-chest` is the line the welcome note gained (PR 2; the note's words are still the client's markup).
