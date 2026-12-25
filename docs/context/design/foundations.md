# Foundations

The rules everything else is built on: who is trusted, which code goes where, how the same seed always gives the same world, and what a client knows of a map. Read this before touching game rules, generation, randomness or networking. See also: [server](server.md) (networking, accounts, saves), [worlds](worlds.md) (how a planet is made), [places](places.md) (the site generators), [movement and senses](movement-senses.md), [project](../project.md) (build and tooling).

## Don't trust the user

The game is client and server, like an MMO. The **server is authoritative** (owner): it owns the real game state and checks every command against the same rules and data the client uses. The **client is for the player's experience**: drawing, input, sound, interface, and *predicting* results so that the game feels quick. When they disagree, the server wins and the client corrects itself.

- Clients send **intents** ("move to here", "use item 3"), never results ("I am now at 10,4", "I have 500 gold").
- The server checks each intent (is the way clear, is it near enough, does the character own the item, have they the energy for it), does it, and tells whoever should know.
- The client may run the same check to predict the result, but treats it only as a guess.
- Every message is checked, including the developer tools', whatever menu it came from. The client is told its own role only to show the right menus.
- Anything a client can fake must never earn it something. A client can look slower than it is, for example, so a slow connection gives no advantage.

Movement shows the pattern. The client sends steps on the world map and short moves on levels, and shows them at once. Both sides use the same shared movement rules, and the server checks each move from where it has the player. Actions cost energy, which builds up at 20 action ticks a second, so moves that arrive early wait on the server until they can be afforded, at most 64 of them. The server says where it has the player, and a refused move is put right. Each move carries a count of map changes, so one sent just before taking the stairs can't land on the next level.

**Cheating.** The game is open source, so by default nothing tries to stop a changed client from reading what it has been sent (the loaded margin, remembered maps). The server stays authoritative over every rule all the same.

## The crates

| Crate | Runs on | Holds |
| ----- | ------- | ----- |
| `crates/shared` | Client and server, native and wasm | Game rules, world generation, randomness, validation, the messages. No rendering, windows, sound or input |
| `crates/client` | Native, browser, phones | A Bevy app: drawing, input, interface, sound. Uses `shared` to predict |
| `crates/server` | Native only, never wasm | A Bevy app with no window: runs the `shared` rules for real, networking, saving |

(`web_delta` and `xtask` are tooling: see [project](../project.md).)

- **Rust and Bevy**, because one codebase gives native apps on every desktop system and a browser build, and Bevy's plugins and entity model suit a modular, large simulated world.
- **`shared` is plain Rust with no Bevy.** If systems ever need sharing, it may depend on Bevy's non-rendering parts only (such as `bevy_ecs`), which keeps the server lean.
- **Client and server build for Windows, macOS and Linux**; the client also for the browser, Android and iOS. The server never builds for the browser, because it uses the file system and threads, so the web client contains no server code and only connects to a server.
- **One plugin per client feature module**, meeting only through deliberately public types, so that one area can be worked on without loading the others. The module rules are in `CLAUDE.md`.
- **Messages** are encoded with `serde` and `postcard`: compact, with a documented and stable format, and working in wasm. Not `bincode`, whose development stopped.

**Single player is a real server.** Native and phone clients run the server inside the program, on its own thread as a separate Bevy app. The two talk only through a `Link`, a pair of channels carrying the same encoded bytes the network would. They share no components or resources, even in one process: otherwise single player would work while multiplayer broke. It is also what lets a player open their single-player game to others.

**Server data and client data never overlap** (owner). They are in separate folders even when the server is embedded, neither reads or writes the other's, and the client learns anything server-side only through messages.

## Shared or client-only?

Ask: **can this affect game state the server must validate?**

- **Yes: `shared`.** Terrain, walkability, what grows and can be picked, settlements, anything that blocks movement or sight, anything affecting combat, crafting or loot.
- **No, purely visual: may be client-only.** Particles, animation, decorative grass, shading.
- **Grey area:** cheap, deterministic, pure-data generation may live in `shared` anyway if it reads better beside related generation code. Say which choice was made in the module's context file.

What looks visual may not be. Fog thins sight and muffles noise, and creatures hear sounds, so those rules are shared, while drawing and playing them is the client's. When a visual effect gains a rule, the rule moves to `shared` and the drawing follows it. Light works the same way: the shared cell light is the rule, and what the client draws is only for looks.

What only the server may know stays there even when the code is shared: quests, traps and who lives in a site are made by shared code that only the server runs for the real world.

## Determinism

Client and server must work out the same world from the same seed, on every platform and in every build. Required for all `shared` code:

