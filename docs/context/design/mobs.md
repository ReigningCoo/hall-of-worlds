# Mobs

The creatures the server runs: which there are and where they live, how they decide what to do, how they fight, hunt and take things, and what their bodies leave. See also: [movement and senses](movement-senses.md) for sight, noise, alertness and scent, [combat](combat.md) for blows, [magic](magic.md) for spells, [characters](characters.md) for attributes and skills, [social](social.md) for companions, [quests](quests.md) for bounties, [places](places.md) for traps.

## Mobs are creatures like any other

Players and mobs are the same kinds of creature, by the same rules, and mobs only differ in being run by the server (owner). A client is told what can be seen of a mob: its kind, look, place, how it feels about that player and how hurt it looks. It is never told numbers, alertness, or what the mob is thinking.

Any mob can be an NPC, because any mob can remember (owner). A town's beggar, a shopkeeper and a wolf have the same kind of memory.

Who lives in a place comes from the server's secret seed, apart from the place's shape, so changing the creatures never changes the map. Each mob is given an id once. Its age, band, personality, magic and cunning are all worked out from ids and seeds, so only what has happened to a mob is saved.

## What a mob is doing, and when a floor stops

A mob always has a current action (owner): idle, going after someone, fleeing, guarding, following, tracking, looking into a noise, taking something, eating, settling or going home. Every action must end. A mob that can't get home within a minute is put there once nobody can see.

A floor keeps running until all its mobs have settled, even with nobody on it, and stays loaded for a minute after that for anyone reconnecting. Freezing an empty floor was ruled out: its mobs would stay crowded at the stairs as an ambush for the next visitor. Mobs still busy are saved and carry on when the floor is next used.

A mob follows someone on stairs only if it saw them go or can smell the way, and only if its kind can use stairs. It remembers the way back. Mobs with hands open doors. A mob stops at the edge of its place. It knows the whole map, but notices only what it senses, and a secret door nobody has found is a wall to it, or walking through would give it away.

In the wilderness, mobs live in the 5 by 5 blocks round each player. Players up to 4 blocks apart share one area round them all (up to 6 blocks across, and 2 more each side), so they and the mobs there are all about together, and stay sharing until 6 apart. A block left behind keeps its mobs 5 minutes (owner). One where something was killed or changed is made afresh after an hour with nobody near (first guess).

## Standing, opinion and grudges

A mob keeps two things about each character (owner), because you can dislike someone without going for them:

- **Standing**: friendly, neutral or unfriendly. It decides what the mob does and the colour of its health bar.
- **Opinion**: a number, starting at 0.

The first blow that lands, even a harmless one, lowers standing one step, so an accident doesn't make a friend an enemy. It costs at least 10 Health points' worth of opinion. Any later blow makes the mob unfriendly, and its opinion keeps falling by the harm. This is never forgotten while the mob lives. A gift raises opinion by 10 and never standing.

A mob that attacked you, or was already unfriendly, before your first blow has provoked you, so killing it is self-defence for [alignment](characters.md).

## Tempers

Each kind has a temper, from the creature research (owner), which sets how it starts out with others:

- **Friendly**: comes over to anyone it doesn't dislike.
- **Neutral**: leaves others alone, and fights back.
- **Timid**: keeps 2 cells from friends, 5 from strangers and 10 from enemies. It only steps away while someone is nearer. One caught next to an enemy strikes once, then steps away.
- **Territorial**: guards the ground 6 cells round its home by standing between it and the nearest stranger. Coming in makes it angry and it attacks. It gives up beyond 8 cells from home, measured from home because someone no faster than it could never outrun a leash measured from the mob. The anger fades after 3 minutes, but being hurt is never forgiven (owner).
- **Keeping a lair** (dragons): hostile as ever, but it gives up the chase 16 cells from home, so that leaving its ground is always a way out. Dragons never live near towns, World Gates or roads, nor on a site's first level (owner).
- **Asleep on a hoard** (dragons, not drakes): a dragon lives alone, at the very bottom of a deep natural cave with room for it, which is then its alone, or very rarely on high ground in the wilds. It lies asleep, day or night, on a hoard of coins and a few good things. The bigger the dragon the bigger the hoard, and it lies on the ground, never carried (owner), so killing the dragon isn't needed to have it: someone quiet can take it while the dragon sleeps (owner). Asleep it sees nobody and hears half as well, but any noise it does hear wakes it, roaring, and so does the clink of coins being taken, softer for someone sneaking. Awake it is slow to act for a moment, as anyone surprised is. Left alone at home for 30 seconds, it goes back to sleep. A cave's hoard is laid once and never comes back.
- **Hostile**: goes for anyone not of its own kind.

