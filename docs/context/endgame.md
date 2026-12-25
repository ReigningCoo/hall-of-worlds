# Endgame: plan

An optional endgame with a story leading to it and an impact when it is reached. Something big and nasty wants to take over the Hall of Worlds; if it won, everyone would lose the Hall and its gates. The way to it runs through dark gates on every planet, guarded by void creatures, through runes learnt by relighting them, and through the Astrolabe in The Way Inn's foyer, which sets where you step out onto the Hall. Each character lives it in a personal time loop: dying returns them to their bed at the inn, and winning rewinds the threat for them alone. The first part, up to dialling the 8-rune key, is being built in 9 PRs; the shared rules (`shared::dark_gate`, `shared::rune`), dark gates on the server (`server/server.md`'s `dark_gates.rs`), their look (`client/hall_view.md`), and their void guards and relighting (`entities/guards.rs`, `connections/combat/relight.rs`) are built. Only the debug menu makes a character a winner.

Our own lore throughout: nothing taken from other people's books, films or games.

## Owner's decisions (2026-12-16)

### Story
1. Something big and nasty wants to take over the Hall. The lore: the **Stewards**, a vanished order who built the Hall and kept the inn, and a Hall that is failing.
2. **A personal time loop.** A character's victory rewinds the threat for them; the shared world never changes under anyone.
3. **Afterwards Garrick becomes the new master of the gates** (bittersweet). He stays innkeeper for everyone who hasn't won, while winners see a successor at the inn (a different-looking mob).
4. **Rewards:** changes to the inn, signature powers, and a hint in hindsight at a bigger story the Hall and its planets are only a small part of (room for expansions).

### Death is part of the loop
5. Dying returns a character to their own bed at the inn. Others in the inn are implied to have carried them in. **Ironman stays final:** no loop, and none of these lines.
6. Garrick's lines escalate:
   - on a new character's first arrival, they seem familiar but he can't place it;
   - on their first death, he starts the same speech, then catches himself ("...wait a minute, have I said this to you before?");
   - after a couple more deaths, they already know all this, and next time they can just come downstairs when they feel better.

### Dark gates (shared per server)
7. From the start, **one gate per planet is dark**, picked pseudo-randomly. A dark gate has no magic field on the Hall side, and the gate itself looks dark and cracked or burnt instead of white marble. On the planet side it looks different too, with sputtering magic and burn marks.
8. **Guarded:** every broken gate has a boss on the planet side, most with a group, made of **void creatures**: a subset of the normal races, jet black, with a faint starfield skin that gives them a little shape. Stealth can get past them. While the gate stays unfixed, they respawn or come out of the gate after a while.
9. **Reconnecting** it from the planet side starts about an hour of recovery, on a logarithmic curve with a clear "fully restored" moment. When it is fully restored, any void creatures left despawn into the gate, where players can watch.
10. **Runes are learnt only by crossing back through a recovering gate.** Anyone travelling through it during that hour gains one: the first rune not yet known in that gate's code.
11. **24 hours after a planet's gate is restored, a different gate on it goes dark.**
12. **The hook:** the first time a player sees a dark gate, a quest is added to talk to Garrick about it at the inn.

### Runes and the Astrolabe (14, 15 and 17 built: `client/astrolabe.md`; the panel, 16 and 18, not yet)
13. **Runes are knowledge** (a magic signature), not items. Known and unknown runes are drawn differently everywhere.
14. **The Astrolabe** stands in the inn's foyer, opposite the table, facing into the middle of the room: a vertical stone wedge, wider than deep, every face leaning inwards. On its face are carved runes showing the address of the most recent gate, coloured like the gates' own codes, with golden handprints on either side of them. It is made of the same mithril-veined marble as the gates.
15. **Above the runes, a crystal window** shows the planet it points at, drawn by the existing `planet_view` renderer:
    - a golden glow round the window when the address is a real gate;
    - black and "dead" when the address is invalid;
    - smeared and distorted as the planet turns when the chosen gate is broken. Seeing this adds the same "ask Garrick about the broken gates" quest as seeing a dark gate in the Hall.
16. **Its panel** (a click or tap) has the same look:
    - the window: a click or tap changes to another planet you know;
    - the left and right hands: cycle through that planet's 8 gates, including ones never visited;
    - each known rune glows and can be clicked or tapped to change it, which shows the other known runes underneath and turns the address rune's glow red. Changing a rune needs both the old rune and the new one known, so any change takes two runes.
