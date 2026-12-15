# Traps plan

The owner's decisions and the PR list (approved 2026-12-13). All built (PRs 1 to 11, #938 to #948); what was left is in the owner's todo list (`todo-traps-leftovers`).

## Context

The game has no traps yet. Some things are waiting for them: the skill tree's `stealth/traps/{setting,disarming}` and `survival/hunting/trapping` leaves, the Dodge rule in `abilities-skills.md` (athletics/dodging with survival/observation against a trap), Identify cast at the ground (magic leftovers), and `search.md`'s note that floor traps can use the same once-a-second look. The owner wants traps players can make, link and set, traps the generators place, Detect Traps and Disarm Trap abilities, and knowledge of traps shared within a group. Magical traps come later (the owner has ideas and a different form of magic for them).

## Owner's decisions (2026-12-13)

**Every trap has its own trigger.** A trap is one item and is set off its own way. A couple of triggers also exist as items of their own (tripwire, pressure plate). These set off traps elsewhere, for example a tripwire opening a pit behind the player.

**Traps link to traps.** When a trap goes off, it can set off the next one, so a sequence fires in order, like a spell's steps. A trap or a trigger can begin a sequence.

**Safeties.** A more complicated trap can have a safety that makes it safe for a time or for good, so it can't go off; an arrow trap that doesn't shoot, for example:
- **Lever:** pulled by hand.
- **Lock:** needs its key (`door::Lock`'s keys).
- **Heat catch** (a working name; not "bimetallic"): heated with fire, such as a Fire spell.
- **Hole:** something pushed into it (a stick, a dagger, an arrow).
- **Sky:** the time of day, a sun or a moon (`shared::celestial`), working by itself.

Puzzles come later. Denizens use the safeties to pass their own traps. Detect Traps can find a safety, and the player knows what it is once they find it.

**Devices:**
- **Snare:** a cord that holds the creature until it breaks free. The most common kind, an animal trap. Those who know it's there can walk over it safely.
- **Jaw trap:** steel, made by Smithing. Holds like a snare and also cuts (bleeding).
- **Pit:** optional spikes. The creature stays in it until it climbs out, with random harm from the fall. Generators place pits now; players can make them only once digging exists.
- **Spikes:** harm on stepping, then slowed for a short time.
- **Caltrops:** spikes scattered by hand, visible, slowing.
- **Arrow trap:** in buildings. Fires several arrows from a point on a wall at the creature that set it off, hitting anything in the way. Good in narrow corridors.
- **Flaming:** oil or pitch on the ground. Fire (an arrow, a spell) makes it explode for heavy harm and leaves it burning for a while.
- **Net:** falls from above and tangles everyone in an area.
- **Deadfall:** falling rocks or a log: one blunt hit and a knockdown (out of position).
- **Trapdoor:** drops the creature to the level below, with harm from the fall.
- **Gas:** a spore cloud using the mushroom breathing harm; a covered mouth keeps it off.
- **Alarm:** bell and string. A loud noise and nothing else. A ground overlay for players with sound off, once sound effects exist. Those who know it's there can walk over it safely.

**Built-in triggers, by kind:**
- stepping in: snare, jaw trap, spikes, caltrops, pit, trapdoor;
- crossing a line: tripwire, the alarm's string;
- opening or unlocking: doors and chests;
- fire: flaming traps.

**Separate trigger items:** tripwire, pressure plate.

**Doors and chests** can be trapped (needle, gas, alarm, arrow), set off on opening or unlocking. A known door or chest trap shows a red overlay on it.

**Poison:** spikes, caltrops, jaw traps and needles can be coated (`shared::coating`) before setting. Generated poisoned ones count as harder and more dangerous.

**Bleeding:** spikes cause bleeding at a base 50%. The chance falls with the existing dodge check (athletics/dodging with survival/observation, Agility) and with Toughness to resist. No new skill.

**Setting off:** a ground trap goes off when a creature's centre enters its cell, if the creature is heavy enough (a rat doesn't set off a pit). Levitate passes over pressure traps.

**Player traps catch only mobs and animals,** never other players. This matches the rule that other players are neutral and never killed.

**Hunting with snares** is part of this plan: a snare or jaw trap left in the wilderness catches small game on world time, by Survival › Hunting › Trapping.

**Denizens** know their own traps and avoid them, or pass them by kind; at least snares and alarms can be walked over by those who know. Kobolds are the trap-makers.

