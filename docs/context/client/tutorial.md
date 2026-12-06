# client: tutorial

Notes for new players, shown when the server says one is wanted (`ServerMessage::Tutorial`). The server decides when (it knows who is new); the client words and shows them. For now one: The Way Inn's, on a new character's first arrival there (The Way Inn plan PR 6), in the words of Garrick Tailor, the innkeeper, who has come up to them in their room (inn folk plan PR 4): who he is, what the inn is, that the room is theirs, that its door opens onto the Hall of Worlds, how to come back (off the walkway's edge halfway between two gates, or a click there), and that he has left things in the chest at the foot of their bed (`tutorial.ftl`'s `inn-welcome-chest`; tutorial plan PR 2). Closing it tells the server (`ClientMessage::TutorialRead`), which takes his first quest, "A Room of Your Own", for them (`quests::tutorial`), and he walks out. The quests after it are Garrick's own, talked to by clicking him (`talk`'s `inn/`), in the Quest Log's "The Way Inn" section (`quest_log`) and under the minimap (`tracked_quest`); what the client knows of them is `quests::InnBook` (tutorial plan PR 3).

## Files

- `crates/client/src/tutorial/mod.rs`: `TutorialPlugin`; `NOTES` (the markup: a `dialog` per note, `tutorial/way_inn` titled "Garrick Tailor", its words and a Thank you button), `spawn_notes` (Startup, on `dom::top_strip()`), `hear_notes` (keeps the note asked for in `Waiting`), `show_notes` (shows it once `common::LoadingStep` is `Ready`, so it never opens behind the loading screen), `close_notes` (the button, or a press outside; sends `ClientMessage::TutorialRead`).

## Public API

- `TutorialPlugin`.

## Depends on

- `common` (`LoadingStep`), `connection` (`FromServer`, `ToServer`), `dom` (`Template`, `Dom`, `UiEvent`, `document`, `top_strip`), `shared::protocol` (`Tutorial`).

## Used by

- Nothing.

## Notes

- Not a notice (`notices`): a note stays until the player closes it.
- The words are English in the markup, as other dialogs' are, not from `shared::lang` yet.
