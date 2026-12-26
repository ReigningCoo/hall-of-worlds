# Social

How players talk, group up, mark the map, and travel with companions: pets, hirelings and people they escort.

See also: [way-inn](way-inn.md) (own rooms), [quests](quests.md) (escort quests and shared dungeons), [items](items.md) (trading), [mobs](mobs.md) (how creatures decide what to do), [crafting](crafting.md), [magic](magic.md) (spellbooks), [interface](interface.md).

## Chat

- There is one Global channel for everyone on the server, private tells, and a Group tab. Each conversation has its own tab with a dot for unread lines, and Global can't be closed. The panel can be moved and resized.
- Enter opens the box and `/` starts a command: `/tell` (`/t`, `/w`), `/r` to reply, `/me`, `/say` (`/s`), `/trade`, `/group`, `/g`, `/claim` and `/help`. Tab completes commands and names.
- A line is at most 256 characters, with an item counting as one, and a player may send 5 lines in 5 seconds. The server checks every line, and refuses Moderated and Banned accounts.
- A name's colour says where its owner is from where you are: green on the same planet, blue in the Hall or the inn, orange elsewhere.
- **Items in chat are snapshots** (owner): the sender must be carrying the item, and everyone sees it as it was when sent. The server keeps the last 4,096 in memory.
- The server's own lines are sent as ids and values, and the client words them.
- **Privacy:** chat is logged only as who spoke, by ids and never by name, and never with the words. Nothing is kept between sessions. The client keeps 500 lines a tab.
- **Claiming a new server** is done only by `/claim` with its code. A wrong code, a claim that isn't open and having no account all answer "Command not known", so nobody can learn whether a claim is open. A code typed is never kept in the box's history.

## Groups

Always called a group and never a party (owner).

- Whoever invites first leads. The leader invites, cancels invites, removes members and promotes another member who is online. Anyone may leave. It is done from the Group panel (G) or with `/group`.
- At most 6 to a group, set per server by `HOW_GROUP_SIZE` (at least 2). **Waiting invites count** (owner), so a group can never be overfilled.
- The one invited sees Allow or Deny. An invite lapses after 60 seconds or when either side logs out. Someone already in a group can't be invited.
- A member who logs out stays, greyed. If it was the leader, the next member online leads.
- **Groups are kept in memory only.** One ends when no member is online, when the server restarts, or when one member is left with no invites waiting.

**What a group does:**

- Members are listed down the left with a picture, Health, Mana and effects, wherever they are. On the same map each has a purple dot (first guess).
- A spell's Friend means the group and their companions, and nobody else. Other players are neutral to it.
- Members share an instance of The Way Inn when it has room, and copies of quest dungeons.
- A trap one finds is known to all of them who are online.

## Companions

Pets, hirelings and escortees are one thing underneath: an owned mob, saved with its owner's character and not with a place. They follow across levels, sites and the world map, and log in and out with their owner. After a login or a change of planet they are made again at full Health, or knocked out if they were.

- To its owner a companion is kin, and to their group an ally. Their spells' Friend takes it in, nobody on its side harms it, and an owner can't attack their own.
- Everyone sees whose it is on pointing at it ("Brindle, Ana's wolf"). Owners see theirs down the left, under themselves, with teal dots on the maps.
- When a companion sees its owner sneaking, it sneaks too. Its footsteps are heard like anyone's.

**Knocked out, not killed** (owner). At 0 Health a companion lies where it fell and enemies leave it alone. It still comes along when its owner leaves. It gets up at a quarter of its Health, by healing or rest. It is then shaken, twice as easily frightened by harm, until it has seen no enemy for 20 seconds. The fearless never are.

**Stances** apply to every companion:

| Stance | What it does |
| --- | --- |
| Follow | Keeps within about 3 cells and fights what threatens you; hirelings and pets chase no more than 10 cells from you, or 20 for a hireling with a script that keeps its distance (first guesses) (the usual one) |
| Stay here | Holds its place, but still comes along to another level |
| Guard me | Fights only to defend you and your group; hirelings and pets chase no further than on Follow |
| Assist | Goes for whoever you harmed in the last 10 seconds |
| Free | Fights whatever its kind would |
| Passive | Never fights, and keeps from danger |

**How many:**

