# Hall of Worlds: guide for Claude

**Hall of Worlds** is a multiplayer roguelike with an infinite, procedurally generated world, written in Rust with the Bevy engine. Client/server: the client builds natively (Windows/macOS/Linux) and to WebAssembly (browser); the server builds natively only. Setup, domains and the licence are in `README.md`.

## Core rules (always apply)

- **Don't trust the user.** The server is authoritative and validates every command against the same rules/data as the client. Clients send intents, never results. The client only predicts.
- **Determinism.** Anything both sides compute (world generation, validation) lives in shared code, uses only the project's seeded, position-hashed RNG, integer game state, and no platform-dependent float functions.
- **Never leak a player's email address.** It is the only personal information an account has, used only for logging in. The server never stores it (only a key made from it with the login secret) and never logs it; it goes only to its own player's client, which keeps it in its own data and shows it only at the startup menu and while making a character, never in game. Never put it in logs, saves, messages to anyone else, `Debug` output, debug API answers or error texts. Logs name accounts and characters by their ids.
- Full details, including how to decide shared vs. client-only code: `docs/context/design/foundations.md`. Read it before touching game rules, generation, randomness or networking.

The project owner is new to Rust: explain Rust concepts briefly when they come up, and prefer clear code over clever code.

## Tech stack

Rust stable (pinned in `rust-toolchain.toml`), Bevy 0.20, Trunk for the web build, WebSockets between client and server, postcard for messages. Details: `docs/context/project.md`.

Crates: `crates/shared` (plain Rust, no Bevy: rules and generation), `crates/client` (Bevy app: the library `client`, started by the binary `hall-of-worlds`, the browser build, the Android app in `mobile/android/` and the iOS app in `mobile/ios/`; native builds embed the server for single player), `crates/server` (native only, binary `hall-of-worlds-server`: the networked server, also serving the web client), `crates/web_delta` (native only: delta downloads of the web client, for the server and xtask), `xtask` (helper commands).

## How to load context (read this first)

**Do not read the whole codebase**, or every file below. For a task:

1. Read `docs/context/design/index.md` (a page), then only the design files your task touches. They say how the game works now, why, and what is decided but not built. "(owner)" marks the owner's decisions: don't change those without asking.
2. Read the context files of the modules you will change (the lists below).
3. Open only the source files those point to.

### Design files (`docs/context/design/`)

| File | Read it before touching |
| --- | --- |
| `foundations.md` | Game rules, generation, randomness, networking, or where code belongs (shared or client) |
| `server.md` | Connections, accounts, logins, roles, saves, settings, single player |
| `worlds.md` | The surface, climate, sky, weather, rivers, roads, World Gates, the Hall |
| `places.md` | Sites and their generators, doors, furniture, traps |
| `way-inn.md` | The Way Inn, its folk, own rooms, the tutorial |
| `movement-senses.md` | Positions, moves, energy, routes, sight, light as a rule, noise, scent, search |
| `characters.md` | Kinds, attributes, skills, abilities, Health and Mana, difficulty, alignment |
| `mobs.md` | Mobs' behaviour and brains, hives, livestock, butchery |
| `combat.md` | Blows, shots, armour's protection, shields, poison, bleeding |
| `magic.md` | Spells, the spellbook, scrolls, mobs' magic |
| `items.md` | Inventories, quality, sets, clothes and armour, durability, value, trading |
| `food-gathering.md` | Plants, fungi, trees, cooking, recipes, drinks |
| `crafting.md` | Alchemy and every craft |
| `quests.md` | Quests and their stories |
| `social.md` | Chat, groups, companions |
| `interface.md` | Panels, input, touch, menus, maps, settings |
| `looks-sound.md` | Models, animation, light, shadows, music, sound effects |

### Other files in `docs/context/`

