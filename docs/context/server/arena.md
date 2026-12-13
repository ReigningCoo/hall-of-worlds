# server: arena

The headless arena and trainer for mobs' brains (mob combat abilities plan PR 10): scenes of mobs against scripted player bots run by the server's own rules with no window, fast; each bout scored for how enjoyable the tested mobs were to meet (not how fit); brains trained by evolution; replays written as text for watching what emerges. Not part of a running server: only the binary `hall-of-worlds-arena` (`src/bin/arena.rs`, started by `cargo xtask arena`) calls it. It never saves (`ServerPlugin`'s `data: None`).

## Files

- `src/arena.rs`: the module list; `run` (from `args.rs`) is its only public item, `BotView` (`view.rs`) the one the crate's `connections` fills in.
- `args.rs`: the command line: `list`, `play <scene or category> [seed= bouts= net= out=]`, `train <category> [generations= population= bouts= seed= threads= out=]`; `out` defaults to `target/arena` (xtask passes `arena/` in cargo's target folder).
- `server.rs`: `Server`, a headless `App` (`MinimalPlugins` + `ServerPlugin` with dev tools and guests) ticked by hand through `clock::TickHold`, one action tick an `update`; bots join as playing clients over in-process `Link`s and speak only `ClientMessage`s.
- `scenario.rs`: the 11 scenes (`Scenario`, `Group`: kind, count, must or mustn't cast, tested): herds and wolves, packs, warbands against a rusher, an archer, a caster and a group of all three, casters; `fair` scenes are scored for challenge.
- `brain.rs`: `Brain` (Prey, Predator, Warband, Caster) and `with(net)`: `Brains` with that category's net and hand-written scores for the rest.
- `sides.rs`: `set_out`: a server per bout, bots joined, a Farm level searched (seeds 1 to 40) for an open field of at least 16 × 16 (`field.rs`), bots at the west edge armed (`kit.rs`), the level's mobs cleared and the scene's put at the east edge in a band, unfriendly to the bots (`entities::add_arena_mob`), the brains set (`entities::use_brains`). Tested mobs' ids are searched for one that casts or doesn't, as the group asks.
- `field.rs`: `Field`, the largest open square on a level, and where the `n`th of each side stands.
- `kit.rs`: each bot style's kit: an arming sword, a longbow and 36 arrows, or a sword and the grimoire's first Harm spell; skills at 40%.
- `bot.rs`: `Style` (Rusher, Archer, Caster, Watcher: god mode, never fights) and `Bot::decide`: the nearest mob, archers and casters stepping back from within 2 and shooting or casting within 8, rushers closing and striking.
- `frame.rs`: `Frame`, every mob (`entities::arena_view::MobView`) and bot (`view.rs`' `BotView`, filled in by `connections`) at a tick.
- `bout.rs`: `run_bout`: tick by tick, bots deciding from the last frame, until `outcome.rs`'s `ended` (bots won, mobs won, mobs got away beyond 24 cells, out of time at 90 s).
- `measure.rs`, `tally.rs`: a bout's frames added up for its tested mobs (`Tally`): fighting with someone near, getting away when hurt, distance to kin, changes of mind and flip-flops, holding off unhurt, stuck stretches (a target and nothing changing for 5 s), ticks per intention, kills, the bots' worst harm.
- `nature.rs`: how true to the race's drives (`shared::behaviour`): engagement against aggression, fleeing when hurt against courage, spread against cohesion.
- `fitness.rs`: `Score` out of 1000: nature 35%, challenge 40% (fair: bots win after 10 to 60 s losing 20% to 80% of their health; otherwise prey alive or kills made), readable 25% (more than two changes of mind a mob every 10 s, and flip-flops, cost), less penalties for holding off unhurt (not prey), being stuck and one intention over 85% of the time.
- `trial.rs`: `try_brain`: every scene of a category from the same seeds, the average total, less 200 for a scene played identically every bout.
- `genome.rs`: random nets (±200), mutation (one weight in 20 by up to ±150, kept within ±2000), crossover by whole hidden units and outputs.
- `train.rs`: evolution: a population tried on new seeds each generation on several threads, the best two kept, the rest children of 3-way tournament winners; the hand-written scores' fitness logged first as the baseline.
- `outputs.rs`: the log (printed and `log.txt`), the best net as `<category>.ron` (a `BrainFile`, ready to copy over `entities/brain/data/`), replays and `summary.txt`.
- `replay.rs`: a bout as text: the events (changes of mind, deaths, bots falling) and the field drawn every half second (mobs as letters, capitals tested; bots as digits) with each one's health and intention.

## Public API

- `run(args)`: the command line, for the binary only.
- `BotView` (crate only): a bot at a tick, which `connections`' `Client::arena_view` fills in.

## Depends on

- `entities::arena_view` (`entities/populations/arena_view.rs`): `MobView`, `mob_views`, `clear_mobs`, `add_arena_mob`, `use_brains`, and re-exported `Brains`, `Net`, `BrainFile`, `Intention`, the net's sizes (the arena's brains go in through `Populations`' seventh field, which `run_mobs` thinks with instead of the built-in ones).
- `connections` (`connections/connections_impl/arena_view.rs`): `Client::arena_view`, `Client::arm`, `Connections::arena_clients`, `add_playing`.
- `clock::TickHold`, `ServerPlugin`.
- `shared`: behaviour drives, grimoire, blades, ranged weapons, skills.

## Notes

- Intentions nothing acts on yet (Circle, KeepRange, BackOff, Gather, SwapWeapon) are never seen: the fitness reads what a mob is doing (`Intention::of_doing`), not what its brain scored, so it ignores them.
- Floats are used for scoring only (never game state), so determinism isn't touched.
- A new `App` per bout; bouts on different threads share nothing but the built-in tables.
- A bout from the same seed isn't always played the same (the server's own timing and ordering), so fitness is noisy; training tries every net on the same seeds each generation and re-tries the elite every generation, so luck doesn't carry.
- A full bout takes about a second in a dev build (a new server is ~30 ms, a tick under a millisecond on a farm); `train` uses half the cores (at most 8) by default.
- Training (PR 11): `train <category> generations=30 population=24 bouts=2` takes one to four hours a category in a release build (prey and predator scenes are the slowest; four run side by side on 20 cores with `threads=5`), and writes its net only at the end; the best net's fitness on its training seeds is luck-inflated, so a net is kept only after `play <category> bouts=6 seed=100 net=<file>` clearly beats the same without `net` on several seeds (100, 200, 300, 400: a seed's fitness moves by 20 to 90 either way). PR 11's best nets are kept outside the repo, none switched on. Results and what changed are in `docs/context/mob-behaviour.md`'s PR 11.
- `casters-and-rusher` is too hard for the rusher whichever brain (mobs win most bouts), so casters score low on challenge; a scene to rebalance before training casters again.
