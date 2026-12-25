# Endgame: plan

An optional endgame with a story leading to it and an impact when it is reached. Something big and nasty wants to take over the Hall of Worlds; if it won, everyone would lose the Hall and its gates. Each character lives it in a personal time loop: dying returns them to their bed at the inn, and winning rewinds the threat for them alone.

**The first part is built**, up to dialling an address beyond the Hall: dark gates, their void guards, relighting, runes, the Astrolabe and waking in bed. This file keeps what is still to design and build. Only the debug menu makes a character a winner, and nothing lies beyond the Hall yet.

**The second part is being designed.** The way to the end is now a circle of runes under the inn, not an address, and runes become a second kind of magic. None of it is built until all of it is designed, the final area included (owner).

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

### The way to the end
- **22. The ladder:** dark gates and their void bosses (built), then the circle under the inn, then the final area: a journey with its own rules, then the fight. **Instanced per character or group, scaling with its size.**
- **23.** Solo play is helped by hirelings and pets (`design/social.md`, built).
- **26. What Hard drops in the final area** comes back with the character, put in the chest in their own room, rather than left where nobody can reach it.
- **31. Companions count when fights scale:** a pet as half a player, a hireling as three quarters (both may need balancing later). The pet's half is a hidden benefit for bringing one. Built for dark gates' guards; the later fights go by it too.

### The lower floor and the circle
All the owner's, 2026-12-25, as is everything from here to the end of these decisions unless it says otherwise.

- **32. The inn has a lower floor:** stairs down from the kitchen's empty corner, always open, to staff quarters and one large room with a great magical circle, all 32 runes round its edge. It is an instance of its own: only members of the same group go into the same one.
- **33. A rune is lit** if anyone in the room knows it, or anyone who has already stepped through. So a group can finish the circle sooner than someone alone. A rune partly learned glimmers faintly, but doesn't count.
- **34. With all 32 lit, a portal** with no gate round it appears in the centre and leads to the final area. If someone leaves the room and a rune goes out with them, it closes to whoever hasn't gone through. Coming back needs no runes lit: one appears in the centre. Going in again does need them.
- **35. Everyone who finishes the final area wins,** however few runes they knew.
- **36. Dying in the final area** wakes one in bed at the inn, as anywhere else. One can go down and rejoin the group if the circle is lit again, by those still inside and those back in the room. After one death that is no trouble; after several, enough of the dead must get back first.
- **37. Before winning** the circle is burnt and cracked like a broken gate; winning repairs it. After that it lights by the same rules, but the portal leads to Garrick, now master of the gates.
- **38. In a group that mixes both,** the leader decides: the circle's look, and where the portal leads, go by whether the leader has won. Members coming and going can't switch it back and forth, and changing leader is a deliberate act.
- **39. The Astrolabe** still chooses where one leaves the inn, by dialling a World Gate's address, and nothing else: never a rune gate (below). The longer address of eight runes (decision 20, built) goes, as the circle replaces it.

### Learning runes
- **40. Each rune is a hidden skill of its own,** known from 50%. On the skills' cube-root curve that is an eighth of the practice 100% takes.
- **41. Relighting a gate:** the first crossing back teaches one rune, straight to 50%, as built. Every other rune in that gate's address gains 5 percentage points, up to 75%, known yet or not. So relighting stays worthwhile, and a rune met often enough is learned that way too. Beyond 75% takes writing.
- **42. Rune stones** in deep places, and some quests, also teach a whole rune (straight to 50%).
- **43. Practice** also comes from writing a rune, and from disarming a magical trap: each rune in the trap has its own 50% chance of giving some.
- Two rules this needs (Claude, for the owner to check): a rune once known is never lost, though dying wears every skill down (50% to 49.3% on Normal) and may slow its writing; and "known" goes by the rune's own percentage, without what its parent skill adds.

