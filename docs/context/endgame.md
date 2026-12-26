# Endgame: plan

An optional endgame with a story leading to it and an impact when it is reached. Something big and nasty wants to take over the Hall of Worlds; if it won, everyone would lose the Hall and its gates. Each character lives it in a personal time loop: dying returns them to their bed at the inn, and winning rewinds the threat for them alone.

**The first part is built**, up to dialling an address beyond the Hall: dark gates, their void guards, relighting, runes, the Astrolabe and waking in bed. This file keeps what is still to design and build. Only the debug menu makes a character a winner, and nothing lies beyond the Hall yet.

**The second part is designed but for the final area, and being built.** The way to the end is now a circle of runes under the inn, not an address, and runes become a second kind of magic. The circle's portal can't be entered until the final area exists.

Our own lore throughout: nothing taken from other people's books, films or games.

## Where the built part is described

The owner's decisions (2026-12-16 and 17) keep their numbers, as code and notes name them.

| Decisions | What | Where |
| --- | --- | --- |
| 5, 6 | Waking in bed, Garrick's lines | [the Way Inn](design/way-inn.md), "Waking after dying" |
| 7, 9, 11, 25, 28 | Dark gates, their recovery, the next to go dark, winners | [worlds](design/worlds.md), "World Gates" |
| 7, 21 | How gates look, whole and broken | [looks and sound](design/looks-sound.md), "Broken gates" |
| 8, 9, 30, 31 | Void guards | [mobs](design/mobs.md), "Dark gates' guards" |
| 10, 13 | Runes, and learning them from gates | [worlds](design/worlds.md), "World Gates"; [characters](design/characters.md), "Skills" |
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

## Runes: the owner's design, still to build

Settled 2026-12-25 and 26, and all of it the owner's decisions (owner) unless marked (Claude): those are suggestions the owner accepted or didn't object to, and first guesses that may be tuned.

### The order of building

One PR each. 3 to 11 go in order, though 6 may go beside 3 to 5; 12 to 16 go in any order after 11, 16 last if it can.

| PR | What |
| --- | --- |
| 2 | Learning runes as hidden skills (built), and this design |
| 3 | The inn's lower floor |
| 4 | The circle and its portal |
| 5 | Garrick's rumours; the eight-rune address removed |
| 6 | Rules of inscriptions, in shared code (built: [inscription](shared/inscription.md)) |
| 7 | Inscriptions kept by the server, drawn, erased |
| 8 | The writing panel, tools, empowering, practice, journal |
| 9 | Doing words with things |
| 10 | Every When and Ending, and links |
| 11 | The 20 things alone, and the doing words alone |
| 12 | Rune stones |
| 13 | Rune gates |
| 14 | Runes on loose things, and inlay |
| 15 | Magical traps, rune locks and old inscriptions |
| 16 | Writing in the air; a last check of documents and wiki |

**Players' pages** say how to learn, write and erase runes and what they are written in, and that they are based on real old words, adjusted for the game's story. They don't say what each one does, and never mention rune gates. **Not planned here:** runes on worn or held equipment (a future Enchanting craft), working stone (masonry, `design/crafting.md`), and the Stewards' lore of how gates work inside the inn.

### Learning runes

Built: runes as hidden skills, what a relit gate gives, and old saves' runes at 50% ([characters](design/characters.md), "Skills"; [worlds](design/worlds.md), "World Gates"). Still to build:

- The runes stay off the Skills page, perhaps until after the big bad is beaten.
- **Beyond 75% takes writing.** Only practice (writing, disarming) flows up to the parent, Runes, by the tree's usual halving.
- **Rune stones:** 25 points each, never past 50%, once per character per stone. So two different stones teach a rune.
- Percentages are never shown as numbers.
- Some quests may teach a rune too.
- Companions don't light runes in the circle.

**How a rune looks by what you know** (writing panel, circle, anywhere they are offered):

| Skill | Look |
| --- | --- |
| 0% | Not shown at all in the panel; only cut in the stone in the circle |
| 1 to 49% | A hollow outline that glows a little more as you learn; can't be chosen |
| 50% and over | A clear jump: solid bright gold |

Told apart by shape as well as colour (Claude).

### The lower floor