- `project.md`: layout, building, checks, CI, releases, the browser's limits.
- `decisions.md`: smaller decisions made since the design files were last brought up to date. Check it with the design file.
- `endgame.md`: the plan for the endgame, being built.
- `creature-models.md`: the finished plan for birds, reptiles, fish, insects and the like.
- `postgres-migration.md`: a plan not built.
- `client/models-howto.md`: how creature models are made, and how to take before and after sheets of them. Read before changing one.
- `ui-design.md`: how each interface piece should look and behave. Read before building interface.
- `wiki-style.md`: the checklist for players' pages. Read before writing one in `docs/`.
- `debug-api.md`: calls into a running client or server, and adding one.
- `optimisations.md`: measured optimisations not adopted.
- `research-<topic>.md`: research behind the game's data (weapons, armour, food, animals, music and more).

### Modules

A module's source is `crates/<crate>/src/<module>.rs`, a folder of that name, or both, and its context file is `docs/context/<crate>/<module>.md`. Exceptions are noted.

**`shared`: the world**

- `rng`: seeds, position hashing, random sequences
- `world`: world settings from the seed, tides
- `celestial`: suns and moons, their light and pull
- `surface`: terrain height by generator
- `climate`: temperature, moisture, biomes
- `river`: rivers running downhill
- `road`: roads between towns
- `vegetation`: tree cover and low growth
- `weather`: cloud, rain, lightning, cloud base, fog, snow
- `fog`: fog density per cell, thinning sight and muffling noise
- `world_gate`: the 8 World Gates on every planet
- `hall`: the Hall of Worlds, its gates and rune codes
- `dark_gate`: which gate of a planet is dark, and its recovery once relit
- `rune`: the runes a character knows, and the 8-rune key beyond the Hall
- `inscription`: reading written runes, what they last in, tools and times, their words
- `astrolabe`: choosing on the Astrolabe: planets, gates and runes
- `poi`: world map chunks and their pois
- `place_name`: towns', castles' and camps' names
- `wilderness`: the land between pois, in blocks
- `relief`: the ground's height within a level
- `map_mark`: players' own marks on the map

**`shared`: places and what stands in them**

- `site`: sites and their generators (buildings, caves, towns, farms, huts, oases, camps)
- `dungeon`: cells, walls, rooms, lines of sight, light
- `inn`: The Way Inn's layout, furniture, seats, rooms by tier
- `saved_area`: hand-editable snapshots of places as RON
- `door`: doors' states, quality and styles
- `trap`: devices, triggers, safeties, puzzles, placing
- `furniture`: tables, seats, clutter, and furniture holding things
- `furnishings`: how castles and towers are furnished
- `decor`: wall hangings, chandeliers, rugs, fixed lights
- `chest`: chests and wardrobes
- `board_game`: chess and Hnefatafl boards, only drawn
- `bar`: bar counters
- `cask_rack`, `bottle_rack`: racks for casks and bottles
- `cellar`: casks found in castles' and towers' cellars
- `fireplace`, `campfire`: fires that are lit and fed
- `crafting_bench`: every craft's bench and its tools

**`shared`: creatures and moving about**

- `creature` (with `wear.rs` and `sheet.rs`): kinds, attributes, what is worn where
- `body`: bodies' measurements, for models and clothes
- `gender`: gender and its attribute bonus
- `alignment`: hidden good and evil
- `mob`: who lives on a level, memory, scent
- `behaviour`: each race's drives, bands, hives
- `grimoire`: mobs' spells
- `alertness`: Unaware, Alert, Aware
- `livestock`: kept and hunted animals, ages, carcasses
- `butchery`: parts taken from bodies
- `farmyard`: milk, eggs, honey
- `clearance` (with `spot.rs`): positions, circles, the rule for a move
- `movement`: steps, terrain and their costs
- `pathfinding`: routes and distance maps
- `flight`, `swim`: flying and swimming mobs
- `facing`: headings and the cone of sight
- `floor_sight`: seeing a building's other floors
- `noise`: loudness and hearing
- `sound`: sounds heard but not seen, and who listens
- `search`: finding hidden pois and secret doors

**`shared`: characters and fighting**