- Pets with you: the cube root of your Animals skill as a percentage, rounded down, and always at least 1. So 2 at 8%, 3 at 27% and 4 at 64%. Hirelings are the same from Leading, which is practised every 2 minutes while one is with you. Escortees count as hirelings.
- Pets and hirelings together are never more than the group size.
- **Hirelings take group slots** (owner), so players, waiting invites and every member's hirelings must fit in the group size. Someone whose hirelings don't fit can't accept an invite. Pets take none.
- You can own as many as can come with you plus those you have beds for at the inn. Hiring, buying or taming one more is refused.

## Companions at The Way Inn

Rooms, beds and buying a larger room are in [way-inn](way-inn.md). For companions:

- **Waiting:** in the Hall or the inn, everyone with you waits in your own room, with no bed needed and on full wages. They leave the floor in front of chests and wardrobes clear while there is other floor. They rejoin you on a planet.
- **Kept:** one told to stay there needs a bed (a hireling) or a Pet Basket (a pet), which Woodwork makes. A kept hireling takes half wage, from the coins in the room's chest first. They are called and left from anywhere in the inn, and only their owner sees them.
- Both kinds heal to full and stop being shaken. A paid hireling's morale moves back towards 60, 10 points a day (first guess).
- Hirelings there mend their own things, the worst first, with tools and materials from their pack or the room's chest. This runs on their owner's playtime.
- In your own room you can drag things straight between your inventory, the room's storage and what a companion wears or carries. Anywhere else, a companion's Character panel is only to look at.

## Giving, trading and locking

- Food, potions, recipe scrolls and spell scrolls are given by dropping them on a companion within 2 cells. Only hirelings read and learn. A pet eats only what its kind eats.
- The trade window works with your own hireling within 5 cells. They carry anything given, change into better gear, and what came off goes to your receive box.
- **Anything they hold can be asked for** (owner). Giving raises morale by its worth and taking lowers it by half as much (owner). They refuse a taking that would leave morale under 30 (first guess). Giving and taking in one trade are weighed together.
- A knocked-out hireling can also be looted without asking. Morale falls by the same worth, but never below 1, so they don't walk out on the spot.
- **Locked** items can't be sold or offered in a trade, and a companion never swaps one for something it thinks better. Whatever you make a companion wear is locked on. A dismissed hireling is first paid the share of coins it is owed, and stays if you can't pay it (owner). It hands back what you locked on them and keeps the rest.

## Pets

- Bought from the stable of any town's Inn, and not from Taverns: animals commonly kept in that land. A bought pet is never carried, and becomes your companion at once. You name it.
- **Tamed** in the wild with Tame: food it eats is held out for 3 seconds and used up. Only four-footed beasts, birds and snakes, never one that always attacks or is already owned, and only while it is unaware or calm.
- The chance is always between 5% and 95% (first guess): 40, plus the Taming check, plus a quarter of your Empathy over 100, less half its Will over 100. Its temper moves this (Friendly +20, Timid −10, Territorial −20), a hunter is −25, the young +30 and juveniles +15. A failure may scare it or turn it on you, and fighting back is then self-defence.
- A tamed animal keeps its age, gender and looks, and grows up with you.
- Pets fight by instinct, have no magic and no pay, and their morale stays at 100.
- **Tack:** a pet carries only in the one piece it wears: a collar with a pouch, panniers, or a saddle with bags for horses, camels and the like. Leatherwork makes them and stables sell them. The pet must be Small or larger.

**Tricks** are taught in 10-second sessions beside the pet, usually five or six to a trick at first and fewer with skill. One trick is done at a time. An animal can learn one trick for each 10 Intellect, from 1 to 4.

| Trick | What it does |
| --- | --- |
| Fetch coins | Brings coins it can see |
| Scout | Runs up to 15 cells ahead, then comes back and says what it saw |
| Search and track | Sniffs out traps and hidden doors, and tells of creatures it smells up to 16 cells off |
| Guard spot | Stays and fights anything within 4 cells |

## Hirelings

- Hired from the board at a town's Inn or Tavern, from the door's Hirelings tab. An Inn has 2 to 5 candidates by the town's size and a Tavern one fewer. The Way Inn has none.
- The board is new each world day and the same for everyone. Someone hired is gone from it until it changes, and this is saved with the world so a restart doesn't bring them back.
- **The job is decided first**, all seven equally likely: Archer, Guardian, Skirmisher, Berserker, Healer, Caster, Warder. A fighting job is given its weapon, and a spell job always knows spells of its kind. Re-rolling bodies until one suits doesn't work, because the playable peoples roll no weapons.
- Quality, from Poor to Legendary (half are Common), moves attributes by −10% to +20% and sets the wage: 10, 20, 40, 80, 160 or 320 copper a day (first guess).
- They may be offered a share of the coins found, 0, 10, 25 or 50%, for a lower wage. Everything else found is the player's.
- The first day is paid on hiring, then every game day played, from carried coins.