### Rune magic
- **44. A second kind of magic, costing time and not Mana.** Runes are inscribed on the ground, in the air, on items and so on. It is for magical traps, transport and longer-lasting effects, not flashy combat, though it can be used in a fight if prepared. A spell acts now, on a target; a rune waits on a place or thing until something sets it off.
- **45. A runic language,** kept straightforward. Each rune is one word, from its real Old English name (*is* ice, *sigel* sun, *rad* riding, *stan* stone; the names are in `shared::hall`'s `code.rs`). Its place in the inscription decides its job, and one rune alone does something. Only runes the character knows can be used. How to combine them is the player's own knowledge.
- **46. Writing takes 10 seconds a rune at 50%,** falling to 5 at 100%. Engraving, as with an athame on stone, takes longer.
- **47. How long it lasts** goes by how it is made. Days are real days, not the game's of 24 minutes.

  | Made | Lasts |
  | --- | --- |
  | In the air | Briefly. Free, with a look of its own, taken from no film |
  | In dirt | Minutes |
  | Written or drawn, as on a scroll | One use, as runes are too powerful for such materials; burns out within a couple of days if unused |
  | Cut in wood and other organic materials | Long, with more uses than paper, but burns out in the end |
  | Scratched on stone | Days |
  | A proper groove filled with molten metal, by crafting | For good |

- **48. Runes are world magic:** they affect everyone, unless the inscription itself says otherwise.
- **49. Anyone with the right skill or tools can erase an inscription,** from sweeping the ground clean to taking a chisel to metal.
- **50. There is no rune magic in the inn or the Hall** but what is already there, the gates and the circle. Going through the motions does nothing, not even the glow that writing in the air gives on a planet. Players' own rooms are in the inn.
- **27. Locks and traps** (magical traps, `design/places.md`) are ordinary uses of it: a kind of lock, and a way of disarming traps, for whoever knows the right runes.

### Rune gates: a secret in the language
- **51. The clue is on every gate:** its address has a dot after the third rune. In an inscription the dot is a space, and a space in that place makes the inscription one end of a passage. Nothing in the game says so outright.
- **52. An address is 6 to 8 runes,** 3 before the space and 3 to 5 after: over a million million of them. Those of 3 and 4 are written as World Gates' are, and one in eight of them is a real World Gate's, so already taken.
- **53. Two identical ones that exist at the same time lock together as a pair,** and whoever steps into one is carried to the other, not only whoever made it. No third can ever join. Pairs are kept by the server and not by a world, so they can join two planets.
- **54. They must be marked on the place itself,** such as the ground: never on an item, which could be carried off in a pocket, and never in the air.
- **55. When either end is erased or fades, the pair ends,** and the one left can pair again. So a clever player can keep one end as a "recall" address and write the other wherever they are, at the risk that someone else pairs with it first, or that it has faded when they need it.
- **56. World Gates are such pairs already:** one code names both the Hall's end and the planet's. Their material can't be broken, so they are permanent, and copying one's address does nothing.

### Garrick's words
- **57. "The Broken Gates" no longer says a rune is gained.** He passes on rumours: others have come back through broken gates, which then healed themselves. His words still hint at crossing back before the gate has healed, or players miss the hour.
- **58. After the first rune he can be asked again,** and tells more, as feelings he doesn't truly remember, and points to the lower floor. In hindsight he is more than he appears.

## How it sits on what exists

- **To remove, once the circle is built:** the longer address, in `shared/src/rune/beyond.rs` and `tries.rs`, `server/src/dark_gates/beyond.rs` with its part of `store.rs` and of `storage/gate_saves.rs`, `client/src/astrolabe/panel/longer.rs`, and their messages. The Astrolabe's ordinary dialling stays.
- **To use again:** `KnownRunes` (`shared/src/rune/known.rs`, now 32 bits, so percentages need more), `hall::RUNE_STROKES` for drawing runes, broken gates' burnt look (`client/src/hall_view/`), and `inn::spots::STAIR_DOWN_CORNER`, kept clear for the stairs.
- **Winning** is `EndgameSave::won`, set only by `Client::set_won`; everything that depends on it goes by `Client::past_dark_gates`, which counts the group.
- **Per viewer** (`Mob::seen_by`, `design/way-inn.md`): already shows a personal Garrick to a new character alone. The winner's successor, and Garrick missing for them, are the same rule turned round: each instance's innkeeper seen by those who haven't won, a successor by those who have.
- **Garrick's chain** (`shared/tutorial.md`): the endgame's own quests would be more `InnQuest`s beside the chain, as `InnQuest::BrokenGates` is, or a chain of their own.
- **Death** (server `sites/killed.rs`, `sites/inn/waking.rs`): in the final battle, Hard's drop goes into the own room's chest, as it does already for a death on the world map, in the Hall or in the inn.
- **Instancing** (`design/quests.md`, `design/social.md`): quest dungeons are one copy per character, shared by group mates inside, reset an hour after leaving; The Way Inn's instances join a mate's. The inn's lower floor and the final area follow the same pattern.
- **Scaling with a group:** group size is `HOW_GROUP_SIZE` (6 by default); fights scale in quarters of a player (`shared::dark_gate::companion_quarters`).
- **Stories** (`shared/story.md`): bosses get names and epithets from seeds (`Boss::new`); a void boss can be named the same way, and is made with `Spawn::make_boss`, which needs no quest. The Stewards' story is fixed lore, more like the tutorial's words than a generated `Story`.
- **Void creatures** leave nothing to loot or butcher (owner), so anything one of their bosses should give has to come some other way.

## Open questions

For the next talks with the owner, the final area first, then the language and rune gates:

- **The final area:** the journey's rules, the big bad itself, and how it scales.
- **The language:** all 32 words, what each means in each place, how long an inscription can be, how it fails, how many runes a lock asks for, and whether it can seal rooms or mark places.
- **Rune gates:** whether "everyone" includes mobs and companions, who never use World Gates, and so whether a monster can follow someone to another planet; whether one drawn in ink or chalk works, for a single crossing.
- **Rune magic's numbers:** how much longer engraving takes; the exact times, uses and materials; any limit beyond materials; what is allowed in towns. Working stone waits on a craft for it, which doesn't exist yet (masonry, `design/crafting.md`).
- **Learning:** how much practice writing and traps give, whether a player sees a rune's percentage anywhere, and how common rune stones are.
- **The lower floor:** its layout, and whether the inn's staff are seen there.
- **Story beats:** how the Stewards' story is told.
- **Death:** where a death outside the loop's reach leaves you (a dead group mate's body, say), and whether Easy, Normal and Hard differ in the bed return beyond what Hard drops.
- **Afterwards:** where Garrick is visited and what he offers, his farewell, and what the winners' inn looks like with the successor.