- `skill`: the skill tree, practice, rust
- `ability`: abilities and the action bar
- `requirement`: what items ask of their user
- `difficulty`: Easy to Ironman
- `energy`: time for actions
- `vitals`: Health and Mana
- `bonus`: bonuses from items and timed effects
- `combat`: weapons, blows, reach, harm, criticals, blocking
- `protection`: what armour takes off a blow
- `hit_location`: where on a body a blow lands
- `coating`: poison on weapons
- `blood`: blood on the ground
- `breath`: dragons' breath, its cone and what shelters from it
- `spell`: designed spells
- `spell_scroll`: scrolls and scribing
- `magic`: Heal's numbers

**`shared`: items**

- `item` (with `id.rs`, `item_form.rs` and `material.rs`; all in `item.md`): kinds, forms, materials, grid inventories
- `item_set`: sets and their bonuses
- `item_text`: items written into text
- `durability`: condition, wear, decay, repair
- `value`: what things are worth
- `trade`: rates, trades, the receive box
- `shop`: shops' stock
- `ground`: how full a bag on the ground looks
- `blade`, `blunt`, `ranged`: weapons of each sort
- `shield`, `sheath`: shields; weapons' holders
- `armour`, `footwear`, `underclothes`, `clothing`: what is worn
- `lantern`: oil and light

**`shared`: food, plants and drink**

- `herb`, `fruit`, `vegetable`, `fungus`: each kind's table, plants on levels, picking, eating
- `produce`: which of them a place's shops and mobs have
- `tree`, `woodcutting`: trees and regrowing; felling and kindling
- `cooking`: ingredients, the rules of cooking, dishes' names
- `food`: dishes and intermediates as items
- `recipe`: recipe scrolls and the recipe book
- `flour`, `yeast`: items with their own clocks and rules
- `potion`: bottles, liquids and effects
- `cask`, `vessel`, `pour`: holding and pouring liquids
- `juice`: pressing, juice and cordial
- `fermentation`, `ferment`: the rules; casks going by them
- `alcohol`: units, stages, stumbles

**`shared`: crafts**

- `craft`: the sums, work pieces and drafts every craft uses
- `alchemy`: the apparatus and their steps
- `brewing`: herbs' effects combined, drinking potions
- `stock`: ingots, cloth, leather, planks and other materials
- `woodwork`, `smithing`, `tailoring`, `leatherwork`, `jewellery`, `glassblowing`, `pottery`: each craft's rules
- `tanning`: hides into leather
- `part`: smiths' parts for other crafts
- `glass`, `clay`, `fibre`, `dyestuff`, `dye`: goods those crafts use
- `ware`: what plain made things are made of

**`shared`: quests, people and messages**

- `quest`: quests from a town's seed
- `story`: quests' stories
- `lang`: words in the player's language
- `tutorial`: Garrick's quests at the inn
- `chat`, `group`: chat lines and commands; groups
- `companion`: pets, hirelings, escorts
- `pet`, `tack`: pets sold in towns; what pets wear
- `name`: characters' names
- `role`: account roles and permissions
- `protocol`: every message between client and server
- `debug_report`: the string for bug reports

**`server`**

- `docs/context/server/server.md` covers the whole crate: networking, accounts, saves, sites, entities, quests
- `arena`: the headless arena that trains mobs' brains

**`web_delta`**: delta downloads of the web client

**`client`: running and connecting**

- `common`: types shared between client modules, preferences, key bindings
- `connection`: joining, reconnecting, messages
- `login`, `character_select`, `character_create`: the screens before playing
- `system_menu`: the startup and Esc menu, Settings, Credits
- `loading_screen`, `app_icon`, `fonts`: loading, the icon, the font
- `phone`, `touch`: phones and tablets; fingers
- `dev_tools`: environment variables for starting anywhere and taking screenshots
- `debug_menu`, `debug_info`: the debug menu; the bug report panel

**`client`: maps and the world drawn**

- `view3d`: the camera, tokens, creature models on the maps
- `world_map`, `surface_style`: the world map; its colours
- `dungeon_map`: levels, in sites and the wilderness
- `radiance`: light in sites
- `lightning`, `starfield`, `inn_glints`: flashes; stars; glints on the marble
- `hall_view`: the Hall's gates
- `astrolabe`: the Astrolabe in the inn's foyer
- `planet_view`: the turning globe
- `plants`: plants and trees as models
- `minimap`, `map_marks`: the minimap and full map; marks on it
- `site`: entering, stairs, leaving
- `item_art`: item pictures and creatures' models
- `animation`: poses and gaits
- `entities`: mobs and other players, health bars, names

