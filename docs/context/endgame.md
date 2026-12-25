# Endgame: plan

An optional endgame with a story leading to it and an impact when it is reached. Something big and nasty wants to take over the Hall of Worlds; if it won, everyone would lose the Hall and its gates. Each character lives it in a personal time loop: dying returns them to their bed at the inn, and winning rewinds the threat for them alone.

**The first part is built**, up to dialling an address beyond the Hall: dark gates, their void guards, relighting, runes, the Astrolabe and waking in bed. This file keeps what is still to design and build. Only the debug menu makes a character a winner, and nothing lies beyond the Hall yet.

Our own lore throughout: nothing taken from other people's books, films or games.

## Where the built part is described

The owner's decisions (2026-12-16 and 17) keep their numbers, as code and notes name them.

| Decisions | What | Where |
| --- | --- | --- |
| 5, 6 | Waking in bed, Garrick's lines | [the Way Inn](design/way-inn.md), "Waking after dying" |
| 7, 9, 11, 25, 28 | Dark gates, their recovery, the next to go dark, winners | [worlds](design/worlds.md), "World Gates" |
| 7, 21 | How gates look, whole and broken | [looks and sound](design/looks-sound.md), "Broken gates" |
| 8, 9, 30, 31 | Void guards | [mobs](design/mobs.md), "Dark gates' guards" |
| 10, 13 | Runes | [worlds](design/worlds.md), "World Gates" |
| 12 | "The Broken Gates" | [the Way Inn](design/way-inn.md), the tutorial quests |
| 14 to 18, 20, 24 | The Astrolabe, and the address beyond the Hall | [the Way Inn](design/way-inn.md), "The Astrolabe" |
| 19 | The Hall staggered | [worlds](design/worlds.md), "The Hall of Worlds" |
| 29 | Groups | [quests](design/quests.md), "The endgame story" |

## Owner's decisions still to build

### Story
1. Something big and nasty wants to take over the Hall. The lore: the **Stewards**, a vanished order who built the Hall and kept the inn, and a Hall that is failing.
2. **A personal time loop.** A character's victory rewinds the threat for them; the shared world never changes under anyone.
3. **Afterwards Garrick becomes the new master of the gates** (bittersweet). He stays innkeeper for everyone who hasn't won, while winners see a successor at the inn (a different-looking mob).
4. **Rewards:** changes to the inn, signature powers, and a hint in hindsight at a bigger story the Hall and its planets are only a small part of (room for expansions).

### Beyond the Hall
- **20. The address beyond the Hall** can be dialled and something answers; it has nowhere to lead yet. It is eight different runes, the same for everyone on a server, dialled once a character knows all eight. How many crossings that takes varies. It is only hinted at until then.
- **22. The ladder:** dark gates and their void bosses (built), then places beyond the Hall, then the final place: a journey with its own rules, then the fight. **Instanced per character or group, scaling with its size.**
- **23.** Solo play is helped by hirelings and pets (`design/social.md`, built).
- **26. Death in the final battle on Hard:** there is no way back there but to try the fight again, so what Hard drops comes back with the character, put in the chest in their own room, rather than left where nobody can reach it.
- **27. The signature also opens things:** a kind of lock, and a way of disarming traps, made for whoever holds the right key or keys (runes).
- **31. Companions count when fights scale:** a pet as half a player, a hireling as three quarters (both may need balancing later). The pet's half is a hidden benefit for bringing one. Built for dark gates' guards; the later fights go by it too.

## How it sits on what exists

- **What answers the address** is `GateNews::Beyond(BeyondNews::Answers)` (server `dark_gates/beyond.rs`). A way there would set where the inn's door leads, beside `EndgameSave::astrolabe`.
- **Winning** is `EndgameSave::won`, set only by `Client::set_won`; everything that depends on it goes by `Client::past_dark_gates`, which counts the group.
- **Per viewer** (`Mob::seen_by`, `design/way-inn.md`): already shows a personal Garrick to a new character alone. The winner's successor, and Garrick missing for them, are the same rule turned round: each instance's innkeeper seen by those who haven't won, a successor by those who have.
- **Garrick's chain** (`shared/tutorial.md`): the endgame's own quests would be more `InnQuest`s beside the chain, as `InnQuest::BrokenGates` is, or a chain of their own.
- **Death** (server `sites/killed.rs`, `sites/inn/waking.rs`): in the final battle, Hard's drop goes into the own room's chest, as it does already for a death on the world map, in the Hall or in the inn.
- **Instancing** (`design/quests.md`, `design/social.md`): quest dungeons are one copy per character, shared by group mates inside, reset an hour after leaving; The Way Inn's instances join a mate's. Places beyond the Hall and the final place follow the same pattern.
- **Scaling with a group:** group size is `HOW_GROUP_SIZE` (6 by default); fights scale in quarters of a player (`shared::dark_gate::companion_quarters`).
- **Stories** (`shared/story.md`): bosses get names and epithets from seeds (`Boss::new`); a void boss can be named the same way, and is made with `Spawn::make_boss`, which needs no quest. The Stewards' story is fixed lore, more like the tutorial's words than a generated `Story`.
- **Void creatures** leave nothing to loot or butcher (owner), so anything one of their bosses should give has to come some other way.

## Open questions

- **The address:** how a player learns which eight runes it is and in what order, and how it is hinted at before then. Knowing all 32 runes isn't enough: there are hundreds of billions of ways to choose and order eight. A suggestion, not decided: the Stewards left it in pieces, and each planet whose gate a character relights shows them one rune and its place among the eight.
- **The Astrolabe:** with the window and hands reaching any gate of a visited planet, what knowing runes adds beyond reaching new planets and the address beyond the Hall.
- **Story beats:** what relighting a gate gives besides runes, now that dark gates are everywhere, and how the Stewards' story is told.
- **Death:** where a death outside the loop's reach leaves you (a dead group mate's body, say), and whether Easy, Normal and Hard differ in the bed return beyond the final battle's rule.
- **The signature:** what else it does besides travel and its locks and traps (sealing rooms, marking places, names in the Hall), and how many runes a lock asks.
- **The end:** the final journey's rules, and the big bad itself.
- **The winner's inn:** what it looks like with the successor, and Garrick's farewell.