- 41 × 50 cells, exactly the inn's outline. Stairs go down from the empty corner of the kitchen (`STAIR_DOWN_CORNER`), always open.
- From the north: common room, hall, 2 bunk rooms, 2 stores, wash room and linen.
- **The circle's room** is 21 across, in the middle, with walls 3 cells thick and one entrance, from the north. A corridor 2 wide runs all the way round it.
- **11 private rooms** off the corridor's outer side. West: three cooks', and one made-up empty room (for Garrick's successor). East: four waiters'. South: a barkeep's, Garrick's (his bed has never been slept in), a barkeep's. Cleaners sleep in the bunks. No staff are ever seen there.
- **One copy per group**, like the inn's own instances: only members of the same group share one. Leaving the group puts you at the top of the stairs. No fighting. Things left behind go when the last person leaves.

### The circle and the portal

- Marble like the gates', burnt and cracked until the character has won, lit only by its runes.
- 32 runes in two true rings, placed by angle, feet to the centre: **inner 12 the doing words, outer 20 the things**. Radii 3:5 (about 4.95 and 7.85 cells), which spaces both rings equally.
- A rune is lit if anyone in the room knows it, or anyone already through the portal. A partly known one glimmers and doesn't count. If someone leaves and a rune goes out with them, the portal closes to whoever hasn't gone through.
- **With all 32 lit, a portal with no gate round it opens in the centre. It can't be entered yet:** it blocks movement and routes, with no message, until the final area exists.
- **The group's leader decides** how the circle looks and, later, where the portal leads, by whether the leader has won. Members coming and going can't switch it back and forth, and changing leader is a deliberate act. Winning repairs the circle.

Once the final area exists:

- The portal leads there, or for a winner to Garrick, now master of the gates. Coming back needs no runes lit: a portal appears in the centre. Going in again does need them.
- **Everyone who finishes the final area wins,** however few runes they knew.
- **Dying in the final area** wakes one in bed at the inn, as anywhere else. One can go down and rejoin the group if the circle is lit again, by those still inside and those back in the room. After one death that is no trouble; after several, enough of the dead must get back first.

### Garrick

- "The Broken Gates" no longer says that a rune is gained. He passes on rumours: others have come back through broken gates, which then healed themselves. The words must still hint at crossing back *before* the gate has healed, or players miss the hour.
- After a first rune he can be asked again: feelings he doesn't truly remember, and a pointer to the lower floor. In hindsight, he is more than he appears.
- The Astrolabe keeps dialling World Gates, to choose where one steps out. Its longer eight-rune address (decision 20, built) goes, and it never dials a rune gate.

### Rune magic

- **A second kind of magic, costing time and not Mana.** It is for magical traps, transport and longer-lasting effects, not flashy combat, though it can be used in a fight if prepared. A spell acts now, on a target; a rune waits on a place or thing until something sets it off.
- Each rune is one word, from its real Old English name. Its place in the inscription decides its job.
- **Locks and traps** (decision 27; magical traps, `design/places.md`) are ordinary uses of it.

### The language

**When → Do → With (one or two) → Ending.** One to five runes. Only the Do is needed.

- 12 runes are **doing words**, 20 are **things**. Each doing word can be a When, a Do or an Ending; each thing a When, a With, or stand alone.
- Reading it: a thing first is the When. If the first two are both doing words, the first is the When. If only the first is, it is the Do. After the Do come one or two things, then perhaps a doing word as the Ending.
- With no When it works all the time. One rune alone does something weaker of its own.
- One that can't be read does nothing.

#### Doing words

| Rune | As the When | As the Do (alone: the same, weaker) | As the Ending |
| --- | --- | --- | --- |
| os | A loud noise | Says the words its writer gave it | Also tells its writer |
| rad | Something is taken off it | Pushes | The effect goes with them when they leave |
| gyfu | Something is laid on it | Grants the thing's good side | Only whoever set it off |
| wynn | No fighting nearby | Calms creatures (nothing to players) | Never kills |
| nyd | Someone under a quarter of their Health | Holds still | Goes on while they stay |
| ger | Once a minute | Slows creatures and decay | 5 seconds later |
| peorð | Half the time | Does another doing word at random | Someone random nearby |
| eolh | A blow struck nearby | Lets nothing in, anything out (see below) | Spares its writer and their group |
| tiw | Someone looks at it | Points to the nearest such thing | Its writer's nearest enemy |
| eþel | Its writer comes back | Sends back to where they came in (see below) | Ready again in half the time |
| dæg | Daybreak | Shows what is hidden | Leaves them glowing |
| cweorð | Another inscription goes off nearby | Looses the thing as harm | Sets off other inscriptions in range (see below) |

#### Things

| Rune | As the When | With a doing word | Alone |
| --- | --- | --- | --- |
| cen | Fire reaches it | Fire | Warmth (for a future temperature) |
| hægl | Rain, hail or snow falls | A blow from above; knocks down | A patter of noise |
| is | It freezes | Cold, slowing | Cold |
| sigel | Sun is on it | Light | A lamp's light |
| lagu | Water reaches it | Wets, puts out fires | A damp patch |
| ear | Something dies nearby | Weight: pins, brings down flyers | Keeps solids from rotting; maturing still allowed |
| stan | Something over 100 kg | Hardness | Strengthens what isn't organic (in every block of ancient castles, towers and prisons) |
| feoh | Livestock or a companion | Only them | Draws herbivores |
| ur | A wild beast | Only them | Keeps predators off |
| eh | Someone running | Speed | Slightly quicker steps |
| mann | A person | Only people | Shows who last stood there |
| ing | Its writer or their group | Only them | Glows for them alone |
| ior | Someone sneaking | Hiding | Routes go round it (see below) |
| þorn | A door, lid or lever is touched | Piercing, bleeding | Thorns grow in the cell over a game day, and regrow; no resources from them |
| eoh | Someone poisoned or cursed | Poison | Keeps insects off |
| beorc | A plant is picked or cut | Healing | Strengthens what is organic |
| ac | It is struck | Lasts twice as long | Whoever stands there can't be pushed or knocked down |
| yr | A shot or thrown thing hits it | A shot, up to 8 cells | Ranged attacks from the cell: spread halved, +10% harm |
| gar | Someone with a weapon drawn | Along a line | Melee from the cell: critical chance doubled, +10% harm |
| calc | A drink is poured on it | Everyone within 2 cells | Keeps liquids from rotting |

#### Rules for all of them

- **An area is 10 cells** round the inscription, unless its row says otherwise. Repeats stretch it.
- **Rune magic affects everyone** unless the inscription says otherwise.
- **Copies side by side don't add up:** the strongest counts.
- **A player's rune harm never takes another player below 1 Health.** Holding, slowing and fear are resisted by contest (Claude).
- Rune harm belongs to its writer, as a trap's does. "Its writer's group" means the group as it is now, not when it was written.
- They act only when a player is near, but wear in real time.
- Strengths of effects are first guesses for the PR that builds them, near the like spell or trap, listed for the owner in its description and marked as Claude's.

**eolh** makes a ring round itself, not a wall.
- Inside the ring nothing pushes. Crossing it inwards, you go at a quarter of sneaking pace and are pushed back at half that, so you gain an eighth: very slow, but you always get there in the end.
- Attacking uses up your movement, so you slide back out.
- A missile coming in loses about 90% of its speed and drops in the ring, to be picked up by anyone.
- A missile going out is not stopped: it is thrown outward, much faster and turned by the angle it crosses at, so it is an almost certain miss that flies further than usual.
- Spells pass both ways. Defence against magic is magic's business.

**eþel** remembers where each creature came into its range, and sends it back there when set off.
- Going out of range forgets it, by any means, teleports included. Coming in remembers again.
- Someone inside when it is written, or who logs in or arrives inside it, is remembered where they are. If that spot is blocked now, the nearest free one.
- Alone, it does that to whoever steps on it.

**cweorð as the Ending** sets off others within range whatever their own When, or, if it has been linked by lines like a trap's, only those. Links use the trap rules (`shared::trap`'s `link.rs`): 5 cells, half a second a step, at most 8 in a chain, each once.