**`client`: playing**

- `player`: walking and travel
- `step_pad`: the movement pad
- `target`, `hover`, `fab_menu`: targeting; naming what is pointed at; the menu of choices
- `abilities`: the action bar and the Abilities and Grimoire pages
- `vitals`, `effect_bar`, `progress`: the Health and Mana circle; timed effects; progress bars
- `damage_numbers`, `sneak_eye`, `sound_marks`, `notices`: feedback on screen
- `ground`, `butcher`, `lantern`, `traps`, `place_furniture`: bags; bodies; the lantern; traps; putting furniture down
- `sound`, `music`, `sfx`: volumes; tunes; sound effects

**`client`: panels**

- `dom`: the markup every screen is written in
- `widgets`: the toolkit under it
- `ui`: status and click mode text
- `inventory`, `character`, `skills_page`: the Character panel and its tabs
- `item_popup`, `spell_popup`, `item_text`: popups; items in text
- `craft_panel`: what the crafting panels share
- `alchemy`, `cooking`, `woodwork`, `smithing`, `leatherwork`, `tailoring`, `jewellery`, `glassblowing`, `pottery`, `repair`, `spell_design`: a panel each
- `crafting_bench`: benches and their tools' panel
- `talk`, `quests`, `quest_log`, `tracked_quest`, `tutorial`: givers' doors; markers and words; the log; the followed quest; notes for new players
- `trade`, `chat`, `group`, `companions`: a panel each
- `accounts_panel`: staff's Accounts panel

If a task touches a module not listed here, it doesn't exist yet: create it (see "Adding a module").

## Module rules

- **Client:** every feature is a folder `crates/client/src/<module>/` whose `mod.rs` exposes one Bevy `Plugin` (`<Name>Plugin`), registered in `crates/client/src/lib.rs` (the client as a library, which `main.rs`, the browser build and the Android and iOS apps all start), which contains no game logic.
- **Shared:** plain Rust modules (`crates/shared/src/<module>.rs`, or a folder when it grows) with no Bevy dependency so far. Anything the server will need to agree on goes here (see `docs/context/design/foundations.md`).
- A module may use `common` freely. It should not reach into another feature module's internals. Cross-module communication goes through types the owning module deliberately makes `pub` (components, resources, messages/events), and each context file lists them under "Public API".
- If two modules need the same type, move it to `common` rather than having them depend on each other.
- Keep modules small enough that their context file stays short. Split a module (e.g. `world/terrain`, `world/render`) when it grows past what one context file can summarise.

## File size (owner's rule)

Small files, each about one thing, are easier to understand and to find things in, for the owner and for Claude alike.

- **One idea per file:** a type and its `impl`, one Bevy system with its small helpers, one generator step, one message handler. Name the file after it.
- **Aim for under about 100 lines; 300 is the limit**, not counting tests. `cargo xtask lint` (and so the pre-commit hook) enforces the limit.
- **Tests go in their own file:** `#[cfg(test)] mod tests;` in `foo.rs` (or `foo/mod.rs`) is read from `foo/tests.rs`. Every module's tests are kept this way, so context files don't list them. A second test module in the same place is named `<what>_tests.rs`, which the size check also leaves out.
- **`mod.rs` holds** the `mod` lines, the plugin and `pub use` re-exports, so other modules' paths don't change when a module is split into files.
- **Widen privacy only as far as a split needs** (`pub(super)`, `pub(crate)`), never to `pub` for convenience: the module's public API stays what its context file lists.
- **Files over the limit** are listed in `xtask/large-files.txt` and may only shrink. One with a `# reason` (such as a long data table) is large on purpose; one without is waiting to be split. After a change shrinks listed files, run `cargo xtask sizes` to lower or remove their entries. Never add an entry, or a reason, without the owner's agreement: split the file instead.

