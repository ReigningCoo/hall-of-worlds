# Movement and senses

How creatures get about (positions, moves, routes, energy, sizes, slopes and water) and how they notice each other (facing, sight, light, fog, noise, alertness, scent and searching). Players and mobs go by the same rules. See also: [mobs](mobs.md) for what a mob does with what it senses, [combat](combat.md) for reach and criticals, [worlds](worlds.md) for the land, [places](places.md) for doors and traps, [characters](characters.md) for the skills, [foundations](foundations.md) for trust.

## Where things are

There are two measures. On the world map everyone stands on a whole grid point and goes one step at a time in eight directions. In places, in the wilderness and in the Hall a creature stands at a spot: whole-number units, 240 to a cell, so it can be anywhere in a cell. Whole numbers keep both sides in exact agreement.

A creature is a circle, and the drawn base, the space it blocks and the space it needs are all that one circle. Its radius goes by size: Tiny 20, Small 60, Medium 80 (two thirds of a cell across), Large 120, Huge 180, Giant 240. Mobs have a spot too, but they think in cells: they walk from the middle of one cell to the middle of the next, one mob to a cell among themselves and players. That keeps their routes, territory and scent cheap.

## A move

The client never says where the player is. It sends intents: a step on the world map, or a short straight move on a level. The server checks each with the same shared rule the client used, and once a tick says where it has the player. The client shows its own moves at once and puts itself right if the server disagrees. Each intent carries how many times the map has changed, so one sent just before taking the stairs is not applied on the next floor.

The one rule for a move on a level:

- It must end where the creature has footing.
- Someone left out of their depth, over deep water or a hole when ice thaws or a Levitate ends, makes their own way to the side however far it is: over more of the same only, at half the pace, wading counted too. Nobody can go in from the side this way. A click picks the side that is quickest for where they are going, not simply the nearest, and goes round any islet on the way.
- A line along the edge between two cells is beside whichever has footing. If neither has, it goes over them.
- The circle swept along the line must stay at least half its radius from everything that blocks.
- A jump is a single move over exactly one cell that can be jumped (liquid, a hole or a fence), at most two cells diagonally.
- A walk that goes through several cells sets off the traps in each on the way, and ends at one that holds. A jump goes over them.
- A move between the middles of two neighbouring cells goes by the simple cell rule for anyone up to Medium, so routes of whole steps are never refused.

Keys and the movement pad walk any way at all, the way they point on the screen however the camera is turned. Walking into something at an angle slides along it, and pushing at a wall never squeezes the player into it. Walking straight at water or a hole jumps it, and at a closed door opens it. Clicking or tapping walks there by a found route, opening doors on the way. If the place can't be reached, the player goes to the nearest place that can. A blocked journey looks for a new way once, then stops.

Stairs work within half a cell of their middle. Exits, borders and World Gates go by the cell the player is in. Mobs never step on a World Gate (owner).

## What blocks

Walls, windows and closed doors block only where they are drawn, as thin bars (owner). Built walls are 12 units either side of their middle line. Natural walls (crypts, caves and ice) are 48, as wide as they are at the foot. Blocking the whole cell was ruled out because it put something invisible beside every wall. A wall's cell still gives no footing (owner), so a creature's middle stops at the cell's edge.

- Walls touching only at their corners don't join: sight passes, and so do most creatures.
- An open doorway is 192 units wide. Its posts block, but an open or broken door's leaf doesn't.
- Fences block as thin bars and can be jumped.
- Trees block as trunks of 30 units, not as whole cells.
- Furniture never blocks. Going over a table costs three times as much, over a seat half as much again.

**Squeezing** (owner): a creature can go through a gap down to half its own width. Below its full width it is slower by (width wanted ÷ width there)², at most four times. So Medium and smaller go through a doorway freely, Large takes about 1.6 times as long, Huge about 3.5 times, and Giant never fits. A corridor one cell wide takes everyone but a Giant.

**Each other** (owner): players pass through players. Anyone who isn't an enemy is squeezed past, slower the closer, but never refused. An enemy's circle can't be entered, and someone already overlapping one can only move away. Creatures never swap places.