1. **No unseeded randomness.** Never system randomness, the time, or Bevy's own random sources. All of it comes from `shared::rng`.
2. **Only named, portable algorithms.** Never a library's "default" one, whose output may change between versions: not `rand`'s `StdRng` or `thread_rng`, not the standard library's `DefaultHasher`.
3. **Randomness by position in an endless world.** What is at a place comes from hashing (seed, purpose, coordinates), never from drawing the next number of a shared sequence, so it doesn't depend on what was made first or where players have been.
4. **Whole numbers for authoritative state.** World map positions are grid points. Positions on levels are whole units, 240 to a cell. Quantities such as weight, value and condition are whole numbers too. Floats are fine for drawing.
5. **Careful floats in generation.** `+ - * /`, `sqrt` and `floor` are the same everywhere. `sin`, `cos`, `exp`, `powf` and `ln` may not be: avoid them or use the `libm` crate. Turn noise into whole numbers or kinds (such as terrain) as early as possible.
6. **No dependence on iteration order.** Never let a result depend on the order of a `HashMap` or `HashSet`: use a `BTreeMap`, or sort first.
7. **Golden tests.** `shared` has tests holding exact generated values for fixed seeds. A change they catch is either a bug or a deliberate, versioned change, never a side effect.

**The random generator** is our own small SplitMix64 (owner), so there is no dependency to change under us. It hashes a place into a value and also gives sequences. Always derive a new seed for a new purpose, by name, so that changing how one thing is made never shifts another. If a sequence ever needs better statistical quality, `rand_pcg` can be added, as its output is documented as reproducible.

**Noise** is `fastnoise-lite` (owner): OpenSimplex2 with 64-bit coordinates, deterministic because inside it only uses `sqrt` and `floor`. It has cellular noise, layering and warping built in, and versions in shader languages. It stops at three dimensions, so the weather, which needs a fourth for time, has a small noise of its own.

**Adding to a generator without disturbing it.** Extras such as furniture, windows, pens and mobs are placed after the shapes, each from its own derived seed. They change nothing already made, so no version goes up and existing places simply gain them. Prefer this to drawing from a generator's own sequence.

**Randomness in play** is the server's. An outcome the client needs to predict (such as a drunk's stumbles) is hashed from things both sides know: the character, the map and the move's number.

## Seeds and world identity

Everything about a world comes from one world seed, kept on the server. Other seeds are derived from it one way, by hashing, so they can't be worked back.

- The **terrain seed** is sent to clients. Terrain, climate, rivers, tides, weather, suns, moons and World Gates come from it, so each client makes them itself, and all see the same sky with no messages.
- **Pois, sites and what is in them** (mobs, quests, traps) come from secret seeds, with the world's own secret in them (below). A client only knows what it has been sent, and is never told a poi's map seed.
- The **world id** is public: a version 5 UUID of the seed, so the same seed is the same land on any server, and players can share worlds they enjoy (owner).