A band can have a temper of its own, which wins. A hostile band attacks even its own race, so human bandits attack human players.

## Behaviour as data

Each race's behaviour is a row of data on the server, which a server's owner can replace with a mod, one race at a time. It is never sent to clients. A row holds drives from 0 to 100 (aggression, courage, curiosity, wandering, cohesion, guarding, desire), who the race defends, its call of alarm, what it hunts, whether it flees straight or zigzag, what it makes of fences and open fires, what it wants from the ground, whether it scavenges, and whether it is out by day or by night.

**Bands** are packs, herds and gangs, one for each race in a place or each wild group. A band is one of its race's variants, each with allies, rivals and enemies of its own, so two packs of orcs may be at war. Which variant is worked out from the band's number and never saved. Bandits, hedge mages and outlaws are variants that chance never rolls, or any band of humans might turn out to be bandits: a table must place them, and the band's number says so.

**Families** inside a band are used only by hives so far. Other intelligent races will have them later.

## Choosing what to do

One scorer weighs everything a mob could do about those it sees or whoever hurt it (attack, come over, guard, keep away, flee), from its drives. One place for this replaces a rule for each case, and rules about territory or shyness only say which options there are. An option must win by a margin, so mobs don't dither. All choices in a tick go by where everyone stood at its start, so their order never matters.

**Morale.** Fear grows with how hurt a mob is against its courage, and with each enemy beyond the first, and shrinks with friends in sight, up to three. When fear wins, the mob flees.

**Defence.** A mob that sees its band or an ally harmed joins in against whoever did it, never against its own band. Mobs fight mobs by the same combat rules, between rivals and enemies. Animals in pens, people being escorted and mobs that never move are left out of it.

**Cornered** (owner: any mob). A fleeing mob with nowhere further to go may turn on whoever has it cornered, more likely the braver and the more hurt it is, from 5 to 80% each turn. It strikes 2 to 4 times, then dashes past.

**Timing.** Every mob senses every tick and acts every turn, but thinks only when its timer is up or something wakes it: about every half to one second in a fight and every 3 to 6 at rest, or 5 to 10 for prey. More than 32 cells from every player it thinks four times more slowly, and at most 64 mobs on a floor think in one tick. This is for hundreds of players and thousands of mobs. A mob that can't reach its target leaves it alone for 10 seconds.

All the scores and times are first guesses.

## Curiosity, calls, hunting and taking

**Curiosity.** An idle mob may go and look at a noise, up to 24 cells from its home, the likelier the more curious its race. Timid ones shy away from it instead. A mob that is hurt calls out if its race has a call, and any of its band that hear it come.

**Hunting** (owner). Hunters always go after wild prey they see or smell, with no hunger to track, and their band joins in. Prey keeps 10 cells from hunters. Hunters give up once it is 32 cells from their den. A kill is eaten and leaves nothing. Animals kept in pens are never hunted. For wolves and the like, fences and gates are nearly impossible to cross, and they are afraid of open fires, keeping 3 cells away.

**Taking things.** Mobs go for what their race wants on the ground, within 24 cells of home. They carry off food and coins. They take gear only when it is worth it to them, a weapon at least 10% better or armour at least 5%, put it on, and drop what it replaces. In a fight they go only for a Health potion within 3 cells that they would drink at once. Scavengers such as vultures and crows eat from bodies. Whatever a mob took falls when it dies.

## How mobs fight

**Archers** keep a third of their weapon's range, between 4 and 8 cells, and step back from anyone within 2. They draw a sidearm when cornered or out of ammunition, and go back to shooting when they have room.

**Casters.** Kobolds, goblins, orcs, giants, lizardfolk, driders and centaurs may know magic, the cleverer the kind the more often. Whether one does, its style (Generalist, Healer, Striker, Warder or Hexer), its skill and its spells are rolled from its id. The spells come from a grimoire of named spells made from the same steps as players' spells, and a server's mods can add to it. A caster weighs each spell by how much it is needed and by its style, and may keep back the Mana for its cheapest heal: the cleverer it is, the likelier it balances killing quicker against living longer, and the duller just hurt their enemy (owner). It never saves for a heal dearer than all the Mana it can have. Its spells do a quarter of the harm a player's would, a first guess to be judged in play.