## Water, holes and other ways of getting about

Liquids are channels in the floor. One cell of any liquid can be jumped, and nobody can stop on deep water without swimming. Shallows and mud are waded, mud taking half as long again. How long wading and swimming take goes by the Swimming skill, from 1.7 times a walk's time with none to about 0.7 at 100% (from 50 to 120 metres a minute, an ordinary swimmer to a record one).

Swimming in deep water opens at 50% Swimming. At sea it reaches further out as the skill grows, down to 200 m deep at 100%, and never the deep ocean. Nobody swims lava.

Every mover has a kind of footing, and the one rule asks only for that:

- **Walks**: the ordinary kind.
- **Swims**: deep water too, for a good enough swimmer.
- **Floats**: over water, lava and holes, under a Levitate.
- **Flies**: over all those and fences, never through walls or closed doors.
- **Seeps**: slimes, under closed doors, even locked ones, but never under a secret door, which would give it away.
- **Aquatic**: only in water, never jumping out of it. Fish, eels and sharks.

## Slopes

The ground has a height at every grid corner, with four triangles to a cell. The wilderness and a place's first floor follow the same world map heights, so they meet exactly. Caves swell gently, at most a quarter of a cell, and are nearly flat in their chambers. Floors, stairs and the ground covered by a place are level. One sixteenth of an elevation is drawn an eighth of a cell high (owner).

Climbing and descending both cost time, measured every quarter cell along the move, so a hump between two level spots counts. A sixteenth costs 45, beside 70 for walking a cell straight. Climbing at 100% takes 90% of that off. The client may not know the shape of ground it hasn't seen, so a difference there only changes the pace and never refuses a move.

## Time and energy

Everything a creature does costs energy, and it gains its speed in energy each tick, 20 ticks a second. It can act with 0 or more, and an action's cost may take it below 0. Creatures of different speeds therefore really do act at different speeds, and one clock covers walking, fighting, dressing and searching a bag. Energy is worked out by a formula from the last tick stored, not by a loop over creatures (owner), so an idle creature costs nothing. It stops just under one tick's worth, so waiting saves nothing up.

A move's energy is worked out from its length in 64ths of a unit and rounded up, squeezes and all, so a way walked in many short moves is never cheaper than in one.

Time owed is of two sorts. Work, such as a craft or an attack winding up, gives its time back when it is called off, but for a small penalty. Everything else, such as being held still, dressing or searching a bag, is owed until it has passed, whatever is called off meanwhile. Dying clears both. Coming back while something still holds a character owes what is left of it. The server and the client keep this with the same code.

An intent that arrives before there is energy for it waits on the server and is not refused. A bad connection then only delays things, while sending faster gains a cheater nothing. At most 64 intents wait, and more are dropped.

- Normal speed walks 4 cells a second in places and in the wilderness, and 15 points a second on the world map (owner). Much faster in places, and a mob coming round a corner is on you within a second.
- A straight step costs 70 and a diagonal one 99, so distance is fair in every direction.
- Speed goes by kind, then by load (Burdened 75%, Overloaded 40%), drink, chill and gear.

**Skills** change costs in a straight line with the skill, in full at 100% (owner), and are measured against real records. Running reaches 4.1 times a walk, a marathon record's pace, and counts on the world map only. Jumping cuts the cost of jumps to 70%. Off roads and out of water the ground slows walking: grassland 1.2 times, forest 1.3, jungle 1.5, snow 1.8, desert twice. Each terrain has a Pioneering skill that takes away up to two thirds of the extra.

**No changing floors in a fight** (owner): for 10 seconds after harming someone, with a spell as with a weapon, being harmed or starting an attack, stairs, Up, Down and a map's edge do nothing. Up and Down are one pair of actions: they take the stairs underfoot, and otherwise Down explores from the world map and Up leaves for it.

## Finding a way