**What players see:**
- A known hidden trap is a flat red overlay on its cell, one look per kind; an unidentified one has a plain red look.
- Only a set-off trap that can be seen (an open pit, sprung spikes) is drawn as itself.

**Knowledge:**
- Shared with the group: traps and secret doors any member finds, and traps any member sets.
- A known trap may have gone (set off, disarmed). What the player knows is checked again whenever they pass within 2 cells.

**Abilities:**
- **Detect Traps:** passive, it finds traps without saying their kind; active, it works like Search but finds only traps (not other hidden things), twice as well. Search says "trap here"; Detect Traps says which kind.
- **Disarm Trap:** makes a trap safe. By kind, it gives back the device, the trigger, spikes or arrows, left lying on the ground. Failing badly sets the trap off.
- **Set Trap:** puts a device or trigger from the inventory into the world, with a progress bar; its quality comes from Traps › Setting. Never in The Way Inn or towns. Each character can have only so many set, and they expire.

**Identify** cast at the ground finds traps and their kinds.

## Claude's first guesses (for the owner to check in play)

- Links reach up to 5 cells. A trap or trigger sets off up to 4 next ones, each after a step of about half a second, and a sequence holds at most 8 traps. A link is hidden like a trap. Disarming a trap or trigger stops the sequence there.
- A lever or hole makes a trap safe for 30 s, unless it is set to stay safe until undone. A heat catch keeps the trap safe for 60 s after heating. A sky safety works by a band of time from `celestial`.
- Snares and jaw traps are spent until reset; spike plates reset themselves; an arrow trap holds 6 to 12 arrows. Traps wear down (`shared::durability`).
- Player traps: 10 set per character, expiring after 2 real days.
- Breaking free and climbing out are Strength and Agility checks against the trap's quality, once a second.

## Reuse

- Finding: `shared::search` (`finds_door`, `door_chance_per_mille`), the server's `connections/messages/searching.rs`, `sites/doors/found.rs` (`learn_secret_doors`, extended to group sharing through `connections/group/mates.rs` / `whereabouts.rs`).
- Placing from seeds: `door::place_locks`'s pattern (a hash of the poi's seed; the server keeps the state from first use). Chests: `shared::chest`, `shared::furnishings`.
- Effects: `coating`, `blood` and bleeding, `ranged`'s `entangle.rs` (`Tangle`: held, breaking free), shots in flight (`combat::Shot`, the server's `connections/combat/shoot`), `noise` (a new `Source::Trap`), `alertness` (caught Unaware), `spell`'s Fire, `fungus::handling` (gas), `combat`'s `out_of_position.rs` (trips, deadfalls), site levels' stairs and holes (trapdoors).
- Hunting: `livestock`'s `Hunted` and `Carcass`, `butchery`.
- Skills: `stealth/traps/*`, `survival/observation`, `survival/hunting/trapping`, `athletics/dodging`.

## PR split (11)

