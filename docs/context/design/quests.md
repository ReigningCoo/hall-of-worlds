# Quests

What quests are, who gives them, how they are generated and told, standing with towns, quest items and dungeons, the Quest Log, and how much of the endgame story is decided.

See also: [places](places.md) (towns and sites), [way-inn](way-inn.md) (Garrick's tutorial quests), [social](social.md) (groups and escorts), [characters](characters.md) (alignment and skills), [items](items.md) (coins and values), [worlds](worlds.md) (gates and the Hall), [interface](interface.md).

## Generation

- A town's quests come from the town's own secret seed, so they are the same for everyone. Only the server works them out. Clients are sent offers, the log, markers and progress, and the server checks every step.
- A quest is kept by an id saying whose it is (town, giver, place in the chain, or day) and made again from the seed when needed. Saves hold only ids and counts.
- **Hooks keep quests from interfering.** Each poi offers hooks: a boss, a unique item, someone lost, kills of a kind, parts to collect, somewhere to explore or visit. The boss, the item and the lost one belong to one town's quest only, picked by a hash of the poi and the hook, so a town can decide its own quests without generating anyone else's. Kills, collecting, exploring and visiting may be shared.
- What a poi's boss, item and counted kind are comes from that poi's own seed, so every town and the site agree.
- Targets lie within a reach that grows with the town: 3 chunks for a hamlet, 4 for a village, 6 for a town and 7 for a city. Dailies reach half as far. Nearer places are likelier.
- **Anything added to generation later is rolled from a seed of its own**, after the rest. Otherwise every quest already in someone's log would change.

## Givers and talking

- Givers are town buildings. Nobody is inside, so the door is the person: clicking or tapping it opens a talk panel named for them ("Mara Tull, baker"). A shop's panel has a Trade button, and an Inn's or Tavern's a Hirelings tab. Only The Way Inn's folk are talked to in person.
- 30% of houses have a quest giver and every other building does. Of those others, 10% to 40% have a second, more in larger towns. Inns always give a daily, and so do a quarter of the other buildings that aren't houses. Townsfolk are human until towns have peoples of their own.
- A giver offers one quest of their chain at a time (owner), with dailies and bounties beside it. Chains are 1 to 3 quests long, 1 or 2 in hamlets, and a quest shows its part after its name ("[1/3]").
- The player chooses whether to accept. Accepting names and reveals the places the quest sends them to.

**Markers.** A giver has one marker over their door, the first of these that applies (owner):

| Marker | Means |
| --- | --- |
| Coloured "?" | Ready to hand in |
| Grey "?" | Taken and not finished |
| Coloured "!" | On offer |
| Grey "!" | Something is here, but not for you yet |

Normal quests are yellow, dailies blue and artifact quests orange. Talking to a giver with a grey "!" gives a hint in their own words and never a number: "Folk round here don't know you yet". The markers are signs in the 3D view that always face the camera, show through walls and never get too small to read.

## Steps and goals

- Steps form a graph: in series, in parallel or both (owner). About a third of quests get a second step. Every quest has a name, every step a few words with a count ("Slay kobolds 2/6"), and going back to the giver follows all of them.
- **Slay** counts a kind of creature at a place. If too few are left, up to 8 more arrive each time someone on the step does. The extras carry nothing, so they can't be farmed.
- **Explore** means reaching a site's deepest level, and **Visit** getting to a place.
- **Find** is for a unique item, and **Deliver** for carrying a parcel to a neighbouring town.
- **Gather** names one herb that grows wild near the town and that its shops couldn't stock, so it can't simply be bought there. Ordinary herbs of that kind count, wherever they came from, so the count can also go down. Taking the quest teaches the herb's name. A quarter ask for a rarer herb and pay half as much again for each step of rarity. Handing in takes the poorest first.
- **Collect** wants parts of a creature that its body really has ("kobold scales").
- **Escort** brings someone home. They wait on their site's deepest level, where everyone can see them, and only there can they be killed, which fails the quest. Once met they travel as a companion, with rules in [social](social.md). On the world map, the pair go at the slower one's pace.

## Standing with a town

Standing is kept per character per town. All these numbers are first guesses.

| Tier | Points |
| --- | --- |
| Stranger | 0 |
| Known | 15 |
| Trusted | 30 |
| Honoured | 75 |
| Champion | 150 |

- A quest is worth 15 points and a daily 5.
- Helpful acts are worth less: 1 for a hostile creature killed within the town's reach, 1 for each thing traded at its shops, 2 for a gift other than coins to its beggar. Together they only ever make a character Known, so real standing comes from quests.
- Two things go past Known, because they cost money: coins to beggars (1 point per 10 copper, at most 3 points a day) and tips to shops (1 point per 1,000 copper).
- Standing also moves shop prices: see [items](items.md).

**What standing opens.** Only a few first quests are open to a stranger: 2 in a hamlet, 3 in a village or town, 4 in a city. The others need Known, Trusted or (in towns and cities) Honoured, and each later part of a chain needs one tier more, up to Honoured. Quests two or more tiers beyond a character's standing aren't shown at all (owner), so a newcomer isn't faced with a wall of grey.

## Quests that need other quests

- A quarter of first quests need another giver's first quest done, and say so: "I heard you helped Mara Tull". This goes one deep only and can never form a circle.
- **Between towns**, a quest may only need one from a smaller town joined by road (owner). Each smaller town has one feeder quest, a delivery to a larger neighbour. So needs run from city to town to village to hamlet, at most four deep, and no town's quests need another's worked out first.
- 6% of quests outside hamlets wait for one of the world's moons to be up. This need is hidden, and the giver only hints at it ("Come back when the blue moon is in the sky"). 30% of gathering quests need herbalism to be known, hinted at in the same way.

## Alignment

Alignment itself is in [characters](characters.md). For quests:

- 8% of chains outside hamlets are dark (murder, revenge, theft, framing, silencing). They are only for characters in the Evil band, and are hidden entirely from everyone else: no grey "!", no hint (owner). Nothing a client is sent gives alignment away.
- Handing in moves it: a rescue +20, an escort +15, other help +5, a dark quest −20.

## Limits, failing and rewards

- Quest lists are per planet (owner), 20 at a time, dailies included.
- Failing or abandoning wipes the progress and every quest item, wherever it is, so nothing can be restarted nearly done. The quest can be taken again after an hour of real time.
- Abandoning is refused in a fight in that quest's own dungeon, as it takes the player out of it, and they are told why (owner).
- What fails a quest today: an escortee killed or gone home, and a bounty cleared by someone else.
- **Dailies:** the one on offer is the current UTC day's, the same for everyone. A giver offers the next one 24 hours after the last was handed in. An accepted daily is kept until done, because players don't always control their time (owner).
- **Coins** depend on the town's size (from 30 to 120 copper before anything else, first guess), the work, the distance and the place in the chain. Dailies pay half.
- 20% of quests promise something extra: an item, training or a favour. Of these only recipe scrolls are given so far, which is to change: see the end of this page.
- Rewards are all or nothing and go only into the inventory, never into the hands or onto the ground (owner). Without room, the quest waits at "?" and the giver says why.
- What a prize is comes from the character and the quest, so it is the same however often they try to hand in. Otherwise a player could keep trying for a better one.

## Quest items and bosses

- **Items are per character, mobs are shared by everyone** (owner). Nobody can take a quest item from anyone, and anyone can help with a fight.
- A quest item is an ordinary item with a tag naming its quest. It is worth nothing and can't be sold, traded, given or put in furniture. Dropping one destroys it, after asking. It vanishes when its quest ends.
- A delivery's parcel is handed over on accepting, which is refused without room for it.
- A **unique item** lies in its site for each character separately, always in the same place. It isn't among the shared things on the ground.
- **Collected parts** go straight into the pack of each quester who shared in the kill. Nobody else's loot changes. A part with no room for it is lost and doesn't count.
- A character without the quest sees a red "!" over a boss or a unique item. Dealing with it early is remembered, and its giver then offers the quest with that step done.
- **Bosses** stand on their site's deepest level. They come in four tiers: Uncommon (50%), Rare (30%), Epic (15%) and Legendary (5%). How much harder that makes them is in [mobs.md](mobs.md). They glow in their tier's colour outside the usual black outline, and are named when pointed at.
- A dead boss comes back whenever someone arrives who still needs it or has never dealt with it. Every quester who shared in the kill gets it. Bosses, slay kills, items and people to escort are the same whether a place is entered from the world map or walked into from the wilderness. A site with one level has that as its deepest.

## Quest dungeons

- Some quests make a dungeon of their own. Cellars lie under the giver's building and are entered from the talk panel: 10% of normal quests and 60% of dailies. Hidden ways down are for 8% of normal quests in towns and cities. They have at least two levels, lie within 3 chunks in a chunk with no poi of its own (each of a town's in a different one, where there is land for it), and are shown to the quester alone.
- Each character has their own copy. Group mates share one: going in while a mate is inside joins theirs, a kill there counts for every mate on that level with the quest, and it is kept until all have left. Copies go with their quest or their character: any left behind is removed when its world next opens.
- A copy resets an hour after leaving. That wipes partial counts and quest items found inside, and keeps finished steps. Logging out inside keeps it with no timer running (owner).
- On every level but the deepest, the door that cuts off the way down is locked, if there is one. One of the creatures on the near side carries the key.