## Keeping context files up to date (required)

Whenever a change affects a module, update its `docs/context/<crate>/<module>.md` **in the same commit / branch / PR** as the code. Update it when you change:

- the module's files (added, removed, renamed),
- its public API (anything `pub` other modules use),
- which modules it depends on, or which depend on it,
- a non-obvious behaviour, gotcha or invariant.

Context files are summaries, not documentation: a few lines per item, enough to decide which file to open. Don't paste code into them. Also update the module lists above and `docs/context/project.md` when modules or tooling change.

## Recording decisions (required)

Includes what the owner decides in conversation. In the same PR as the change:

- **A major decision** (a new system, or a rule that changes how one works) edits the file in `docs/context/design/`: say what is true now, not how it changed. Mark the owner's decisions "(owner)". Something decided but not built goes in that file's last list and in `design/index.md`'s table, and moves out of both once built.
- **Anything smaller** gets a short entry in `docs/context/decisions.md`.
- **A plan for work in several PRs** may have a file of its own in `docs/context/` while it is being built. Its last PR folds what is still true into the design files and deletes it.

## User documentation

`docs/` (except `docs/context/`) is the players' and server hosts' site, https://hallofworlds.wiki, in Markdown, published by Jekyll when it reaches `master`. Keep it plain and free of screenshots and fine detail while the game is changing quickly; item pictures made by `cargo xtask wiki --pictures` are the exception. Pages made from the game's data (a page per herb, per fruit and nut, per vegetable, pulse and grain, per mushroom, fungus and lichen, and per weapon family and named weapon) are written by `cargo xtask wiki`, never by hand, and a test fails when they fall behind.

Update these **in the same PR** as the change:

| When this changes | Update |
| ------------------------------------------------------------- | ------------------------------------------------- |
| A server environment variable (added, removed, default, meaning), or a native client's connection variable | `docs/environment-variables.md`, checked by a test for server variables |
| A debug menu entry (added, removed, renamed, what it does, whether it needs the server) | `docs/debug-menu.md`, checked by a test for names |
| How a server is run or secured, its ports, the Docker image | `docs/hosting/` (the page and `docker-compose.yml`) |
| When the game pauses, or who may pause it | `docs/client.md`, `docs/controls.md`, `docs/hosting/index.md` |
| Where saves or other files are kept | `docs/saves.md` |
| Third-party art or fonts | `docs/credits.md` |
| Kinds of armour, their names, styles, materials or rough weights | `docs/armour/` |
| Kinds of footwear, their names, shapes, materials or rough weights | `docs/footwear.md` |
| Kinds of underclothes, their names, shapes, materials or rough weights | `docs/underclothing.md` |
| Kinds of clothes (Middle layer), their names, shapes, materials or rough weights | `docs/clothing.md` |
| Kinds of jewellery (rings, necklaces), their names, shapes, metals, gems or rough weights | `docs/jewellery.md` |
| Kinds of shields, their names, sizes, makes, materials or rough weights, and how they are held | `docs/shields/index.md` (its families' and designs' pages are written by `cargo xtask wiki`) |

Every page keeps to the checklist in `docs/context/wiki-style.md`.

