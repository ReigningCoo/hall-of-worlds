# client: tutorial

Garrick Tailor's notes, shown when the server says one is wanted (`ServerMessage::Tutorial`). The server decides when; the client words and shows them (`tutorial.ftl`). The Way Inn's innkeeper has come up to the player in their room:

- `WayInn`, on a new character's first arrival: who he is (and that he could swear he knows them), what the inn is, that the room is theirs, that its door opens onto the Hall of Worlds, how to come back, and that he has left things in the chest at the foot of their bed. Closing it takes his first quest, "A Room of Your Own", for them (`quests::tutorial`).
- `FirstDeath`, `SecondDeath`, `LaterDeath`, as they wake after each of their first three deaths (endgame 5 of 9): the same speech again, sooner caught each time.

Closing one tells the server which was read (`ClientMessage::TutorialRead`), and he walks out. The quests after the first are Garrick's own, talked to by clicking him (`talk`'s `inn/`), in the Quest Log's "The Way Inn" section (`quest_log`) and under the minimap (`tracked_quest`); what the client knows of them is `quests::InnBook`.

## Files

- `crates/client/src/tutorial/mod.rs`: `TutorialPlugin`; `NOTES` (the markup: one `dialog`, `tutorial/note`, with room for `MOST_LINES` paragraphs), `words` (each note's paragraphs and button, as ids of `tutorial.ftl`), `spawn_notes` (Startup, on `dom::top_strip()`), `Waiting` (the note asked for, and the one shown), `hear_notes`, `show_notes` (fills it in and shows it once `common::LoadingStep` is `Ready` and the player is out of bed, no `common::Abed`), `close_notes` (the button, or a press outside).

## Public API

- `TutorialPlugin`.

## Depends on

- `common` (`Abed`, `LoadingStep`, `Wording`), `connection` (`FromServer`, `ToServer`), `dom` (`Template`, `Dom`, `UiEvent`, `document`, `top_strip`), `shared::protocol` (`Tutorial`), `shared::lang`.

## Used by

- Nothing.

## Notes

- Not a notice (`notices`): a note stays until the player closes it.