## Bounties and artifact lines

- **Bandit camps:** every town in reach of a camp offers a bounty on its band. Each town puts up 250 copper a bandit (first guess), and what they pool is the same from each, so a camp near two towns pays twice. It needs no standing. Only one clearing counts: the camp is then gone for good, whoever shared in the last kill has the step done, and everyone else's bounty on it fails.
- **Artifact lines:** one giver in each city has a line of 5 to 7 quests round the city's road neighbours, each needing Honoured. The last is a hidden dungeon of 4 or 5 levels. Half of cities end in the planet's set item and the rest in an artifact.
- Each planet has one set item, fixed by the planet's seed so that players can find out what they are aiming for. A character can have it once, and another line then gives an artifact.

## How stories are told

- The server sends a story as data: reason, cast, facts, beats and a seed used only for text. The client writes it in the player's language, from language files. The server never renders text, so wordings can change without anything falling out of step.
- **Facts are values and never words** (Grandmother, West, a day away). Each language has its own phrase for each. Proper names are never translated. Pronouns follow gender, with Neutral as the third form.
- **Beats** are pieces of plot, each chosen only when everything it needs is certain. Each has five English wordings, picked by a hash of the text seed and the message, so languages needn't have the same number.
- There are eight reasons for asking: rumour, family, a neighbour feud, a lost pet, a debt or trade, a threat, grief and learning.
- A story is up to three paragraphs, and shorter for a daily: the hook and what happened, what went wrong, then what is asked and why it matters. It names the real reward. Dark quests always have a dark beat.
- Givers tell what they know before a quest is accepted, but may lie. A lie is only ever about the errand, and the truth comes out on handing in.
- A chain keeps one cast throughout. People belong to households with a family name, and lost animals have names of their own.
- **No text is written live by a model** (owner). Wordings are written beforehand and reviewed by the owner, so the text is the same every time.