**ior alone** makes routes go round it, for everyone, its writer included. The movement buttons and keys, or clicking the very spot, ignore it. One copy is enough to steer past Search's touching distance; more copies steer further.
- The client finds its own routes, so the server must not tell it where ior is. Instead, as a clicked journey comes near, the server sends a **suggested way round**: a few points. The client checks them by its own rules and takes them, or not.
- The same message is used for ordinary reasons too, such as a way that is blocked, so receiving one proves nothing. It says nothing of why.
- With no way round, or if the spot itself was clicked, nothing is sent.
- Mobs' routes are the server's, so for them it is a cost.

#### Spaces and repeats

- **A single space**, drawn as a dot, breaks the sentence, except in the fourth place of 6 to 8 runes (after three): then it is an address (see Rune gates).
- **A double space**, a double dot, with the same set written again, repeats it for more power, range and duration. Always in a circle. Up to 4 repeats, so 5 sets. Each grows by the square root of the number of sets; strain grows with the number itself (Claude).
- An address may be repeated in a circle. It does nothing more.
- **Feedback, never in words:** after writing and before empowering, a glow runs along the runes and dies where the sentence breaks. At a space in the fourth place it pulses in another way: a hint that spaces can do something else.

### Materials

Runes must be **in** a material. Each time one works it tries to heal what is round it, and tears it apart instead: paper burns, cloth unravels, wood splinters, stone cracks. Waiting wears it too, slowly. Better material lasts longer, and empowering, the last step, breaks one too weak.

