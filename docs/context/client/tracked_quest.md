# client: tracked_quest

The tracked quest under the minimap (owner): the quest followed (`quests::followed_quest`: Garrick's tutorial quest while tracked, else the town quest followed on this planet (`QuestBook::followed`: the one chosen with the Quest Log's Track, else the newest taken), else Garrick's under way), in a dark box like the map's hover box. Its giver's marker and its name, a line for each objective that can be done now (steps not done whose earlier steps are) with its count, and "Return to ..." with a "?" in the quest's colour once only handing in is left. A click or tap on it opens the Quest Log on that quest. The dots on the maps are `minimap`'s (from `quests::TrackedDots`). Plan: `quests.md`.

## Files

- `crates/client/src/tracked_quest/mod.rs`: `TrackedQuestPlugin` (`Startup`: `spawn_box`; `Update`: `bind_box` then `show_tracked`). Tests in `tests.rs`.
- `tracked_quest/markup.rs`: `TRACKED` (`tracked/box`, top right, `span class="tip"` round `tracked/lines`; templates `head_<colour>` (a `mark` badge and the `name`), `line`, `return_<colour>` (`to` and the `ready` badge), one per colour as writing takes its class's colour only when made), `spawn_box`, `bind_box` (an observer on the box: a `dom::Click` anywhere in it sends `quests::OpenQuestLog`).
- `tracked_quest/lines.rs`: `objectives`, `return_line`.
- `tracked_quest/show.rs`: `show_tracked` (a town quest by `write_out`, Garrick's by `write_out_inn`: his step to do now with its count, "Return to Garrick Tailor at The Way Inn" with "?" once ready, or for the story's quest the next thing to do to reach him (`way_to_garrick`); written again when the quest followed, its progress, the words, the view or `minimap::MinimapArea` change; placed `GAP` under the minimap's picture and as wide; hidden while connecting, with no quest followed, or while the full map is open).

## Public API

- `TrackedQuestPlugin`.

## Depends on

- `common` (`GameView`, `Wording`), `quests` (`QuestBook`, `InnBook`, `followed_quest`, `inn_objective`, `inn_title`, `MarkLook`, `done_steps`, `or_partly`, `OpenQuestLog`), `minimap` (`MinimapArea`), `dom` (`Dom`, `Click`, `document`, `top_strip`), `widgets` (`UiId`), `shared::protocol`, `shared::lang`.

## Used by

- Nothing.

## Notes

- `TRACKED` has no `<form>` round it: each piece names its own `form="tracked"`. The box is placed by `top` and `right`, so a form round it would have no height, and the pointer's search (`dom::Hit`) never looks inside something the pointer is off: no click or tap would reach the box. A test keeps it so.
- "Return to ..." shows only once every step is done (Claude's choice: it is the next objective then; the Quest Log lists it always).
- Its words are the Quest Log's: the story's title, `step_text` with counts, `return_text`.