Everything else (the introduction, installation, the client's description, controls) is updated by hand when the owner asks, or when a change would make a page plainly wrong. Never put the owner's own server addresses in these pages.

## Before a branch is merged

When the owner says a branch is ready to merge (or asks for a PR):

1. Run `cargo xtask test`; it must pass (CI only runs `cargo check --release` for now, so this local run is the real test).
2. Check every context file the branch touched still matches the code.
3. Check its decisions are recorded (see "Recording decisions"), and that no design file it touches still says the old thing.

## Before a release

When the owner asks for a release (Nightly builds aren't one), first bring the design files up to date, in a PR of its own:

1. Work each entry of `docs/context/decisions.md` into its design file, then remove it from the log. Where entries disagree, the newest wins; check anything doubtful against the code.
2. Do the same with any plan file in `docs/context/` whose PRs are all built, and delete it.
3. Check `design/index.md` still matches: its paragraphs and its "Decided, not built" table.
4. **Ask the owner before dropping anything** that is neither in a design file nor in a module's context file, listing what and why.

## Adding a module

1. Client: create `crates/client/src/<module>/mod.rs` with a `<Name>Plugin` and register it in `lib.rs`. Shared: add `crates/shared/src/<module>.rs` and `pub mod` it in `lib.rs`.
2. Copy `docs/context/_template.md` to `docs/context/<crate>/<module>.md` and fill it in.
3. Add a line to the module lists above.

## Commands

- Native: `cargo run` · Server: `cargo run -p server` (with `HOW_WEB=dist` after `trunk build`, it serves the web client too, on https://localhost:24691/web/ with a self-signed certificate, and also on http://localhost:24690/web/ with `HOW_BEHIND_PROXY=true`) · Web: `trunk serve` (http://localhost:3000/web/; it has no game server: use the server's port to play) · Format: `cargo fmt`
- Debug API: build with `--features debug-api` (debug builds only; releases refuse it) and start with `HOW_DEBUG_API=true`, then `cargo xtask api <method> [key=value ...]` (`--server` for the embedded server); `rpc.discover` lists the methods. It reads and sets widgets by id (`client.ui.list`, `client.ui.set`, `client.ui.press`: prefer these), and can also click, drag, tap, scroll, press keys and type (`client.click`, `client.key`, ...), for testing the interface. See `docs/context/debug-api.md`.
- Textures: `cargo xtask textures` downloads the Poly Haven textures listed in `xtask/textures.ron` (cached in cargo's target folder), makes `crates/client/assets/textures/` from them and writes their authors into the credits.
- Creature shapes: `cargo xtask shapes` prints rings along the trunk, limb thicknesses and rings along the head measured from the MakeHuman meshes in `spare_assets/makehuman/` (the person upright, the beasts on four legs), for copying into `shared::body` (`body/measured.rs`, `measured_heads.rs`, `measured_person.rs`, which `cargo xtask test` checks still matches; `docs/context/client/models-howto.md`).
- Release package: `cargo xtask package` (native client + server + `assets/` in `package/` in cargo's target folder; native releases must always include the assets).
- **Test: `cargo xtask test`**: formatting check, clippy with warnings as errors for native (with and without the debug API) and for wasm (type-check only), then `cargo test --workspace` with the debug API (skipping a crate's test binary when it, apart from what every link changes, and the files its tests read are unchanged since it passed, or when only comments or layout changed; `cargo xtask test --all` runs them all, as it always does when `CI` is set), then the file size check (see "File size"), then a check that no program or library left out of the tests (`test = false`, `doctest = false`) has a test, then the WebGL 2 check (uniforms a multiple of 16 bytes, `Srgb` render targets, no storage buffers or compute in shaders: things the web build quits on while native works), then a check that every icon in `xtask/icons.txt` is drawn (`cargo xtask icons` draws them from `spare_assets/game-icons/`), then a check that the measured creature shapes still match their source files, then a check that no `tmp.` debug API methods are left. Run it before finishing any change. CI no longer runs it (too much work per PR): CI runs only `cargo check --release` on Linux for ready-for-review PRs and `master`, so it must pass locally before merging.
- **Lint: `cargo xtask lint`**: the same without the tests, the creature shapes and the `tmp.` check. `cargo xtask sizes` lowers the entries in `xtask/large-files.txt` after files shrink. The pre-commit hook in `.githooks/` runs it (turn on once per clone with `cargo xtask hooks`). It checks the files on disk, not only what's staged. Fix what it reports rather than skipping it with `--no-verify`.

## Development workflow

- Docker isn't installed on the owner's machine, and the Docker workflow only builds the image after merging to `master` (or when run by hand on a branch): take extra care with `Dockerfile` changes.
- **Two Dockerfiles make the same image:** `Dockerfile` builds everything inside Docker (for building it yourself), and `Dockerfile.github` copies in what `.github/workflows/docker.yml` compiled on the runner. Any change to one must check whether the other needs it: the part after their `Same in` marker line must stay identical (`cargo xtask lint` checks it), and build steps (Trunk's version, build and compress commands) live in `Dockerfile` and the workflow, and usually in `build.yml` too.
- **Develop and test on the native (Windows) build.** Trust Bevy to produce an equivalent web build: `cargo xtask test` type-checks wasm, and the owner tests in the browser occasionally. Don't make browser testing or web performance a task until the owner asks (later in development).
- **Leave the latest build for the owner** after finishing a change: run `cargo xtask latest`, and start nothing. It builds the client with the debug API and copies it, with the assets, into `latest/` in cargo's target folder as `hall-of-worlds-latest`, with `play.cmd` to start it (debug API on port 15712, away from development copies'), for the owner to start when they choose. If the owner's copy is running, the copy fails: leave it and tell the owner a newer build is waiting.
- **Development copies:** every game Claude starts sets `HOW_DEBUG_TITLE=Dev:` in the same command, so its window reads "Dev: Hall of Worlds" and opens behind other windows without taking the keyboard (`HOW_DEBUG_BACKGROUND=false` opens it in front; `HOW_DEBUG_WINDOW=maximised` and `full-screen` come to the front too, so avoid those). `<target>/debug/hall-of-worlds.exe` is the build (`<target>` is cargo's target folder: `target/` unless a cargo setting moves it, as `cargo metadata` reports). Before rebuilding, close any still running (`taskkill //IM hall-of-worlds.exe //F`, which leaves the owner's `hall-of-worlds-latest.exe` alone): Windows locks the running executable and the build fails with "Access is denied".
- **Checking visuals:** run the native build with `dev_tools` environment variables to set the start position/state and save a screenshot (any of them skips the startup menu and character creation; `HOW_DEBUG_SKIP_MENU=false` and `HOW_DEBUG_SKIP_CREATION=false` keep them), then read the image (see `docs/context/client/dev_tools.md`); with `HOW_DEBUG_TITLE=Dev:` as above. With the debug API, one running copy can take many: `cargo xtask api client.screenshot path=target/shots/a.png` (see `docs/context/debug-api.md`). Add debug API methods (`tmp.` ones are fine on a branch) when they would make a task easier to check. Always set `HOW_DATA` to a scratch folder in the same command (shell variables don't carry between commands), or the run saves over the owner's character.
- Bevy compiles slowly the first time (15+ min clean); incremental builds take seconds. Run long builds in the background.

## Conventions

- Bevy version is pinned in `Cargo.toml` (currently 0.20). Bevy changes its API between versions: check the compiler errors and docs.rs for the pinned version rather than assuming older APIs.
- Client and shared code must compile for `wasm32-unknown-unknown` as well as native: no threads, blocking file IO or native-only crates without a `#[cfg(target_arch = "wasm32")]` alternative. Server code is native-only and may use them.
- Dependencies must be open source under an OSI-approved licence; MIT (or MIT/Apache-2.0 dual) preferred. When suggesting a library, give the licence and the reason, and offer alternatives where sensible: the owner cares about results, not specific libraries.
- Environment variables: all start `HOW_`; ones only for debugging and development start `HOW_DEBUG_` (those a real deployment can ignore). No `HOW_CLIENT_` / `HOW_SERVER_` prefixes: the native client embeds the server, so the split would not hold. Logging uses the usual `LOG_LEVEL` (and `RUST_LOG` for per-crate filters), so put noisy lines at `debug` or `trace` rather than behind a flag. Other well-known names keep their usual spelling too, without `HOW_`: the Docker image's `PUID` and `PGID`. Every secret (`HOW_..._SECRET`) can also be given as a file, `<name>_FILE`, which wins if both are set: the server reads them with `environment::secret`.
- Boolean options: read them with `server::option_on`. Off by default, `1`, `on`, `true` or `yes` turn them on; on by default, `0`, `off`, `no` or `false` turn them off; any case. Documentation and examples always use `true` / `false`.
- Git: the owner uses branches and PRs on GitHub (`ReigningCoo/hall-of-worlds`, default branch `master`). Don't push or open PRs unless asked.