**Hidden places are placed with the server's own secret** (owner). Each new world gets a random secret of its own, saved with it, beside its seed. The seed of its pois, and so its roads, rosters, quests and everything in its places, comes from both by a one-way hash, so the same seed hides them differently on every server. What clients are sent, or see the results of, from a poi's seed (a quest's wording, a hireling's looks, a shop's stock) is cut off from it the same way. The secret never goes in a message, a log, an error or a debug answer.

A world from before there were secrets has none, and never gets one, as every place in it would move. A world that is never saved has none either. A world with a secret is saved in a newer format, so that an older server refuses it rather than losing the secret.

**The seed itself is private by protocol, not by cryptography.** The Hall's planets are numbered by their seeds (every seed under 2^29), and a gate's runes say which planet it leads to (owner: seeds are public there). What must hold is that our client is never sent a planet's secret seeds and never works them out, and that no rule relies on a planet's seed being unknowable.

**Ids.** The server is the only maker of ids for things it issues (items, mobs, characters, accounts): version 6 UUIDs, whose machine part is random, so they say nothing about the host. An account reached through a login provider has a version 5 UUID of its login key instead (see [server](server.md)). Other players are seen by their character's id, so it is the same after they reconnect. Rooms and buildings keep small numbers, because both sides generate them, and a site's id is its place.

## Generator versions

Every map generator (the world map, the wilderness, each kind of site) has its own version, a plain number that counts up. The programs' own versions are separate.

- **Bump it only when the output changes in a way that matters**, not for looks.
- **What is already made keeps its version.** A site records the version it was first made with, one for all its levels, as they must agree about their stairs. Only sites made afterwards use the new generator.
- **Old versions stay runnable while saves use them**, because a level is generated again from its seed and version on each visit rather than stored whole. A cave or town first made by an older generator is still made that way.
- **A site whose version can't run any more is made anew**, rather than refusing players entry. So is one that staff make the server forget (Forget Map (Server) in the debug menu).
- **Characters remember which version they knew.** If a site has changed since, their memory of it is dropped. Anyone inside is put out at its entrance to go in again, except whoever asked for the forgetting, who arrives on the new map.
- **Roads** are worked out once by the server and kept with the version that made them. Another version works them out again.
- **The world map** is endless and made by the client too, so the server tells the client its version, and a client with a different one won't join. Older versions of it are not kept runnable: worlds from version 5 on carry on with the current one, as the changes since only turned some pois into oases and moved World Gates. A change to the land itself would need the old version kept, or a wipe.
- **`FORGET_BEFORE`** is a development tool for starting clean. Every site version includes it, so raising it makes servers forget all sites and characters' knowledge from before, and lets the code for older versions go.

The model of a poi on the world map always shows the current generator, so it can differ from an older site behind it until that site is forgotten.

## A map is a base plus changes

**Persistence comes first** (owner). The world is big and has no starting area to farm, so it is persistent rather than reset for loot. Every map is a **generated base** plus the **changes** made in play, laid over it each time it is generated: doors opened or broken, trees felled, plants picked, things lying on the ground, chests' insides.

Only what the generator spawned ever comes back in a reset. **A reset never undoes what players did** (owner), and never takes what they left. The wilderness's mobs reset by block, once nobody has been near for an hour (first guess). A quest's own dungeon resets for its character (see [quests](quests.md)).

Since a server runs several worlds at once, every map is addressed with its world: the world map, or a level of a site.

## What the client knows of a map

The client never generates anything secret. It learns maps from the server's messages and remembers them.

**The server pushes; the client doesn't ask for map data.** The server already knows where everyone is, so it checks each move and sends whatever that makes visible, plus a margin. There is no "I already have this" list.

**What is sent is what the player would see, not the truth.** A secret door arrives as a wall until it is found. Items hide what hasn't been found out about them. Room numbers never leave the server, except for a town's buildings, as towns arrive whole.

**Three states for each cell of a level, all on the client:**

- **Loaded:** sent, but not necessarily seen. The server sends everything visible from any cell within 3 steps of the player, so the client can work out sight itself with the shared rules and keep up while moving. That includes the walls that stop sight and the cells beside them, which decide a wall's shape. Loaded cells the player hasn't seen are never drawn.
- **Visible:** in sight now. The client works it out from loaded cells; the server works it out too, and its answer counts.
- **Seen:** remembered, and drawn in sepia. Remembered floor can be clicked to travel back to. Memory can be out of date until seen again, so a journey stops where the server refuses a move.

**Levels** are sent as what the level is (kind, size, which floor, where you arrive), then cells in 8 × 8 chunks with one bit a cell saying which are included. Each chunk is a delta the client merges into what it has. Doors, furniture and plants come with their cells.

**The world map** is sent as a message for each 64-point chunk, within 300 points each way plus one chunk more: not its terrain, which the client makes, but its poi if this character knows of it. Towns are known to everyone. The rest are hidden until found (see [worlds](worlds.md)), unless the host makes all of them known.

**Creatures, items on the ground and other players** are separate: sent while they can be seen, and never part of a cell chunk.

**Knowledge is kept on the server, for each character:** which cells of each level they have seen, and which chunks and pois of each world. That is what makes playing on another machine work, since entering a level first sends what the character remembers of it. What has been loaded but not seen belongs only to the connection.

**The protocol has one number**, raised whenever any message changes, so that mismatched clients and servers refuse each other rather than misread. Tests send messages through their encoding and back.

## Reference for new areas

RogueBasin's [articles](https://www.roguebasin.com/index.php?title=Articles) are the owner's starting point for roguelike development (map generation, field of view, pathfinding, AI). Check them when starting a new area. The site generators follow its BSP dungeon, cellular automata cave and random walk cave articles.

## Decided, not built

- **Sites resetting.** A site's mobs come back once nobody has been in it for a while. When each level was last visited is already saved, but only the wilderness and quest dungeons reset so far. The wait is an hour with nobody there (owner), as in the wilderness.
- **Digging and breaking walls.** Changed cells are already saved over the generated level and survive resets, but only a developer tool changes any.
- **Chunk versions.** Each chunk of a map would count its changes, so that changed cells are sent again when they come back into view.
- **More on world map chunks:** changes to their terrain, and what lies between a place and each player, such as its attitude to them. They carry only the poi and its name.
- **A client cache** in the client's own folder, by world id and generator version: only the generated base, kept apart from a server's changes and from what each character has seen, which the server still decides. Perhaps shared by the players on one computer.
- **A stricter server**, as the host's choice and off by default (perhaps on for a Steam release): a smaller loaded margin, never sending unseen cells, checks on how a client behaves.
- **The preload distance (3 steps) as a server setting**, perhaps growing with a connection's latency or along a journey's route.
- **Golden tests run under wasm** as well as natively, and a check that a changed golden value comes with a version bump.

## Where to look

- Randomness and worlds: [rng](../shared/rng.md), [world](../shared/world.md), [surface](../shared/surface.md), [hall](../shared/hall.md)
- Messages: [protocol](../shared/protocol.md); prediction: [client connection](../client/connection.md); movement: [clearance](../shared/clearance.md), [movement](../shared/movement.md), [energy](../shared/energy.md)
- Levels and generator versions: [site](../shared/site.md), [dungeon](../shared/dungeon.md), [wilderness](../shared/wilderness.md); what each side keeps: [server](../server/server.md), [client site](../client/site.md)
- Snapshots of a place, for testing: [saved_area](../shared/saved_area.md)
- Performance ideas tried and left: [optimisations](../optimisations.md)
