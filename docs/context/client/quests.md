# client: quests

What the client knows of quests, all from the server (`shared::protocol::QuestNews`): the character's quests on this planet, the markers over the doors of the town they are in, and the planets with quests for the Hall's gates. It draws the "!" and "?" (and the grey "?" for a quest under way) over givers' doors, the Hall's gates and world map pois; the maps draw their own from `QuestPois`, the talk panel is `talk`'s and the Quest Log `quest_log`'s; both write quests' words through `words.rs`. Plan: `quests.md`.

## Files

- `crates/client/src/quests/mod.rs`: `QuestsPlugin` (`Update`: `read_server`, `find_quest_pois`, `find_tracked_dots`; `signs`' own `PostUpdate` placing; `OnTopMaterial`'s plugin). Tests in `tests.rs`.
- `quests/book.rs`: `QuestBook` (entries, `dailies`, `tracked`, `ahead`, `escorting`, `at_gates`; `followed`), `BossMarks`, `FindMarks`, `done_steps`, `DoorMarkers`, `GateQuests`, `QuestPlanets`.
- `quests/read.rs`: `read_server` (`QuestNews::Inn`: `Book` and `Changed` into `InnBook`, `Markers` into `InnMarks`, `Dots` into `InnDots`, `WayBack` into `InnWayBack`; `Tracked(Some)` clears `InnBook::tracked`, as the server does unsaid; `Log` replaces the book with its dailies and tracked quest, `Changed` one entry, `Tracked`, `Markers` the doors, `Planets` the gates (those with quests `taken`) and `QuestPlanets`; `Dots` into `LevelDots`; `Bosses` into `BossMarks`, `Finds` into `FindMarks`, `Ahead` into the book; `Escort` into `common::EscortGait` and the book's `escorting` and `at_gates`; `Welcome` forgets all).
- `quests/look.rs`: `MarkLook` (`of(Marker)`, `of_boss(BossSign)` (a red "!", `common::QUEST_RED`, or the quest's "!"), `of_state(kind, QuestState)` for the log, `new(kind, ready)`, `glyph`, `class` (its badge's `span.mark-<colour>`), `colour`, `rgb`): yellow normal, blue daily, orange artifact, grey locked "!" or under way "?" (owner); the colours are `common`'s `QUEST_*`.
- `quests/words.rs`: `or_partly`, `plain`, `occupation_id`, `giver_title` ("Mara Tull, baker"; also `trade`'s name for a shop's keeper), `step_lines` (each step with "(done)"), `reward_line`: for `talk`, `quest_log` and `trade`.
- `quests/dots.rs`: `LevelDots` (the server's `QuestNews::Dots`), `TrackedDots` and `find_tracked_dots` (the followed quest's colour and dots: on the world map each open step's poi or town (a step in a quest's own dungeon: its giver's town), the World Gate someone escorted waits by, or the giver's town to hand in (`world_places`), pois placed by `KnownPois`; on a level the server's cells; in The Way Inn `InnDots` when there are any, yellow, whichever quest is followed; else the gate in `InnWayBack` while the story's quest is the one followed), `OpenQuestLog`.
- `quests/poi_marks.rs`: `QuestPois`, `find_quest_pois` and `marks_of` (each open step's poi or town gets "!" (a quest dungeon's step, the giver's town), a ready quest's giver's town "?", which wins, and the town of a giver whose boss the character has killed or item found (`ahead`) "!" in its kind's colour; the wilds round a town have no poi). Someone being seen home marks their giver's town (`QuestBook::escorting`), and one left behind by a World Gate that gate (`QuestBook::at_gates`, `gates_of`).
- `quests/step_places.rs`: `step_places`: where each open step of a quest is on the world map (`StepPlace`: a poi, or a World Gate someone escorted waits by), for `poi_marks` and `dots` alike, so the markers and the followed quest's dots agree.
- `quests/inn.rs`: `InnBook` (Garrick's quests taken or done by `InnQuest`, `tracked`: which one is chosen to be followed; `under_way`, `followed`), `InnMarks` (the server's markers over the inn's folk by mob id; `wants`: any but the grey "?"), `InnDots` (the cells of the inn's level the maps point to), `InnWayBack` (the gate back towards the inn), `inn_done_steps`, `followed_quest` (the quest under the minimap: Garrick's while followed, else the town quest followed, else Garrick's under way). Tests in `inn_tests.rs`.
- `quests/inn_words.rs`: `inn_title`, `inn_said` (offer, under-way, done), `inn_told` (all the paragraphs of what he tells: `-under-way`, `-under-way-2`...), `inn_reward_line`, `inn_step_text` (counts and the dish's name), `inn_step_lines`, `inn_objective`: from `tutorial.ftl`, for `talk`, `quest_log` and `tracked_quest`.
- `quests/way_to_inn.rs`: `Whereabouts` (Planet, Hall, Inn), `way_to_garrick`: what is left to do to reach him from there, in words.
- `quests/anchors.rs`: where each marker goes in the view: `door_anchors` (each door with a marker, over the middle of the door on its thin wall's outside face, `DOOR_OUT` from the cell's middle as `dungeon_map` draws doors, `OVER_DOOR` cells over the ground: just over the top of the door and its frame, from `dungeon_map::DOOR_TOP`), `Tokens` (the tokens markers may be over), `gate_anchors` (each Hall gate in the stretch whose planet, `GatePlace::address().world().id()`, has quests: "?" if one is ready, else "!", yellow), `poi_anchors` (each poi token shown with a mark), `boss_anchors` (each token with a `BossMarks` sign, by `common::Other`'s id, `OVER_CREATURE` cells over its feet scaled by its kind's size), `find_anchors` (the player's own quest item lying in sight, `OVER_FIND` cells over the ground where it lies), `inn_anchors` (each of the inn's folk in sight with an `InnMarks` marker: Garrick's "!", grey "?" or "?", and a "?" over the cook or barkeeps while a tutorial step waits on them, placed as `boss_anchors`').
- `quests/signs.rs`: `show_marks`: each marker a 3D sign in the scene (owner, 2026-11-28; it was a UI node, which trailed the camera a frame), its foot on its anchor, turned as the camera is so it always faces it, `SIZE` tall in the world (it grows and shrinks with zoom) but never under `MIN_PIXELS` (12) logical pixels on screen; one entity per marker kept while what it marks and how it looks stay the same; meshes cached by `MarkLook`. It runs in `PostUpdate` after `TransformSystems::Propagate` (and before `CheckVisibility`) and writes its `GlobalTransform` itself from the camera's final one for the frame, so it never lags behind the camera. It also tells `common::DoorSigns` where the doors' signs are.
- `quests/sign_mesh.rs`: `sign_mesh(MarkLook)`: the "!" (a tapering bar and a dot) or "?" (an arc, a stem and a dot) as a flat mesh one unit tall in vertex colours, over a black copy grown all round (its ring, the owner's black outlines), the ring's triangles first.
- `quests/on_top.rs`: `OnTopMaterial` (`StandardMaterial` unlit, blended, with an extension whose depth test always passes and writes no depth; sorted last of the see-through things), so signs show over walls, roofs and hills; works on WebGL 2 (no shader of its own).

## Public API

- `QuestsPlugin`.
- `QuestBook` (resource: `entries` by `QuestId`, the log's; `dailies`; `tracked`, the one chosen; `followed()`, that one while under way, else the newest taken: PR 6's), `done_steps(&LogEntry)`.
- `QuestPlanets` (resource: every planet with quest history, as last told, for the Quest Log).
- `or_partly`, `plain`, `step_lines`, `reward_line`: quests' words.
- `DoorMarkers` (resource: `town` last told and `markers` by building): `talk` asks the giver of this town.
- `GateQuests` (resource: planets with quests by `WorldId`, and whether one is ready).
- `QuestPois` (resource: `MarkLook` by poi chunk): `minimap` draws them.
- `BossMarks` (resource: the sign over each quest boss in sight, by mob id, from `QuestNews::Bosses`), `FindMarks` (resource: the sign over the player's own quest item in sight, from `QuestNews::Finds`).
- `MarkLook`: how a marker looks, for anything drawing one.
- `LevelDots` (resource: the server's dot cells by quest, for the level the player is on), `TrackedDots` (resource: `rgb` and `places` of the followed quest's dots, world map points on the world map, else cells): `minimap` draws them.
- `InnBook`, `InnMarks`, `InnDots`, `InnWayBack` (resources), `Whereabouts`, `way_to_garrick`, `inn_told`, `followed_quest`, `inn_title`, `inn_said`, `inn_reward_line`, `inn_step_text`, `inn_step_lines`, `inn_objective`: The Way Inn's tutorial (tutorial plan PR 3).
- `OpenQuestLog(AnyQuest)` (message): asks the Quest Log to open on a quest (`tracked_quest` sends it, `quest_log` reads it).

## Depends on

- `common` (`CurrentDungeon`, `CurrentWorld`, `DrawnGround`, `HallBend` (markers placed by cell, over doors, gates and finds, are moved by it; those over tokens follow them), `EscortGait`, `GameView`, `Portal`, `QUEST_*` colours), `connection` (`FromServer`), `dungeon_map` (`CELL_SIZE`, `DOOR_TOP`, `pub(crate)`), `view3d` (`ViewCamera`, `TokenView`, `TOKEN_DIAMETER`), `shared::protocol`, `shared::quest`, `shared::hall`.

## Used by

- `talk` (`DoorMarkers`, `QuestBook`, `InnBook`, the words), `quest_log` (`QuestBook`, `InnBook`, `followed_quest`, `OpenQuestLog`, `QuestPlanets`, `MarkLook`, `done_steps`, the words), `minimap` (`QuestPois`, `MarkLook`, `TrackedDots`, `InnMarks`), `tracked_quest` (`QuestBook`, `InnBook`, `followed_quest`, `MarkLook`, `done_steps`, `or_partly`, `OpenQuestLog`, the inn words), `trade` (`giver_title`).

## Notes

- Door markers are the town's the player is in: the server sends them on coming to a town, and none on leaving it (`quests/follow.rs`'s `arrive`), as buildings are numbered the same in every town and the wilderness shows others' doors. They are drawn only over buildings of the level shown.
- A door shows the server's one marker per giver (owner: coloured "?", grey "?", "!", grey "!", first found).
- The server sends `Planets` on coming into the Hall (and when the Quest Log asks), from every planet's saved book (`Progress::ready`), so other planets' "?" needs no quest made again.
- Alignment-hidden quests never reach the client: no grey "!", no hint.