**Potions.** About one goblin or orc in four starts with one, and fewer kobolds and giants. A mob drinks once half its Health is gone, or with an enemy beside it only once 80% is gone, as drinking takes time.

**Shields.** Those with one raise it to defend. What mobs hold doesn't wear out, and is dropped a little worn: see [items](items.md).

## Trained brains

A mob's choices can be nudged by a tiny network of whole numbers that runs on the server. There is one for each category (prey, predator, warband, caster, hive), taking 49 numbers about the mob and its surroundings and scoring 13 intentions. A personality and a hidden cunning, rolled from the mob's id, make mobs of one race differ. An LLM playing mobs is ruled out (owner).

A brain only moves the hand-written scores, by at most 50 either way, and an option it pushes below 0 is ruled out. Letting it replace the scores was ruled out: it won in training and broke behaviour the game relies on.

Brains are trained in the arena, a headless server that sets mobs against scripted players by the real rules. It scores how enjoyable they are to meet, not how deadly: true to their race, a fair challenge and readable. A brain is switched on only if it beats the hand-written scores on seeds it has never seen, and a category without one keeps the hand-written scores. Only the hive's two are switched on.

## Which creatures live where

**Rosters** (owner). Each planet has its own share of wild and monster kinds, worked out from its secret pois seed (so it differs between servers), and at least 40 kinds in all (never more than three quarters of those there are). Kinds that belong together come together. Every place carries the roster, so quests never ask for a kind the planet lacks.

**Places and wilderness.** Lairs are a table by kind of place and depth, and natives a table by biome. A wild block is empty 45% of the time, and 75% in a desert. A herd has one to three grown animals, and 40% have young. Wild cattle are aurochs and there are wild dromedaries, both very rare (owner). A kind that shifts by water, height, warmth or cliffs says so in its data. Nobody starts within 6 cells of stairs.

**Kept animals** are a table of their own, chosen for farms and towns by biome. A row says how an animal is kept, wild and butchered. A variant (the Coo of cattle, the alpaca of the llama) is its own kind with its own row (owner). Animals that are hunted but never kept, such as wolves, have a table apart, or farms would keep them.

**Ages** come from an animal's id and the world's clock, so herds always have young, they grow as time passes, and nothing is saved. One real month of growth takes one game day (owner). No animal dies of old age: at the end of its cycle it is young again, as if another took its place. Castrated animals are Neutral, and the game never says why (owner). Wild ones never are.

**Names and kinds** (owner). Nothing trademarked is used. Creatures from the open SRD keep their names and are credited. Undead and constructs are to be variants of other kinds. "Giant" and "dire" are sizes of an ordinary animal.

## Bandits

A camp near a town's roads has 5 to 9 bandits and 1 or 2 hedge mages. While it stands, they ambush the wilderness within 3 world map chunks of it, in 35% of blocks with a road and 6% of others.

A camp is cleared once, for everyone, when the last of its own bandits dies, not when a bounty is handed in (owner: only one completion counts for each camp). A group that clears it together all have it done. Bounties others hold for it fail. Ambushers don't count towards it.

## Giant ants

Giant ants are one kind, and their breeds are data a mod can add to. Black colonies are mostly workers and defend only round their queen. Red ones have many soldiers and a sting, and turn on anyone near any of them. Four in ten natural caves with at least two floors have a hive on the deepest: a queen and 8 to 14 others.

Clients are told an ant's caste (worker, scout, soldier or queen) only to draw and name it, and what a caste can do is the server's. The queen never leaves her chamber.

A colony thinks as one. Each tick it picks one goal for everybody: defend, raise the alarm, expand, forage, guard, or fall apart once the queen is dead. Each member then acts on its orders through the ordinary scorer. An alarm is a scent that lasts 5 seconds and brings others. Soldiers know no fear while the queen lives. A colony's brain can swap goals that score nearly alike but never break the rules, such as defending with no intruder.

## Creatures with ways of their own