## The Quest Log and tracking

- The Quest Log (L) is a moving panel. It covers every planet the character has quested on, the present one first and called "Here", each named by the runes of its first World Gate. Quests are grouped as active, completed and failed. The Way Inn's tutorial comes first on any planet.
- A quest can be tracked, one per planet. If none is chosen, the newest is. Abandoning takes two presses. A step's place opens on the full map.
- The tracked quest shows under the minimap with the objectives that can be done now, then "Return to...".
- Each of those has a dot on the maps, or an arrow at the edge. On the world map it marks the place. On a level the server places the dots, and only from what the character may know: remembered stairs, the giver's door, a boss or item already seen.
- In the Hall, a gate to a planet with quests under way has a "!", or a "?" if one is ready.

## The endgame story

Something wants to take over the Hall. The whole plan, with every decision, is in [endgame](../endgame.md). The shape is decided, and the first part, up to dialling an address beyond the Hall, is built.

- **Dark gates** are shared by everyone on a server. One gate on each planet is dark, guarded on the planet side by void creatures and a boss. It is relit from there over about an hour, and 24 hours later another on that planet goes dark. Their state is kept outside any planet's data, because the Hall and the planet both read it.
- **The lore** (owner): the Stewards, a vanished order, built the Hall and kept the inn, and now the Hall is failing. It is our own throughout.
- **The first sight of a dark gate** begins the quest to ask Garrick about it (owner), in the Hall, on a planet or in the Astrolabe's crystal.
- **The story is personal.** A character's victory rewinds the threat for them alone, as a time loop, and the shared world never changes under anyone. Winners still see a dark gate's marble damaged, but it works for them (owner): a clue that something is still going on, never a block. Dying is part of the loop: see [the Way Inn](way-inn.md).
- **Runes are knowledge**, not items: they can't be traded, dropped or lost. One is learnt by crossing back through a gate during its hour of recovery, and a little of the others in its address. Known and unknown runes are drawn differently everywhere.
- **The Astrolabe** in The Way Inn's foyer sets where one steps out onto the Hall (built, with the panel for choosing). A character who knows all eight runes of the one address beyond the Hall can dial it, and something answers.
- **Together:** a group's members may each be at a different stage (owner), and it sees broken gates and void creatures while any of them hasn't finished the story. Void creatures go further: if anyone near could see them they are there for everyone near, so that strangers can help each other (owner).

All of the above is in the game, except that only the debug menu makes a character a winner. The places beyond the Hall, the last fight and the enemy itself are not designed.

## Decided, not built

- The other items quests promise, really given. Training and favours are not to be offered until they exist (owner).
- Quests failing by a time limit or by a giver's own condition.
- More ways of doing a step, so that no skill shuts anyone out: taming or carrying the lost dog, intimidating, and later tracking, persuading, lockpicking and deciphering. Quests already carry some of these as data, but nothing acts on them.
- Twists and moral choices in later parts of chains, which may move alignment (betraying a quest −30). They need quests to be able to ask the player to choose.
- Beats about the season and the weather, only in quests with bigger rewards.
- Wells and lofts as ways into quest dungeons, secret doors between stages, keys given by the giver, and stage bosses.
- Names for set items, and separate pictures for keepsakes and creatures' parts.
- Given names that follow gender, more kinds of pets in stories, and translating the English parts of town names.

## Where to look

- Generation, needs, rewards, dungeons: [shared quest](../shared/quest.md)
- Stories and words: [shared story](../shared/story.md), [shared lang](../shared/lang.md); the plots they come from: [research on story plots](../research-story-plots.md)
- Alignment: [shared alignment](../shared/alignment.md)
- Progress, bosses, items, escorts on the server: [server](../server/server.md)
- On screen: [talk](../client/talk.md), [quests and markers](../client/quests.md), [quest log](../client/quest_log.md), [tracked quest](../client/tracked_quest.md), [minimap](../client/minimap.md)
- The endgame: [endgame](../endgame.md)
- Players' pages: [bandits](../../bandits.md), [controls](../../controls.md)