17. **It sets where you step out of the inn:** onto the Hall, directly opposite the chosen gate.
18. An address that isn't a real gate means you can't leave the inn. Leaving the Astrolabe with an invalid address resets it to the most recent valid one.

### The Hall staggered (built: #1004)
19. One side of the Hall is offset, so the gates stagger. The inn's way out for a gate is then the void tile directly opposite it: the existing ways in, halfway between two gates in a row, line up with the gate on the other side.
20. **Beyond the Hall:** an 8-rune address of eight different runes, the same for everyone on a server, dialled once a character knows all eight of its runes (able to change every rune in it). How many crossings that takes varies. It is only hinted at until then.

### Gate material (built: #1003)
21. Every gate is marble with thin slivers of mithril (silver) flowing through it, drawn by a shader: veins that look almost liquid but are solid. The Astrolabe uses the same material.

### The ladder and play
22. Dark gates and their void bosses, then places beyond the Hall, then the final place: a journey with its own rules, then the fight. **Instanced per character or group, scaling with its size.**
23. Solo play is helped by hirelings and pets (`design/social.md`, built).

## Owner's decisions (2026-12-17, answering open questions)

24. **Known planets** (the Astrolabe's window) are planets the character has visited.
25. **Dark gates' state is kept outside any planet's data:** it is read both from the Hall and from on the planet.
26. **Death in the final battle on Hard:** there is no way back there but to try the fight again, so what Hard drops comes back with the character, put in the chest in their own room, rather than left where nobody can reach it.
27. **The signature also opens things:** a kind of lock, and a way of disarming traps, made for whoever holds the right key or keys (runes).
28. **Finishing the main quest:** a character who has finished it still sees a dark gate's marble damaged, as everyone does, but the gate itself works normally for them (its field there, crossing allowed): a clue that something is still going on, never a block.
29. **Groups:** each member may be at a different stage. If anyone in the group hasn't finished the main story, the whole group has broken gates and void creatures; if everyone has, void creatures don't appear for them and every gate works (damaged to look at, as above).
30. **Void creatures are a global rule, beyond groups:** if anyone can see them (by their stage, or by being near another player who can), they are there for everyone near, minimap and all, so players can help each other without grouping. Community over consistency.
31. **Companions count when fights scale:** a pet as half a player, a hireling as three quarters (both may need balancing later). The pet's half is a hidden benefit for bringing one.

## How it sits on what exists

- **Gates and addresses** (`shared/hall.md`): a gate's `GateAddress` is a planet seed and one of its 8 entrances; `GateCode` is its 7 runes (35 bits: design and address), with a design check that catches a mistyped code, and every rune is drawn from `RUNE_STROKES`, never a font. A rune "known" is one of the 32 `RUNES`, so a character's knowledge fits in 32 bits; "the first rune not yet known in that gate's code" reads the gate's `GateCode` left to right. The Astrolabe's address is a `GateCode`; "a real gate" is `GateCode::place()` returning one, so invalid addresses are exactly the ones the design check refuses. The key beyond the Hall is 8 runes, one more than a gate's code, so it can never be mistaken for one.
- **The 8 ways onto a planet** (`shared/world_gate.md`): the hands cycle through `WorldGates::find`'s order, the same as `GateAddress::entrance()`. Dark gates are among these 8; "a different gate goes dark" picks another entrance. Crossing a planet between gates is however far apart its World Gates stand: the planet scale plan (queued) changes that spacing, so nothing here counts on a distance.
- **The inn's ways in and out** (`shared/hall.md`'s `inn_way`, `design/way-inn.md`): leaving the inn, you step out across from the gate your Astrolabe is set to (`hall::inn_exit`). It is one saved number, `EndgameSave::astrolabe`, set by the last gate gone through or by dying (server `dark_gates/astrolabe.rs`); the panel's choice will be one more thing that sets it.
- **Per viewer** (`design/way-inn.md`'s `Mob::seen_by`): already shows a personal Garrick to a new character alone. The winner's successor, and Garrick missing for them, are the same rule turned round: each instance's innkeeper seen by those who haven't won, a successor by those who have.
- **Garrick's lines** (`shared/tutorial.md`, `design/way-inn.md`): the welcome dialog in his voice and the tutorial chain (`InnQuest`, `TutorialBook`) are where the déjà vu lines, the "ask Garrick about the broken gates" quest and the endgame's chain would go: a new `InnQuest` or a chain of its own beside it, words in `tutorial.ftl` or a new file. The quest of decision 12 is built: `InnQuest::BrokenGates`, begun by the server's own sight of what the player sees (`dark_gates/seen.rs`), beside the chain. The Astrolabe's window (decision 15) adds the same one with one call, `quests::tutorial::ask_about_gates(client)`.
- **Death** (`shared/difficulty.md`): built: a dead character takes their difficulty's rust (Normal 8 hours, Hard 24), drops what Hard and Ironman drop where they fell (`Inventory::drop_on_death`), and wakes beside their own bed at the inn (server `connections/combat/struck.rs`, `sites/killed.rs`, `sites/inn/waking.rs`), with Garrick's lines (`storage/deaths_save.rs`, `sites/inn/folk/welcome.rs`); Ironman is deleted. In the final battle, Hard's drop goes into the own room's chest instead (`shared::chest`'s `Stored`, saved with the character) rather than onto the ground there.
- **Instancing** (`design/quests.md`, `design/social.md`): quest dungeons are one copy per character, shared by group mates inside, reset an hour after leaving; The Way Inn's instances join a mate's. Places beyond the Hall and the final place follow the same pattern.
- **Scaling with a group:** group size is `HOW_GROUP_SIZE` (6 by default); companions count as decision 31 says (pets ½, hirelings ¾), on top of the players, so the weights are worked in whole numbers (quarters of a player).
- **Stories** (`shared/story.md`): bosses get names and epithets from seeds (`Boss::new`); a void boss can be named the same way. The Stewards' story is fixed lore, more like the tutorial's words than a generated `Story`.
- **The window** (`client/planet_view.md`): draws any planet by seed as a turning globe with its World Gates ringed; it is a debug view now, also planned as the loading screen between planets. The Astrolabe's crystal takes only its colours, as a small flat picture (`PlanetPicture`), and turns it into a globe in a shader of its own (`crystal.wesl`), so it needs no second camera.
- **Void creatures:** a look over existing kinds, not new kinds: jet black with a starfield skin. The look is built (2026-12-23): `shared::mob::Spawn::void` marks one, `Mob::void` keeps it on the server and `EntityLook::void` and `CorpseLook::void` tell clients, which draw it with `view3d`'s `VoidMaterial`. Dark gates' guards and Create Mob's Void set it; whether it is one is worked out with its spawn, never saved apart (a body's is, with the body). Killed, one leaves nothing to loot or butcher, whatever it carried, only its body, which fades out after a minute (owner, 2026-12-23): anything a dark gate's boss should give has to come some other way. A void boss is made with `Spawn::make_boss`, which needs no quest.
- **Who sees what** (`Mob::seen_by`): dark gates' look and working are per viewer (decisions 28, 29: by the viewer's own stage and their group's); void creatures are per place instead (decision 30): present for all near them whenever anyone near could see them, then told to everyone as any mob is (`sync`, the minimap's dots).
- **The dark gates' store** (built: `dark_gates/store.rs`): a server-wide store by gate (`GateAddress`), beside the Hall's rules rather than inside any planet's save, holding each planet's dark gate, when it was relit and its recovery; a planet never touched keeps nothing and works out its first dark gate from the server's seed. The rules are built (`shared/dark_gate.md`): one `Relit` a planet is all there is to keep, and times are the server's ticks of action time. From a relighting until 24 hours after the restoration, no gate of that planet is dark. The seed is a secret of the server's own, as planets' seeds are public.
- **Runes known and the key** (`shared/rune.md`, built): `KnownRunes` is a character's 32 bits, and `BeyondKey` a server's 8 different runes, from that same secret seed.
- **Sneaking past them:** `shared/noise.md`, `shared/alertness.md` (Sneak and the sneaking eye) already work on any mob.

## Open questions

- **The Astrolabe:** with the window and hands reaching any gate of a visited planet, what knowing runes adds beyond reaching new planets and the key beyond the Hall.
- **Hints:** how the key beyond the Hall is hinted at before it can be worked out.
- **Story beats:** what relighting a gate gives besides runes, now that dark gates are everywhere, and how the Stewards' story is told.
- **Death:** where a death outside the loop's reach leaves you (a dead group mate's body, say), and whether Easy, Normal and Hard differ in the bed return beyond the final battle's rule.
- **The signature:** what else it does besides travel and its locks and traps (sealing rooms, marking places, names in the Hall), and how many runes a lock asks.
- **The end:** the final journey's rules, and the big bad itself.
- **The winner's inn:** what it looks like with the successor, and Garrick's farewell.