- **Flyers** are landed, low or high. They rise to travel, come low to fight, and land to rest. Hand weapons can't reach one that is high, but shots and spells can. Pigeons in a pen only walk. **Dragons and wyverns walk too:** one is up for a few seconds at once and always comes down again, so nobody needs a bow to win. In a fight they swoop: up high and away, often to breathe from there, then down low and twice as fast to strike, then on foot again. Bats and owls are out at night and roost by day.
- **Swimmers** are whatever has a fish's body, not a list. A blow passes between one and anybody else only while the other stands in the water, so wading is risky and the bank is safe. Sharks live only in open sea, and there are no fish in the water of towns, farms and camps.
- **Oozes and slimes** split when cut into two, each a size smaller with 55% of the Health that was left, and a Tiny one splits no more. Their acid wears out gear. Slimes seep under doors.
- **Floating eyes** hold whoever they gaze at still for 3 seconds, within 6 cells, about every 8 seconds. A strong mind and Warding resist it.
- **Dragons are one kind in three forms** (owner): western, heavy with one pair of wings or two, and eastern, long, thin and wingless, winding through the air. Only the Dragon kind has forms, each is as likely, and the wingless ones fly (owner). All have four legs. A planet has only one form, worked out from its secret seed and never sent; players see only each dragon's own look. Colour is a set of values over the same model (owner), never a shape or a rule of its own.
- **Wyverns** walk on two legs and their own folded wings, as a bat does, and swoop as dragons do. They have an animal's mind, no breath, and a venomous sting on the tail that takes turns with the bite. They live only on high ground in the wilds, away from people, and stand between a drake and a dragon in strength.
- **Wyrms** are Huge dragons with neither legs nor wings (owner): too heavy to move as snakes do, they lie and go in deep bends, rear up to fight, and bite and coil in turn, holding whoever they squeeze as a python does. No breath, no flight and no hoard (owner). They live deep in caves and by water in wet forests, always alone and away from people. The climate has no wetlands, so water in rainforests, seasonal and boreal forests stands in for them.
- **Breath:** some of a dragon's kind breathe fire, cold, steam or poison, each creature its own. Neither its colour nor anything else about it tells which, only the glow in its throat (owner). It is an attack, not a spell: it uses the spells' own effects but goes by the creature's Toughness, costs no Mana, and is stopped by walls, resisted as spells are, and partly kept off by a shield facing it. It must always be possible to see it coming and step out of it (owner), so its way is fixed when the head draws back, 1.5 seconds before it comes out, and it doesn't turn after that. The young have none yet, and it never breathes with its own kind in the way. The same rules serve a dragon breathing from the air and one with several heads, each with a breath of its own.
- **Venom** from vipers, spiders, scorpions, wyverns, centipedes and red ants never takes the last point of Health. **Pythons** and wyrms coil round their prey and hold it until it breaks free, a wyrm for 4 seconds at most, or someone alone could do nothing all fight.

The numbers here are first guesses.

## Bosses

A boss is harder than others of its kind, and looks it (owner). Every boss has 4 more in all nine attributes and half as much Health again, and each step of its tier above Common adds 2 more to every attribute (first guesses). Between two equal people with the same weapon, the one made a boss nearly always wins, so a boss takes a better fighter, better gear or company.

Its health bar has an edge of rough silver ([interface.md](interface.md)). The metal is the boss's rank, and even harder ones will have gold (owner). A boss need not be a quest's: rank is apart from a quest boss's name and glow, so void creatures can have bosses too. A boss that is tamed becomes an ordinary animal, as hurt as it was.

## Dark gates' guards

A dark World Gate is guarded on its planet by void creatures (owner): a boss, most with a group and about one in four alone. All are of one kind, a people or a beast, the same for as long as the gate stays dark.

- **They grow with who comes** (owner): a pet counts for half a player and a hireling for three quarters. One player meets a boss and one more, or a boss alone.
- **They can be sneaked past** (owner). They all stand to one side of the gate and watch outwards, so whoever goes round finds their backs. Relighting makes no noise, though anything else a player spends time at is as loud as a fight, so sneaking in is a fair way for one alone. They go no further than 24 cells from their posts after anyone, or 48 once one of them is harmed, and once nobody is near they are back at their posts and hunt nobody they met before, so whoever they killed can try again.
- **They belong to the gate.** Leaving, a second player or a restart brings no second set. One that falls comes back out of the gate after 10 minutes at the soonest, only while it is dark and never in plain view.
- **There for everyone near if they are for anyone** (owner): only where every player near has won are there none.
- **Once the gate is restored, those left walk into it and vanish** (owner), harming nobody. Nobody gets anything for them.
- They and the land's own creatures leave each other alone, so no herd, farm or town suffers for being near a dark gate. Companions fight them as any enemy.
- A void creature can't be tamed or given anything, and leaves only its body.