**Life** = 2 real days × (hardness ÷ 10)² × toughness ÷ 100. **Each use** costs 2 days × strain. **Strain** = runes ÷ 3 × sets. Stone only scratched has a twentieth. Hardness and toughness are `shared::durability`'s (all Claude's numbers).

| Material | Lasts | Or uses, for 3 runes |
| --- | --- | --- |
| Dirt | about 7 minutes | 1 |
| Paper | 2 days | 1 |
| Wood | 12 days | 6 |
| Stone, scratched | 3½ days | 1 or 2 |
| Stone, cut | 72 days | 36 |
| Steel | 200 days | 100 |
| Mithril | 450 days | 225 |

**Inlay** in stone or metal multiplies both: iron 10, copper 20, silver 50, gold 100. Mithril marble inlaid with gold is as good as for ever, and strengthens the runes.

### Writing

- 10 seconds a rune at 50%, falling to 5 at 100%. Cutting takes longer (first guess).
- Only known runes. Combining them is the player's own knowledge.

| In | With |
| --- | --- |
| Dirt | A finger, or almost anything in the hand |
| Paper | Pen and ink |
| Wood | A knife, or a chisel (faster with a hammer) |
| Stone, scratched | Anything sharp and harder than the stone (`durability`'s hardness); an athame is made for it and gets a bonus |
| Stone, cut | Hammer and chisel together; impossible without the hammer |

- **Reading:** anyone sees an inscription and its letters. Only knowing the runes tells what it means and lets one empower it.
- **A known rune's tooltip gives its whole row** of the tables above, with the effect it would have in the place being filled picked out, and the others still shown. It must work by touch.
- **A journal** keeps each sentence you have made work, to write again.
- **Practice:** about 1.6 a second of writing, more in harder materials. A quarter when it is empowered and the rest the first time it does something, so a field of dirt runes teaches little. Disarming: each rune in the trap has its own 50% chance of giving some (amounts Claude).
- **Erasing** by anyone with a tool that would do: 2 seconds for dirt, 10 for wood, 30 for cut stone, 5 minutes for inlay. All but dirt make noise (Claude).
- **No limits** on how many a player has, or where. Towns may get guards or rules later. The server keeps each one's writer, so staff can see it and count them. Players aren't told who wrote one, other than by mann, os and ing.
- **os's words** follow chat's limits and checks.
- **In The Way Inn and the Hall** nothing can be written or empowered: going through the motions does nothing, not even the glow. A runed thing carried in sleeps, neither working nor wearing.

### Rune gates: a secret

- An address is 6 to 8 runes with a space after the third. **Two identical ones existing at once lock together** as a pair. No third can join. When either ends, the other can pair again.
- They must be marked on the place itself: never on an item, never in the air.
- **World Gates are such pairs already:** one code names both the Hall's end and the planet's, and their material can't be broken, so they are permanent. Their codes are taken (3 + 4 runes, one in eight): copying one does nothing.
- **The clue is on every gate:** its address has a dot after the third rune.
- So a clever player can keep one end as a "recall" address and write the other wherever they are, at the risk that someone else pairs with it first, or that it has faded.
- **Anything that steps on one goes through:** players, companions, monsters. World Gates stay closed to mobs, as built.
- Animals avoid a rune gate unless angry and following someone. Intelligent mobs decide for themselves and their friends.
- Pairs are the server's, not a world's, so they join planets.
- A mob left on the far side follows the ordinary rules there, despawning included. An intelligent one may go back; an animal takes up ordinary life.
- **Nothing in the game or the wiki says any of this**, only the gates themselves. Don't mention it in release notes.

### Rune stones

- Ancient standing stones, each with one rune in a far better and more lasting material than a player's work. Trying to take or carve one destroys it.
- Its rune's *alone* effect works round it, as a hint, and it can be studied from the next cell.
- Studied once by each character, staying for everyone else.
- They stand in deep places, and in the wilderness as hidden places for runes that make no sense underground (feoh, ur, þorn).
- A broken one comes back by the ordinary rules of its place: the wilderness's hour with nobody near. Sites have no such rule today, so the same hour is used (Claude).
- How common they are is a first guess for its PR.

### Writing in the air

- Needs 100% in Runes **and** in every rune written.
- Air closes again at once, so only instant effects: light a fire, a very minor heal. At most 3 runes, about a tenth of the strength, no When, nothing lasting, no addresses (Claude). A look of its own, taken from no film.

## How it sits on what exists

- **To remove, once the circle is built:** the longer address, in `shared/src/rune/beyond.rs` and `tries.rs`, `server/src/dark_gates/beyond.rs` with its part of `store.rs` and of `storage/gate_saves.rs`, `client/src/astrolabe/panel/longer.rs`, and their messages. The Astrolabe's ordinary dialling stays.
- **To use again:** `rune::teach` and `Skills::give` (`shared/src/skill/give.rs`) for rune stones, `KnownRunes::of` for what is known, `hall::RUNE_STROKES` for drawing runes, broken gates' burnt look (`client/src/hall_view/`), and `inn::spots::STAIR_DOWN_CORNER`, kept clear for the stairs.
- **Winning** is `EndgameSave::won`, set only by `Client::set_won`; everything that depends on it goes by `Client::past_dark_gates`, which counts the group.
- **Per viewer** (`Mob::seen_by`, `design/way-inn.md`): already shows a personal Garrick to a new character alone. The winner's successor, and Garrick missing for them, are the same rule turned round: each instance's innkeeper seen by those who haven't won, a successor by those who have.
- **Garrick's chain** (`shared/tutorial.md`): the endgame's own quests would be more `InnQuest`s beside the chain, as `InnQuest::BrokenGates` is, or a chain of their own.
- **Death** (server `sites/killed.rs`, `sites/inn/waking.rs`): in the final battle, Hard's drop goes into the own room's chest, as it does already for a death on the world map, in the Hall or in the inn.
- **Instancing** (`design/quests.md`, `design/social.md`): quest dungeons are one copy per character, shared by group mates inside, reset an hour after leaving; The Way Inn's instances join a mate's. The inn's lower floor and the final area follow the same pattern.
- **Scaling with a group:** group size is `HOW_GROUP_SIZE` (6 by default); fights scale in quarters of a player (`shared::dark_gate::companion_quarters`).
- **Stories** (`shared/story.md`): bosses get names and epithets from seeds (`Boss::new`); a void boss can be named the same way, and is made with `Spawn::make_boss`, which needs no quest. The Stewards' story is fixed lore, more like the tutorial's words than a generated `Story`.
- **Void dragons** look right in all three forms, and as bosses. A void dragon or a boss never sleeps and has no hoard (`Spawn::has_hoard`), so one stands guard as other void creatures do.
- **Void creatures** leave nothing to loot or butcher (owner), so anything one of their bosses should give has to come some other way.

## Open questions

For the next talks with the owner:

- **The final area:** the journey's rules, the big bad itself, and how it scales.
- **Story beats:** how the Stewards' story is told.
- **Death:** where a death outside the loop's reach leaves you (a dead group mate's body, say), and whether Easy, Normal and Hard differ in the bed return beyond what Hard drops.
- **Afterwards:** where Garrick is visited and what he offers, his farewell, and what the winners' inn looks like with the successor.