Routes are found by A* with costs in time, then straightened to any angle where the straight line is legal and no slower. A breadth-first search was ruled out because terrain and slopes cost different amounts. A penalty on diagonals in a row was ruled out because straightening does the job without a larger search. The estimate never says more than the true cost, so routes are the quickest there are.

- The player's routes use only cells they have seen, for their own size and footing.
- Routes go round people who aren't enemies, unless that is more than about three cells longer (owner). They always go round enemies.
- Players' and mobs' routes go round lit hearths, forges and the like, which burn (owner); a player who picks a lit one is still taken there.
- Locked doors are tried last.
- Mobs share maps of distances flooded from a goal, one for each goal, size and footing, so a crowd after one target costs one search.

## Facing and sight

Every creature faces a way. It turns as it moves, towards whoever it uses an ability on, and towards where the menu of choices opens. Turning on the spot is free and at once (owner). Turn Left and Turn Right have keys to bind, unbound at first, and buttons on the movement pad.

Sight is a rule, not only a picture: the server sends a player only the creatures they can see. A line of sight is a straight line, blocked by walls and closed doors and let through by windows. A line that is clear one way is clear the other, so only facing lets someone watch unseen in the open.

**The cone.** A creature sees in a cone ahead of it, and all round within one cell. People see about 120°. Hunters see more and the hunted most: big cats 200°, wolves 240°, deer 340°, horses and hares 350° (first guesses). Observation at 100% adds 40° and 3 cells of distance, and is practised by spotting creatures.

Mobs always see by their cone, so creeping up behind one works. They notice someone up to 6 cells away with poor sight, 12 with normal and 20 with keen (owner). Players have the cone only on Hard and Ironman (owner). On Easy and Normal they see all round. On the world map everyone sees all round. Everything else about facing holds on every difficulty.

**Other floors.** Outside a building above ground you see the outside of its other floors, in full-height slices wherever you see the wall or the ground beside it (owner). You see windows but not the rooms behind them, straight down through holes, and from upstairs the ground outside within 24 cells. You never see your own wall below the window you look out of. Only buildings do this, not caves or basements. Creatures on other floors aren't shown.

## Light

Nobody gives light without something to carry it (owner). A lit lantern lights 10 cells while held or tied to the belt, one to a belt. It holds 200 ml of any oil and burns 100 ml an hour of play. Open flames are to be held only, never tied on (owner). New characters start with a full lantern and two bottles of oil. Darkvision counts from nothing: 2 cells a step and 1 more for each quality over Poor, at most 24.

Light only decides what a player is shown for now. Mobs see in the dark as well as by day and carry no lights, which is to change: see the end of this page. How light looks is in [looks and sound](looks-sound.md).

## Fog

Every cell has a fog density from 0 to 255. A line of sight adds up the density it crosses and stops at 255: one cell of steam, or several of mist. The light rule takes no notice of fog, so a lamp still counts through it. Fog muffles every noise, a full cell about as much as a wall. Where weather fog comes from is in [worlds](worlds.md), and the Fog spell in [magic](magic.md).

## Noise and sneaking

A noise is a place and a loudness, the number of cells at which someone with normal hearing might hear it. Poor hearing halves it and keen hearing adds three quarters. A wall leaves a third of it and a closed door half. Within half its reach a noise is always heard, and the chance then falls to nothing at the edge. The numbers are first guesses.

| Noise | Loudness |
| --- | --- |
| Walking | 5, and 1 more for each 5 kg of armour |
| Sneaking | half a walk with no skill, an eighth at 100% Sneaking |
| Blows, by weapon | 1, 4, 8 or 16 |
| A shot, and where it lands | 4 and 6 |
| A spell | 6 |
| A door, and one kicked | 5 and 12 |
| A trap's bell | 16 |
| A call of alarm | by race |

Lying snow halves footsteps. Sneak is a toggle that slows you to a cell every two seconds. Sneaking is practised when a mob that could have heard a step didn't, or when a wary creature near enough to see you fails to notice.

There are no markers over mobs to say what they have noticed (owner), as they would be confused with quest markers. While you sneak, an eye over your own character shows how likely you are to be heard, wide open once a mob is alert to you or sees you. The server tells a player that much and nothing more about a mob's state.