**Morale** runs from 0 to 100 and starts at 60. It moves a hireling's courage by half its distance from 60, and at 0 they leave with what they have. The numbers are first guesses.

| What happens | Morale |
| --- | --- |
| A missed wage | −20 |
| Left under a quarter Health | −2 every 30 seconds |
| Knocked out | −5, and up to −30 if their owner was holding back |
| Gifts | +10 for a day's wage in worth, up to 75; many small ones do what one large one does (owner) |
| A deed together: a fight won, a quest boss, a trap puzzle solved for the first time (owner), a quest handed in | Straight to 100 |

**Scripts** say how a hireling fights, and start as their job's. A script is a row of weights over the brains mobs already have (what to cast, how brave, how far to stray, whether to keep a distance), and not an AI of its own, so a new one is a new row of data. One a hireling lacks the means for is greyed with the reason. Switches beside it allow potions, spells and picking up coins, and tell them to hold their place.

**Skills and spells:** a hireling has a saved skill sheet, rolled from job and quality and practised by use. They have a spellbook of their own, starting with their job's spells and added to with spell scrolls, and their own recipe book.

**At work:** every crafting panel has a Worker list. A chosen hireling does the work instead of you with their own tools, materials and skills. What you put in the panel only shows them what to use. They walk to the bench on your level, and at the inn they work where they stand with carried tools. What they make goes into their pack, or your receive box. Work under way isn't saved.

## Escorts

The person or animal an escort quest is about joins as a quest hireling once met, within 2 cells.

- A free hireling slot is needed both to take the quest and to meet them.
- They won't leave their planet. At a World Gate they stay behind and wait there.
- They take no wage. Their patience is twice the way home, and at least 20 minutes of play. Past it, morale falls by 5 every 3 minutes (first guess), and gifts of coins raise it. At 0 they go home alone and the quest fails.
- They can't be dismissed, kept at the inn or looted, and are never saved: their time and morale are part of the quest's progress.

## Map marks

- Each character has their own marks on each planet: 10 icons in 8 colours, up to 100 placed by hand, on a black disc so they can't be mistaken for places or quests.
- They are placed on the full map only, for the world map and the wilderness, and never in a site or the Hall. The minimap shows them too, and the 3D world map lays them flat on the ground (owner).
- A pile a player starts in the wilderness is marked by itself in white. These marks don't count towards the 100 and go when the pile does. Mobs' drops and deaths make none.

## Decided, not built

- **Chat:** more channels (nearby, planet, Hall), `/ignore` and muting by moderators, history across sessions, a filter for bad language. The owner hasn't settled the details. A command for the role one is shown as is only an idea.
- **Riding and beasts of burden:** Carry and Ride as tricks, and mounts.
- **Dogs and cats**, once there are creature kinds for them.
- **Hirelings met by talking** to people out in the world.
- **Companions drawn on the world map.** Only the list down the left shows them there today.
- **A Sneaking skill for companions**, skill sheets for pets and escortees, and hirelings offered their own recipes in the panels.
- **Crafting panels' previews by the worker's skills:** they still show the player's own.
- **Companions in the endgame's scaled fights:** a pet counts as half a player and a hireling as three quarters. See the [endgame](../endgame.md).
- **Fighting other players** and what it does to alignment: undecided.

## Where to look

- Rules: [chat](../shared/chat.md), [group](../shared/group.md), [companion](../shared/companion.md), [pet](../shared/pet.md), [tack](../shared/tack.md), [spell scrolls](../shared/spell_scroll.md), [trade](../shared/trade.md), [map marks](../shared/map_mark.md)
- On screen: [chat](../client/chat.md), [group](../client/group.md), [companions](../client/companions.md), [trade](../client/trade.md), [map marks](../client/map_marks.md), [minimap](../client/minimap.md)
- On the server: [server](../server/server.md)
- Players' pages: [companions](../../companions.md), [controls](../../controls.md)