1. **`shared::trap` data (built):** traps (each with its built-in trigger) and the separate triggers as items (`ItemKind::Trap`, `ItemKind::TrapTrigger`), links into sequences, safeties, a set trap's state, Give Item, context file.
2. **Rules (built):** setting off (weight, Levitate, known and careful), sequences step by step, safeties (timed or for good, the sky's own), each trap's effects (held, breaking free and climbing out, spikes' harm with bleeding and slowing, poison, alarm noise, catching fire, falls), and the sums for setting, detecting and disarming.
3. **Generators (built: `shared: trap`'s `placing/`, the server's `sites/traps.rs`):** traps by kind of poi and its denizens (kobolds most), on doors and chests, sequences, safeties placed in reach (levers on walls, holes, keys going to mobs as `place_locks` does), from the seed. Kept by the server and never sent until known.
4. **Server, traps in play (built: the server's `sites/traps/`, `shared: trap`'s `went_off`, `TrapAsk`):** traps on levels set off by moves, doors and chests; sequences firing in turn; safeties worked (lever, key, heat from Fire, something pushed in, the sky by itself); effects; resetting.
5. **Server, knowledge (built: the server's `sites/traps/known.rs`, `known_tell.rs`, `looked.rs`, `connections/group/found.rs`, `shared: trap`'s `KnownTrap`, `ServerMessage::Traps`):** per character, shared with the group (secret doors too), checked again within 2 cells; Search's "trap here"; a player who sets a trap off knows it, kind and all; traps not hidden in sight known.
6. **Server, abilities (built: the server's `sites/traps/disarm.rs`, `set.rs`, `own.rs`, `connections/messages/trap_work.rs`, `shared: trap`'s `own.rs`, `TrapAsk::Disarm` and `Set`, `KnownSafety`, `ServerMessage::DetectingTraps`, `Landed::Disarmed` and `TrapSet`):** Detect Traps (passive and active), Disarm Trap (items back on the ground), Set Trap with linking, limits and expiry; player traps catching only mobs and animals. Claude's first guesses, for the owner to check: all three abilities come from `stealth/traps` and are given to everyone for now; passive Detect Traps is PR 5's passing look; the active one is a toggle exclusive with Sneak and Search, slowing steps on levels as sneaking does and practising Observation; it names the kind and finds the safety. Disarming and setting take 3 s and half a millisecond a gram (at most 15 s), both practised (48, half on a failed disarm), asked for by `TrapAsk` (the bar's buttons do nothing until PR 7's panel). A trap is set within a cell, on a mount its device takes (a trigger on the ground only), where none is; linked after one of the setter's own traps on the same level (one link an ask, sequences by setting in turn); refused in The Way Inn and towns, and in the wilderness for all but PR 10's hunting traps. The 10 a character are per planet (`CharacterWorldSave::own_traps`), and expired ones are taken off when players are on their level or the setter sets another. A player's arrow trap starts with no arrows.
7. **Client (built: `client: traps`, `dungeon_map`'s `traps.rs` and `traps/`, `notices`' `traps.rs`, `shared: trap`'s `carried.rs` and `KnownTrap::own`, the server's `server.trap`):** red overlays by kind on cells, doors and chests; models of set-off traps and of safeties (levers, holes, heat catches); the abilities on the bar; progress bars; hover names; linking into sequences while setting; working a safety by a click or tap. Claude's choices, for the owner to check: an overlay is an opaque red square smaller than its cell with a darker sign by kind (plain red until identified); a trapped door or chest a red frame of bars round it; a lock safety a padlock lying on its trap's cell; the progress bars are the wind-up bars every ability with one has; Disarm Trap asks at once for a known trap within a cell, else the next click or tap chooses one; Set Trap opens a panel (what to set, "Set off after" one of the player's own traps, Choose Place) and the next click or tap chooses where (a wall beside the cell for an arrow trap); the player walks up first (never onto a known trap) when out of reach; Esc or moving stops choosing.
8. **Shots, fire and falls (built: `shared: trap`'s `arrows.rs`, `burst.rs`, `spores.rs`, `ranged::sprung_shot`, `SpellNews::TrapBurst`, the server's `sites/traps/shots.rs`, `fire.rs`, `burst.rs`, `levels/fall.rs`, `connections/combat/shoot/trap.rs`, `dungeon_map`'s `spell_fx/clouds.rs`):** arrow traps, flaming traps (exploding, burning, spreading to oil beside), nets, deadfalls, pits, trapdoors, gas. Claude's first guesses, for the owner to check: an arrow trap shoots a volley of 3 of its arrows (40 J each, spread 12) flown as a mob's shots, landing as loot; fire reaches a cell from a Fire spell, a burning shot or a burning trap, a flaming trap bursting and burning 8 s (`BURN_SECONDS`), harming its area each second and kindling the cells round it a second later; nets, gas and deadfalls catch everyone in their area; a deadfall hits the head and knocks down (no hold); a pit holds until climbed out by Climbing, a spiked one stabbing too; a trapdoor drops a player to the level below by its stairs (only on site levels with stairs down: otherwise, and for mobs, just the fall's harm); gas is one breath of a breathed fungus's spores when it goes off (no lingering cloud), mobs never guarded; the bursts are drawn as puffs (fire 8 s, spores 8 s, dust 2 s). Left: mobs falling through trapdoors, burning shots kindling wilderness cutouts, a gas cloud that lingers.
9. **Mobs (built: `shared: trap`'s `denizen.rs`, `pathfinding`'s `DistanceMap::sized_avoiding`, the server's `sites/traps/denizens.rs`, `entities/entangle/own_traps.rs`, `opened_by_mob`):** denizens avoiding their traps and passing them by kind, answering alarms (needs Mob combat abilities finished, so the brain training isn't undone). Claude's choices, for the owner to check: denizens (a site level's own mobs, not escorts or the inn's folk) walk over snares and alarms; one with a lever or hole they work as they come to it, leaving it safe for its 30 s (so whoever follows passes too); one locked by a key they carry they unlock and lock again; the rest they keep off as if walls (never stepping there, routes going round), so a pit in a corridor with no safety stops them; driven in (shoved, knocked back) they set it off like anyone; triggers (tripwire, plate) are kept off too; a heat catch or sky safety isn't worked. A trap's alarm is answered by every denizen hearing it, as a band's call is (timid ones keep away). Mobs not of the level (escorts) set off door traps they open. The brains need no new inputs: keeping off is in where mobs may step, not their choices. Left for PR 11: wilderness mobs at a site's edge, mobs' Dodging and Observation, keys on hive levels, mobs falling through trapdoors.
10. **Making traps and hunting (built: `shared: trap`'s `making.rs`, `hunting.rs`, `smithing`'s `trap.rs`, `mob::small_game`, `shop`'s `traps.rs`, the server's `sites/traps/hunt.rs`, `corpses/caught.rs`, `connections/cast/identify.rs`, `client: craft_panel`'s `trap_only.rs`):** Smithing (jaw trap, spikes, caltrops, arrow mechanism, needle), Woodwork (deadfall, plates), cord snares; snares catching small game on world time; Identify finding traps. Claude's choices, for the owner to check: each craft makes only its own pieces (a draft asking another's is refused; none asked is the craft's first); Smithing makes them from a bar of iron or steel like hardware, a jaw trap also swaged, hardened and fitted, spikes sharpened and fitted, caltrops sharpened, an arrow mechanism hardened and fitted, a needle sharpened and hardened; Woodwork a deadfall from a billet and a shaft with the Axe, Chisel and Mallet, a pressure plate from a board with the Saw and Chisel; Leatherwork snares and tripwires cut from leather like cords. Blacksmiths sell a trap of Smithing's, leatherworkers a snare or tripwire. In the wilderness Set Trap takes only a snare or jaw trap, on its own cells (not a poi's cutout), kept on the wilderness's level by the visit's cells as bodies are. Each game hour such a trap rolls a catch: (15 + Trapping %) per mille × its quality factor, at most 250; snares catch game up to 12 kg, jaw traps up to 30 kg, among the wild animals with bodies to butcher living on that world map point's land (not those by people, cliffs or water); a catch spends the trap and leaves the body in its cell. Hours missed while the server is down aren't caught up, at most 24 a tick; no Trapping practice (the setter may be away). Identify cast by a player finds the traps in the cells it lands on with their kinds (not their safeties) and shares them with the group; Conceal hides none.
11. **Wiki and leftovers (built: `docs/traps.md`, the debug menu's Show All Traps and Set Trap Here (`ClientMessage::DevTraps`, the server's `sites/traps/dev.rs`, `client: debug_menu`'s `panels/set_trap.rs`), the debug API's `server.traps`, the server's `sites/doors/key_holders.rs`):** the players' page, the debug menu entries, debug API methods, the todo list. Fixed: a hive level's lock and safety keys went to the mobs `mob::spawns` would have had, not its hive's members (door keys too). Left for later (the owner's todo list): wilderness mobs ignoring traps at a site's edge; mobs' Dodging, Observation and Climbing counting as 0 (mobs have no skills yet); mobs not falling through trapdoors; burning shots in the wilderness not kindling a cutout's flaming traps; gas not lingering as a cloud; group mates offline missing shared finds; player-made pits waiting for digging; magical traps; puzzles as safeties (since planned: `~/.claude/plans/trap-puzzles-multi-part-safeties.md`; rules and data built in `shared: trap`'s `puzzle.rs`, the generator in `placing/puzzles.rs`, the server in its `sites/traps/puzzles.rs`, `parts.rs`, `known_parts.rs`, `dev_puzzle.rs`, the client in `dungeon_map`'s `traps/part_model.rs` with hover names and flipping by a click or tap, the debug menu's Show Puzzle Parts and `docs/traps.md`'s Puzzles; clues to come, on the owner's todo list); the alarm's ground overlay once sound effects exist; no traps in farms, herbalists' huts and oases (PR 3) as well as towns and the inn; and every first guess above. Players' page choices for the owner to check: the page sits under Gameplay after Giant ants.

Needs: Mob combat abilities (queue row 1) finished before PR 9. Player-made pits wait for digging (a todo). PRs 7 and 8 need 4 to 6; 10 needs 6.

## Verification

`cargo xtask test` for each PR. Shared rules tested in `trap/tests.rs`; server tests for setting off, linking, sharing, disarming and hunting. A dev copy with `HOW_DEBUG_TITLE=Dev:` and a scratch `HOW_DATA`, a debug API method that places a trap, and screenshots of the overlays. `cargo xtask latest` after each PR.
