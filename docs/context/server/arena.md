# server: arena

The headless arena and trainer for mobs' brains (mob combat abilities plan PR 10): scenes of mobs against scripted player bots run by the server's own rules with no window, fast; each bout scored for how enjoyable the tested mobs were to meet (not how fit); brains trained by evolution; replays written as text for watching what emerges. Not part of a running server: only the binary `hall-of-worlds-arena` (`src/bin/arena.rs`, started by `cargo xtask arena`) calls it. It never saves (`ServerPlugin`'s `data: None`).

## Files

- `src/arena.rs`: the module list; `run` (from `args.rs`) is its only public item, `BotView` (`view.rs`) the one the crate's `connections` fills in.
- `args.rs`: the command line: `list`, `play <scene or category> [seed= bouts= net= colony= boss= kind= count= skill= out=]`, `train <category> [generations= population= bouts= seed= threads= out=]`; `boss=<tier>` makes the first tested mob of each scene a boss; `kind=` and `count=` change its first group; `skill=` sets the bots' skill (40, Defence 10 less); `out` defaults to `target/arena` (xtask passes `arena/` in cargo's target folder).
- `server.rs`: `Server`, a headless `App` (`MinimalPlugins` + `ServerPlugin` with dev tools and guests) ticked by hand through `clock::TickHold`, one action tick an `update`; bots join as playing clients over in-process `Link`s and speak only `ClientMessage`s.
- `scenario.rs`: the scenes (`scenario/predators.rs`, Bestiary plan PR 7: a lion pride on a deer herd, a tiger and a bear each against a rusher, a leopard against an archer, and a dragon against a group of four; `Scenario`, `Group`: kind, count, must or mustn't cast, tested, a placed band (`band`: bandits, Bestiary plan PR 3), and for hives `HiveGroup`: breed, caste, out on the field; `Layout`: lines, a nest, a walk past the nest): herds and wolves, packs, warbands against a rusher, an archer, a caster and a group of all three, bandits with a hedge mage against a rusher and the group (`bandits-and-rusher`, `bandits-and-group`), casters; `fair` scenes are scored for challenge. `scenario/hives.rs` (PR 14): a small colony of each breed (black, red) against a rusher, an archer (smaller colonies against one bot, as a whole one beats it at once) and the group, and a walker passing a worker out on the field (`black-and-walker`, `red-and-walker`), where the breeds differ.
- `brain.rs`: `Brain` (Prey, Predator, Warband, Caster, Hive) and `with(genome)`: `Brains` with that category's net (and for hives the colony net) and hand-written scores for the rest.
- `sides.rs`: `set_out`: a server per bout, bots joined, a Farm level searched (seeds 1 to 40) for an open field of at least 16 × 16 (`field.rs`), bots armed (`kit.rs`), the level's mobs cleared and the scene's put on it in a band, unfriendly to the bots (`entities::add_arena_mob`, one hive's members with their caste and breed), the brains set (`entities::use_brains`). Tested mobs' ids are searched for one that casts or doesn't, as the group asks.
- `nest.rs`: where everyone stands by layout: lines at the west and east edges; a nest's queen on the east edge with her members round her; for a walk past, a group out 4 cells from the west edge and the walkers' road two cells further, north to south, never within 6 of the queen.
- `field.rs`: `Field`, the largest open square on a level, and where the `n`th of each side stands.
- `kit.rs`: each bot style's kit: an arming sword, a longbow and 36 arrows, or a sword and the grimoire's first Harm spell; skills at 40%.
- `bot.rs`: `Style` (Rusher, Archer, Caster, Watcher: god mode, never fights; Walker: unarmed, walks to `walk_to` without stopping, seen by mobs) and `Bot::decide`: the nearest mob, archers and casters stepping back from within 2 and shooting or casting within 8 (an archer closing in once its 36 arrows are spent), rushers closing and striking.
- `frame.rs`: `Frame`, every mob (`entities::arena_view::MobView`) and bot (`view.rs`' `BotView`, filled in by `connections`) at a tick.
- `bout.rs`: `run_bout`: tick by tick, bots deciding from the last frame, until `outcome.rs`'s `ended` (bots won, also once a hive's queen is dead; mobs won, mobs got away beyond 24 cells, out of time at 90 s, 30 s for a walk past; with only a watcher just when every tested mob is dead or out of time, as a hunt may move away from it).
- `measure.rs`, `tally.rs`: a bout's frames added up for its tested mobs (`Tally`): fighting with someone near, getting away when hurt, distance to kin, changes of mind and flip-flops, holding off unhurt, stuck stretches (a target and nothing changing for 5 s, counted from when it had one), ticks per intention, kills, the bots' worst harm.
- `nature.rs`: how true to the race's drives (`shared::behaviour`): engagement against aggression, fleeing when hurt against courage, spread against cohesion.
- `fitness.rs`: `Score` out of 1000: nature 35%, challenge 40% (fair: bots win after 10 to 60 s losing 20% to 80% of their health; otherwise prey alive or kills made), readable 25% (more than two changes of mind a mob every 10 s, and flip-flops, cost), less penalties for holding off unhurt (not prey or hives), being stuck and one intention over 85% of the time.
- `breed.rs` (PR 14): hives' nature is `breed_truth` (with a bot within 6 cells, soldiers fight, workers and scouts only in red, the queen only within 2; in a walk past, nobody of black fights and red's do), and a walk past's challenge `passed` (black never Defending, red Defending with members going at the walker).
- `trial.rs`: `try_brain`: every scene of a category from the same seeds, the average total, less 200 for a scene played identically every bout.
- `genome.rs`: random nets (±200) of any `Shape`, mutation (one weight in 20 by up to ±150, kept within ±2000), crossover by whole hidden units and outputs; `genome/pair.rs`: `Genome`, the mobs' net and for hives the colony net beside it, evolved together.
- `train.rs`: evolution: a population tried on new seeds each generation on several threads, the best two kept, the rest children of 3-way tournament winners; the hand-written scores' fitness logged first as the baseline.
- `outputs.rs`: the log (printed and `log.txt`), the best net as `<category>.ron` (and a hive's `colony.ron`; `BrainFile`s ready to copy over `entities/brain/data/`), replays and `summary.txt`.
- `replay.rs`: a bout as text: the events (changes of mind, deaths, bots falling) and the field drawn every half second (mobs as letters, capitals tested; bots as digits) with each one's health and intention.

## Public API

- `run(args)`: the command line, for the binary only.
- `BotView` (crate only): a bot at a tick, which `connections`' `Client::arena_view` fills in.

## Depends on

- `entities::arena_view` (`entities/populations/arena_view.rs`): `MobView` (with a hive member's caste and colony goal), `mob_views`, `clear_mobs`, `add_arena_mob`, `use_brains`, and re-exported `Brains`, `Net`, `BrainFile`, `Intention`, the net's sizes (the arena's brains go in through `Populations`' seventh field, which `run_mobs` thinks with instead of the built-in ones).
- `connections` (`connections/connections_impl/arena_view.rs`): `Client::arena_view`, `Client::arm`, `Connections::arena_clients`, `add_playing`.
- `clock::TickHold`, `ServerPlugin`.
- `shared`: behaviour drives, grimoire, blades, ranged weapons, skills.

## Notes

- Intentions nothing acts on yet (Circle, KeepRange, BackOff, Gather, SwapWeapon) are never seen: the fitness reads what a mob is doing (`Intention::of_doing`), not what its brain scored, so it ignores them.
- Floats are used for scoring only (never game state), so determinism isn't touched.
- A new `App` per bout; bouts on different threads share nothing but the built-in tables.
- A bout from the same seed isn't always played the same (the server's own timing and ordering), so fitness is noisy; training tries every net on the same seeds each generation and re-tries the elite every generation, so luck doesn't carry.
- A full bout takes about a second in a dev build (a new server is ~30 ms, a tick under a millisecond on a farm); `train` uses half the cores (at most 8) by default.
- Training (PR 11): `train <category> generations=30 population=24 bouts=2` takes one to four hours a category in a release build (prey and predator scenes are the slowest; four run side by side on 20 cores with `threads=5`), and writes its net only at the end; the best net's fitness on its training seeds is luck-inflated, so a net is kept only after `play <category> bouts=6 seed=100 net=<file>` clearly beats the same without `net` on several seeds (100, 200, 300, 400: a seed's fitness moves by 20 to 90 either way). PR 11's best nets are kept outside the repo, none switched on. Results over 6 bouts a scene on four fresh seeds, net against hand-written scores: casters 569 to 552, 665 to 574, 545 to 607, 615 to 659; warbands 662 to 579, 595 to 606, 680 to 664, 626 to 629; prey and predators were below them on their training seeds and stopped at generation 11 of 30; hives are untrained. Nets that replaced the hand-written scores won in the arena but broke behaviour tests (unhurt goblins not attacking, timid animals not fleeing), so a net only moves those scores, by at most 50 either way.
- `casters-and-rusher` is too hard for the rusher whichever brain (mobs win most bouts), so casters score low on challenge; a scene to rebalance before training casters again.