## Bodies and butchery

A body holds what the creature carried and wore. A killed animal's also holds every part its kind gives (owner), for an hour or until it is emptied. An animal with nothing to butcher leaves its body all the same, and a person leaves one only if they had something on them; either lies for a minute. A void creature's body gives nothing at all (owner). Only the rare stones, such as a bezoar, are rolled, once at death.

Parts are never rolled, but each asks a Butchery skill, from 0 for meat and 5 for a hide to much more for rare organs. The quality is worked out for whoever takes the part: up to 5 short of what it asks gives a Poor one, further short nothing, and well above it better ones, up to Legendary at 70 over. What one player takes is gone for everyone. Meat is about 40% of a mammal and 60% of a bird, and a young animal gives a quarter as much (owner).

No sex organ is a part that can be butchered (owner). A male animal still counts as one, and a male's own parts, such as tusks and scent glands, stay. Parts of the same animal, kind and quality stack, each keeping its own weight and age, the oldest used first. A hide keeps the coat of the animal it came from (owner).

A body is never a target, so choosing enemies can't land on one. What happens to meat and hides next is in [food and gathering](food-gathering.md) and [crafting](crafting.md).

## Decided, not built

- **Players caught off guard**, so that mobs can land criticals too.
- **Opinion that matters**: opinion and gifts moving standing, and grudges fading, above all for shopkeepers. Not settled how.
- **Speaking to any NPC**, and perhaps trading with any.
- **Alignment**: timid animals letting good characters nearer and keeping further from evil ones, and hints from townsfolk.
- **Smart bosses**: the arena's best techniques, kept for bosses.
- **Bees** as a second hive creature, and families for intelligent races.
- **Wants**: plant eaters after only what they eat, eating it there and then, a limit to what a mob carries, and remembering where something was.
- **A mark of blood** where a kill was eaten.
- **Hunting livestock** and people being escorted: left out for now, not ruled out.
- **Fighting**: mobs that throw things or entangle players, poison their ammunition, bash with shields or form shield walls. Town guards.
- **Brains**: some intentions do nothing yet when a brain picks them (circling, gathering, breaking out), and spells for escaping are never chosen. Prey and predators need training again.
- **Casters among ordinary human and elf mobs.** Only bands made for it, such as hedge mages, cast now.
- **Mobs' skills**, for traps and the rest.
- **Fishing**, more kinds of fish, sharks that smell blood, and birds and bats that can be butchered.
- **Livestock's produce**: milking, shearing, collecting eggs and blood (blood only into an empty bottle, owner), beehives and silkworm trays, which are objects and not animals (owner). The figures are in the livestock research.
- **Undead and constructs**, and long bodies that take two cells. Not settled: how a body of two cells would move, so everything takes one.

## Where to look

- Rules: [mob](../shared/mob.md) (who lives where, memory), [behaviour](../shared/behaviour.md), [grimoire](../shared/grimoire.md), [alertness](../shared/alertness.md), [noise](../shared/noise.md), [livestock](../shared/livestock.md), [butchery](../shared/butchery.md), [flight](../shared/flight.md), [swim](../shared/swim.md), [creature](../shared/creature.md), [body](../shared/body.md).
- The server: [server](../server/server.md) (choosing, hunting, taking, brains, bodies), [arena](../server/arena.md) (training).
- The client: [entities](../client/entities.md), [butcher](../client/butcher.md).
- Research: [creatures](../research-creatures.md), [livestock](../research-livestock.md).
- For players: [creatures](../../creatures.md), [wild animals](../../wild-animals.md), [giant ants](../../giant-ants.md), [giant vermin](../../giant-vermin.md), [fish](../../fish.md), [snakes](../../snakes.md), [oozes and slimes](../../oozes-and-slimes.md), [floating eyes](../../floating-eyes.md), [bandits](../../bandits.md), [butchery](../../butchery.md).