## Alertness

A mob is Unaware, Alert (it heard something) or Aware (it sees someone). When it hears something it first takes a moment to react, 1.5 seconds with an average mind and between a half and 3 seconds for others. Then it turns towards the sound, and it calms 10 seconds after the last noise. Alertness is one state for each mob, not one for each player, and is never saved. The times are first guesses.

A mob that is Unaware, or still reacting to the noise that made it Alert, is caught off guard, and a blow then is a critical: see [combat](combat.md). The reacting moment counts because the wind-up of the blow makes a noise of its own.

## Scent

Every creature leaves a mark on each cell it crosses: who, which way, when and how strongly (owner). Only the latest mark of each creature is kept in a cell. A poor nose can smell it for 30 seconds, a normal one for 2 minutes, a keen one for 5. What the creature wears and carries makes a trail last longer, up to twice as long. Weight stands in for metal, which is meant to smell strongest (owner).

Mobs follow the trail of someone they have lost. Scent is kept by the server and saved with a level, but not in the wilderness. Players are told nothing of it.

## Searching

Search is a toggle like Sneak that every creature knows, and each turns the other off. On levels it goes at Sneak's pace but is a little louder than walking. On the world map each step takes twice as long.

- **Hidden places** are found within 8 points when walking by, and about 11 when searching, which is twice the area.
- **Secret doors and hidden traps** within a cell are looked for once a second: a 5% chance searching and 0.5% not, at average Perception (owner). Perception scales that, Observation adds up to half again, and it never passes 50% (first guess).

Traps and detecting them are in [places](places.md).

## Reach on the ground

A creature reaches its own radius and 150 units more. So anyone in the middle of a cell reaches all of that cell, and nobody up to Medium reaches the middle of the next. Everything in every bag within reach can be taken. What is dropped joins the nearest bag in reach, or makes a new one where the creature stands. A bag in a doorway holds the door open. A shop's door is in reach from 360 units.

## Decided, not built

- **Mobs seeing by rules like players'** (owner): darkness hiding creatures from them, unless there is light or their kind sees in the dark. The research gives each kind's dark sight, kept but unused.
- Height blocking sight. Seeing over things from the waist up is too complicated for now (owner), and height already costs walking.
- Players told what their own nose picks up, and a tracking skill.
- Rain and water washing scent away, and metal rather than weight making a trail stronger.
- A new piece of wilderness starting with a full history of scent, from its wildlife's wandering. For now only made-up trails lead home.
- Creatures on other floors shown.
- An ability to see the arcs enemies are watching.
- Tides in the wilderness, and marsh as a terrain: see [worlds](worlds.md). Marsh would slow walking 1.8 times and have its own Pioneering skill.
- A Riding skill, likely before long, and navigation once there is sailing. Perhaps jumping up to the edge of a hole above.
- Not settled: how much Observation helps a search, its 50% cap and how fast searching practises it are guesses for the owner to check.

## Where to look

- Moving: [clearance](../shared/clearance.md) (spots, circles, the rule for a move), [movement](../shared/movement.md) (steps, terrain, skills), [energy](../shared/energy.md), [pathfinding](../shared/pathfinding.md), [relief](../shared/relief.md), [flight](../shared/flight.md), [swim](../shared/swim.md), [ground](../shared/ground.md).
- Sensing: [facing](../shared/facing.md), [dungeon](../shared/dungeon.md) (cells and lines of sight), [floor sight](../shared/floor_sight.md), [fog](../shared/fog.md), [lantern](../shared/lantern.md), [noise](../shared/noise.md), [alertness](../shared/alertness.md), [search](../shared/search.md), [mob](../shared/mob.md) (scent).
- The client: [player](../client/player.md), [step pad](../client/step_pad.md), [sneaking eye](../client/sneak_eye.md), [lantern](../client/lantern.md). The server: [server](../server/server.md).
- For players: [controls](../../controls.md), [how the game works](../../gameplay.md), [difficulty](../../difficulty.md), [weather](../../weather.md).
