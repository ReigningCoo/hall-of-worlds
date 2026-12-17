# client: talk

Talking at town doors (owner: no one is inside yet, so the door is the person). Clicking a door opens its talk panel from beside it, or walks to the cell in front and opens it on arriving: a panel named for who is behind the door ("Mara Tull, baker"), with the quests they have. A town Inn's or Tavern's panel has a Hirelings tab (companions plan PR 10): who is on its board today, hired with a coin share. A shop's panel opens even when the keeper has no quests, with a Trade button at the bottom that closes it and opens the trade window (`trade`) on the shop (`OpenTrade`). The Way Inn's folk (Garrick Tailor, his cook, barkeeps, waiters, cleaners) are talked to the same way by clicking them (`inn/`, tutorial plan PR 3). Not the markers over doors and Garrick (`quests`), nor the Quest Log.

## Files

- `crates/client/src/talk/mod.rs`: `TalkPlugin`, `AT`, `NEXT_AT`, `COLUMNS`. Unit tests in `tests.rs`.
- `talk/state.rs`: `OpenTalk` (one door's panel: building, document, door, the giver's town and offers, whether they have answered, the quest shown in full, one just handed in with its `Ending`, a refusal, `dirty`), `OpenTalks` (`of`, `by_key`, `is_open`), `key_of(building)` (the panel's key in its ids: `Id::stand_in(building)`), `Keepers` (each shop's `protocol::Keeper` by building: id to trade with, person to name the panel), `Heading`, `beside`, `front_of`.
- `talk/markup.rs`: `TALK`, the panel (`talk#<key>/...`): the Quests page (`list`, `detail` with `title`, `paras`, `steps_head`, `steps`, `reward` and the Accept, Complete, Enter, Decline and Back buttons, `refused`, and `trade_row` with the `trade` button, shown for a shop), and templates `offer` (a quiet button), `hint`, `para`, `step`.
- `talk/open.rs`: `change_of_mind`, `follow_clicked_door`, `open_on_arrival` (each asks with `ask_at_door`: `QuestAsk::Talk` for the town in `quests::DoorMarkers`; a shop's door no longer asks to trade).
- `talk/spawn.rs`: `open_panel` (spawns a door's document if not open, titled with its building's kind until the giver is known), `close_all`.
- `talk/stock.rs`: `read_server` (keepers by building, from `ServerMessage::Keepers`, a new level closing every panel).
- `talk/news.rs`: `read_quest_news`: `QuestNews::Talk` (opens the panel if the giver has anything, or always for a shop (`Keepers`); the first answer shows Quests if something can be taken or handed in, and a lone one in full), `TurnedIn` (the giver's last words), `Refused`, `Changed`.
- `talk/input.rs`: `read_events`: a row of the list, Accept and Complete (each followed by asking `Talk` again), Enter (`QuestAsk::Enter`: the panel closes with the new level), Decline and Back, and Trade (the panel closes and `OpenTrade` asks for the keeper, as the trade window's dropdown does).
- `talk/quests_page.rs`: `show_pages` (when dirty or the quest book changes: the title "Name, occupation" from the first offer's giver, else the shop's keeper, the Trade row for a shop, the refusal, then the list or a detail, then `hirelings_page`), `Ids`, `story_of`.
- `talk/hiring.rs` (companions plan PR 10): `Hiring` on each `OpenTalk` (the board told, `Tab` Quests or Hirelings, the one chosen, the share offered, what was said or refused), `told` (a board at a door with no quests opens on Hirelings), `event` (the tabs, a row, the share, Back, Hire: `QuestAsk::Hire` then `Talk` again).
- `talk/hirelings.rs`: `hear` (`QuestNews::Hirelings` opening the panel, `Hired` saying "Brin joins you" by `OwnCompanions`, `HireRefused` in `companion.ftl`'s words).
- `talk/hirelings_page.rs`: `show_hirelings`: the tab bar only with a board, the page by tab, a row each (name and job, people, quality, wage) or one in full (titled the same) (line, attributes, gear, share, wage, Hire, Back).
- `talk/detail.rs`: `Detail`, `detail_of` (on offer: story, steps from its asks, return, reward, Accept / Decline, and the player's "I've already dealt with it" (`talk-dealt-with`) when its boss is dead, or "I've already found it" (`talk-found`) when its item was picked up; taken: steps with counts and "(done)", Complete once ready, and while under way with a cellar of the giver's own (not a hidden way down, gone into from the world map) the Enter button with its words (`talk-enter-cellar`, "Enter Cellar"; accepting one goes straight in, owner); handed in: the ending and reward).
- `talk/words.rs`: `giver_title` and `occupation_id` (`quests`', shared with `trade`: `occupation-<kind>` from `talk.ftl`, none for houses), `hint_text`, `heard_text` ("I heard you helped Mara Tull, the baker", first of an offer's paragraphs), `refusal`; `plain` and `or_partly` are `quests`' (shared with the Quest Log).
- `talk/close.rs`: `close_on_escape`, `close_when_left`.
- `talk/inn/mod.rs`: `add` (its systems, registered by `TalkPlugin`). The inn's folk's panels, the same `TALK` markup keyed by the mob's id (`talk#<mob>/...`).
- `talk/inn/state.rs`: `InnTalk` (mob, occupation, document, `opened_at`: the player's cell, Garrick's `offer`, `ended`, `refused`, `sold`, `dirty`), `InnTalks`, `RoomsHad` (the own rooms had, from `InnNews::Rooms`), `Asking` (`Pending`: the mob walked up to, whether reached, the `InnAsk`s to send then), `near_folk` (within `shared::tutorial::TALK_CELLS` cells any way, as the server checks), `APPROACH` (1.5 cells).
- `talk/inn/open.rs`: `FolkClicked` (the debug API's click), `ask_folk` (asks at once within reach, else `player::Approach` and the asks a frame after `Approached`), `follow_click` (a click or tap on a `common::Occupied` token: `InnAsk::Talk`), `on_approached`, `ask_when_near`.
- `talk/inn/fab.rs` (FAB menu plan PR 2): `offer_talk` (Talk on `FabCategory::Talks`, out of reach beyond `near_folk`), `take_chosen` (`ask_folk` with `InnAsk::Talk`, walking up first).
- `talk/inn/news.rs`: `read_inn_news` (`InnNews::Talk` opens the panel titled with the mob's `common::HoverName`, "Garrick Tailor, innkeeper"; `TurnedIn` shows Garrick's last words; `Refused`; `Changed` and `Book` rewrite; `Rooms` kept in `RoomsHad`, a new one making its sellers say so; `RoomRefused` on Garrick's and the barkeeps' panels).
- `talk/inn/show.rs`: `show_inn_pages`: Garrick's quest on offer (his offer, the steps, the reward, Accept / Decline), under way (his under-way words, steps with counts, Complete once ready), handed in (his done words, the reward, Back), or `inn-quest-finished`; the cook's and barkeep's words for the quest under way (`inn-cook-cooking`, `inn-barkeep-ale`) or a greeting, the barkeep with Trade; anyone else `inn-staff-hello`.
- Rooms (companions plan PR 6): Garrick's and the barkeeps' panels (`shared::inn::sells_rooms`) list the own rooms not had yet under `inn-rooms-head`, a button each numbered by its tier (`room.<tier>`, `show.rs`' `for_sale`: "Room 2: 50 silver" by `common::coins_words`), a press buying it (`InnAsk::BuyRoom`, walking up first); `inn-room-bought` once bought.
- `talk/inn/input.rs`: `read_inn_events`: Accept and Complete (each with `Talk` again, through `ask_folk`, so walking back up to Garrick if he has wandered off), Back, Decline (closes it), Trade (closes it, `OpenTrade` with the mob; selling is tutorial PR 4).
- `talk/inn/close.rs`: `close_inn_on_escape` (before the doors'), `close_inn_when_left` (the close button, the player walking `STAYS_CELLS` (4) from where it opened unless walking back up to them, the mob gone from sight, off the map).
- `talk/inn/debug_api.rs`: `client.inn_folk` (`debug-api.md`).
- `crates/client/src/talk/door_fab.rs` (FAB menu plan PR 3): a building's door (`FabPart::Building`) marked `Trades` when its keeper sells (`Keepers`); Talk (as a click on the door, `DoorClicked`) and Trade (`ClientMessage::OpenTrade` beside the door, else walking to its front first, `TradeHeading`, sent on `Arrived`).

## Public API

- `TalkPlugin`.

## Depends on

- `common` (`CurrentDungeon`, `GameView`, `MapPosition`, `PointerSystems`, `Wording`; for the inn `Occupied`, `Other`, `SpotPosition`, `HoverName`, `ClickMode`), `view3d` (`ClickedToken`, `View3dSystems`), `quests`' inn words (`InnBook`, `inn_title`, `inn_said`, `inn_step_text`, `inn_step_lines`, `inn_reward_line`), `player` (`Approach`, `Approached`), `quests` (`DoorMarkers`, `QuestBook`, and its words: `or_partly`, `plain`, `step_lines`, `reward_line`), `inventory` (`Carried`), `connection` (`ToServer`, `FromServer`), `dungeon_map` (`DoorClicked`), `player` (`Player`, `Arrived`, `TakeStep`, `Walking`, `TravelTo`, `PlayerSystems`), `dom`, `widgets`, `shared::protocol` (`QuestAsk`, `QuestNews`, `Offer`, `OfferState`, `Hint`, `QuestRefusal`, `Keeper`, `ClientMessage::OpenTrade`), `shared::story` (wording), `shared::lang`, `shared::shop`, `shared::item`.

## Used by

- Nothing.

## Notes

- One panel per building on the level (never two for the same door), keyed by the building as a stand-in id, as houses have no keeper. Two side by side can both be open; a second click raises it.
- A panel only opens on an answer worth showing: a giver's `Talk` with offers, or any shop's (a shop with no quests shows only its Trade button, without "I've nothing for you just now"). A house with nothing to offer opens nothing, as walking to its door always did. T and the trade window's own button open trading directly. The server checks `DOOR_REACH` itself, and answers `Talk` only beside the door (a trade opens within `trade::REACH`, 5 cells).
- The town asked about is `quests::DoorMarkers::town`, which the server sends on arriving in any town (site or wilderness cutout).
- Text is written from the `Story` the server sends (`shared::story`), in `common::Wording`'s language; hints and refusals from `shared/src/lang/en/talk.ftl`, in the giver's words, never numbers. Alignment-hidden quests never reach the client.
- Rows of the list are one per offer in order, so a press on row `n` is offer `n`; locked offers are hint lines ("!" and what the giver says), not buttons.
- Accept and Complete are followed by `Talk` again, so the list (and the quest now under way) are as the server has them. A turned-in quest's detail needs its log entry (`quests::QuestBook`), which `Changed` brings before `TurnedIn`.
- A shop's stock, buying and selling are the trade window's (`trade`), opened from the panel's Trade button.
- Esc closes the panel opened last, ahead of the system menu. The close button (`UiValue::Closed` by `talk#<key>/panel`), walking out of reach, a new level and leaving the map also close panels. `close_when_left` forgets panels whose entity doesn't exist, so it runs before `read_server`.
- A tap arrives as a click and a press, so all of this works by touch (a tap on one of the inn's folk too: they are `common::Clickable`, set by `entities` with `Occupied`).
- Garrick wanders: his panel stays while the player stays near where it opened and he is in sight, and Accept or Complete walks back into his reach first, as the server ignores them from further away.
