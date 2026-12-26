# Combat

How fights work: time, reach, harm, where blows land, armour, shields, blunt weapons, shooting and throwing. The rules are the same for players and mobs.

See also: [characters](characters.md) (attributes, skills, Health, dying), [mobs](mobs.md) (who fights whom, and how they choose), [items](items.md) (how weapons, shields and armour are made and named, and wear), [magic](magic.md), [movement and senses](movement-senses.md) (facing, noise, alertness).

## Principles

- **The server decides every result.** The client asks, is told exactly when a blow will land and when it may act again, and predicts only those timings. It never predicts harm.
- **Energy is the only cost of fighting.** There are no cooldowns except where an ability needs one.
- **There is no roll to hit in melee.** Every blow in reach does something. How good each side is decides how much, so nothing is ever immune and no blow is wasted on a dice roll.
- **Body's three attributes are melee's three sides** (owner): Toughness for Health, Agility for speed, Strength for harm.
- Two even beginners fight for about 20 seconds with fists and 17 with weapons. Numbers throughout are first guesses, to be tuned by playing; `cargo xtask fight` shows how long fights last.
- Blows and shots between players do no harm yet. A player's spell can hurt another player, but never below 1 Health ([magic](magic.md)).

## Time

- An ability's cost is split: a wind-up before it lands, a quarter of the whole for a blow, and a recovery after it. The server tells everyone who can see a wind-up, so they can react.
- **A wind-up can be called off** until it lands, by moving or Esc, for a small penalty. When it lands, its target is checked again. If the target is out of reach or sight, the blow fizzles and the time is lost.
- **Weight sets the pace.** A blow with bare hands comes about twice a second, a dagger one and a half times, a sword once, a polearm every two seconds. Weight counts for more the longer the weapon, as leverage makes polearms slow.
- Agility quickens only the part that comes from weight, by up to double or down to half. A creature's own speed already sets its pace, and bare hands should stay the fastest. Skill takes off up to 15%.

## Targets

- **The player's target is chosen on the client,** as it is only whom to point actions at. Each action names its target and the server checks it. Tab goes through enemies from nearest to furthest; with none in sight, through everyone.
- With no target in sight, whoever attacks the player becomes it. When a target dies in sight, the nearest enemy takes its place. So an automatic Attack answers an ambush.
- **A mob's target is known only to the server** and never shown: players see it in how the mob behaves.

## Reach

- Reach is a distance and not a count of cells: the attacker's own width, their arm, the weapon's length, and the target's width, measured in three dimensions with a clear line between. Fists just reach a neighbour diagonally; a 2 m spear reaches two cells straight ahead.
- Whips, cords and chains count at most 3 m of their length.
- Flyers high up and swimmers have rules of their own: see [mobs](mobs.md).

## How much a blow does

In this order:

1. **The blow.** A fist does 1 Health. A weapon does more by its weight, but weight only trades speed for size: heavy and light weapons do about the same over time. Then come the square root of Strength, a fifth more for any weapon, quality (Poor 0.8 up to Artifact 2.0), metal (0.85 to 1.25 by tier) and luck (half to one and a half). Quality is meant to matter most.
2. **Skill against Defence.** The share that gets through is attack ÷ (attack + defence), so equals each take half. Defence is passive, free and always at work. It uses the Defence skill of the weapon or shield held.
3. **Where it lands,** and the armour there.
4. **Spells and guards** on either fighter, then a critical.

### Kinds of harm

Every weapon is a split of cut, stab and blunt. The split is worked out from its shape (edge, point, curve, side head), not typed in for each weapon, so every rolled variant gets a sensible one. Bare hands are all blunt. A weapon's popup shows its split and the range its blows do at the viewer's Strength, before Defence and armour.

### Where a blow lands

- Every body has its places, worked out from its layout: a person's head, face, neck, shoulders, arms in three parts, hands, trunk, legs in three parts and feet; a beast's flanks, legs and tail. Each has a height, a size, a side it faces, and how much harm there counts: 1.5 times at the head and neck, down to 0.4 at a tail.
- **What can be reached** depends on arm, weapon, height and ground. From the front, no hind legs; from behind, no face. At the very edge of reach only hands, forearms, lower legs, feet and tails.
- **Skill aims.** Someone unskilled hits places by their size and harms by the weapon's plain split. As weapon skill passes the target's Defence, blows go more to the place that would hurt most, and by the kind of harm its armour stops least. Even a master hits the best place at most a third of the time, or every fight would be blows to the head.
- Spells hit the whole body.

### Out of position

A blow outside the attacker's natural zone (at the legs, or at full stretch) lowers their own Defence by a quarter for 3 seconds, as in fencing (owner). Kicks don't count, being low by nature. About 40% of unskilled blows do it, so it is more a steady cost than a choice; whether it should be is open to tuning. Players aren't told when they are out of position.

### Criticals and bleeding

- A critical does double. There are three reasons, and they don't add up:
  - **Unaware:** any blow or shot on a creature that hasn't noticed anyone (owner): one already alert, fighting or fleeing isn't caught this way, whatever it hears next. It is certain, which is what sneaking is for. Players are never caught this way, as they have no alertness.
  - **A hidden part** of a weapon, the first time it strikes someone in a fight.
  - **Skill:** from 10% in the weapon, up to one in ten for a master on a novice and one in twenty between equal masters.
- **A critical cut or stab at 25% skill or more bleeds,** for 5 seconds a point of its harm, losing 0.2 Health a second whatever the skill, so a wound takes about the hit again in all (owner). A new wound joins an old one, keeping the worse rate and the later end. Healing stops it. It is this slow on purpose, as a trail of blood makes tracking more interesting (owner).

## Armour

- **Each piece takes off a share by kind of harm:** up to 25% for its material and 25% for its quality, shaped by how it is made. Plate is strong against everything, mail is good against cuts and weak to the rest, padding is best against blunt.
- **Each piece covers part of a place,** from its real shape. A blow that misses the cover meets what is underneath. Layers are met from the outside in: Outer, Middle, Skin, then the creature's own hide. So wearing mail over padding is worth it for the reason it was in history.
- A set guards each place by its own piece there. Along an arm or leg, a piece guards only its own stretch and side.
- What a piece takes off is scaled by how well its wearer meets its requirement and by its condition. Ordinary clothes take off nothing.
- Armour also gives 10 Toughness a kilogram, more with quality, and so Health; and it costs 2 Agility and up to 1 Mana a kilogram.
- **Creatures have weapons and hides of their own:** claws cut, bites and horns stab, hooves are blunt; chitin takes off up to 20%, wool softens blows. Playable peoples' hides are never worth more than 6%.

## What is held

- **Two hands, neither of them left or right.** The bigger weapon is always the main hand. A two-handed weapon takes both. A creature without hands fights with its body, its natural weapons taking turns.
- **Two weapons:** the hands take turns. The off hand does half, plus half of the Dual Wielding skill, and the skill takes up to 20% off each attack's time. Unskilled it is worse than one weapon; a master is about a quarter quicker.
- **Kick** (anything with legs) costs two and a half punches and does under half a punch's harm, but shoves its target half a cell. It does twice as much if they can't move, and counts double against doors.
- What a hit meets wears: the weapon, the armour pieces and the shield, each by its own hardness. Broken things do nothing. A mob's own gear never wears, and drops at 90% to 100%. See [items](items.md#durability).

### Defend

- A raised guard for 2 seconds: 50% more Defence, with a shield or without. Then it recharges, 6 seconds from use, during which attacks wind up half as slowly again and moving is slower by the size of the shield: not at all for a buckler, up to a third for the largest.
- It costs a punch's time, and may be automatic. Mobs use it when hurt.

## Shields

- **Every shield is held in one hand and fills it** (owner), even kinds that were strapped to the arm in history: no two-handed weapon, second weapon or second shield beside it. Shields too big to hold are left out. A shield is never a weapon in the rules.
- Each belongs to one of four kinds, each a Defence skill: Buckler, Round, Kite and Tower.
- **Blows are blocked by facing.** From the front and the shield side (the left) the shield's skill counts in full when it is better than the weapon's Defence; from the weapon side half; from behind nothing. A buckler counts in full on both sides. Practice goes to the shield when it was what counted.
- **Flails get round shields:** they leave a shield three quarters of its worth, and recover a fifth slower.
- **Shots are stopped by chance:** by how much of the bearer's body, at their own size, the shield covers and the side the shot comes from. A shooter better than the bearer lowers it, never under half. Seeing it coming (the shooter in view, and for a mob the one it is fighting) raises it by three quarters. Never over 95%. A stopped shot does nothing and falls at the bearer's feet.
- **A pilum or angon** stopped by a shield drags on it: 30% less Defence for 5 seconds, then it is out.
- **A shield with a hollow** holds darts behind it, thrown by Ranged Attack when none is in hand.
- **On the back** (Round, Kite and Tower): from behind it gives half its Defence and stops shots as if held. It costs up to 20% slower moves, 15% of Agility and 20% of Defence elsewhere, by its size. It goes over a pack or cloak, and another shield or a two-handed weapon can still be held.
- **Set on the ground:** a dropped shield stands facing the way its bearer faced and stops shots, never blows, for anyone crouched within a cell behind it. The taller it is, the more it stops. Putting it down and taking it up take 2 seconds each, with no shield guarding meanwhile, and anyone may take it.
- **Bash,** learned on first holding a shield, is an Unarmed blow: from a fist's harm to a light club's by the shield's weight, with stab from spikes and horns. A hit sets the target back 0.4 seconds.

## Blunt weapons

- Nine families: clubs, maces, hammers, flails, chains, staves, short sticks, whips and knuckledusters. **Only wholly blunt weapons belong here:** one whose rigid head cuts more than 10% counts as a blade. Whips are the exception.
- **Tools fight as the family they are most like:** a crowbar as a club, a pickaxe as a hammer, a shovel as a staff.
- **Knuckledusters use the Unarmed skill** (owner) and add their weight, metal and quality to the punch.
- **Whips and chains entangle.** A player's blow with a chain, a cord weapon or a three-section staff always trips or slows a mob, and other whips do 10% to 50% of the time by skill, unless it is entangled already.
- **Blows are heard,** by weapon: 1 cell for a cosh or a cord, 4 for wood, bone and leather, 8 for metal and fists, 16 for a whip's crack.
- **Hidden parts** (a spike in a walking stick) are known only to the one holding the weapon: other clients are sent it without them. From 25% skill, a blow at its target's weakest place uses the part when that gets more through the armour there.

## Shooting and throwing

- **One ability, Ranged Attack,** for every bow, crossbow, sling, blowgun, spear-thrower and thing made to be thrown. It is learned on first holding one, and refused in The Way Inn.
- **Every shot is a real thing in flight.** It flies until it meets a creature, a wall or the end of its strength, then lies there to be picked up. Whoever is in the way is hit. A shot meets no Defence: **missing is the spread of the shot,** 2° to 6° by weapon, narrowed by up to 70% by skill and changed by Perception. Other players stop a shot but take no harm.
- Where it hits, armour and criticals are as for blows, at any place facing the shooter.
- An arrow's harm goes by the square root of its energy, and a bow gives only the draw its shooter has the Strength for. Nothing flies further than 64 cells.
- **The ammunition leaves the pack only as it is loosed,** so calling off a draw costs nothing.
- **Reloading** is quick from a holder on the belt (quiver, bolt case, shot pouch) and four times slower from the pack. Spanning tools for crossbows only ever speed things up: the quickest of hands and tools is used, and without any the heaviest is merely very slow (owner). Metal bows exist but are rare and ask half as much Strength again.
- **Shots can break,** half the time on a wall, 40% on armour, 10% on flesh and 5% on the floor (first guess). Clay shatters on anything hard, lead bullets always bend on it, and stones never break. A broken arrow or misshapen bullet can still be shot, with 40% of the accuracy and half the harm. Arrows left in a creature are found on its body.
- Fire arrows add half a Health that armour doesn't stop. That is little on purpose until there is more to burn.
- Weapons that are also good in the hand are one item with both uses: a javelin or throwing knife is a blade, a knobkerrie a club.
- With a target it shoots at them from where the shooter stands. With none, the next click or tap chooses the spot.

### Coming back, and holding on

- **Boomerangs** return if they hit nothing, and are caught by skill and Agility: half the time unskilled, never over 95%, from within a cell and a half.
- **Lines** pull back nets (10 m), harpoons (12 m), lassos and thrown clubs on a strap (3 m), whatever stopped them.
- **Bolas** trip for 2 seconds if they catch the legs, then slow by 40% for 6 more. **Nets** hold for about 8 seconds and **lassos** for 6 while their thrower stays in reach. That is longer by skill and quality, shorter by the target's Strength, halved for one holding a blade, and always 2 to 20 seconds. Holding harms nobody. A net or lasso holding a creature lets go and lies where the creature stands when its thrower disconnects (owner).

### Poison on weapons

- A harmful paste coats a blade, a sheaf of 24 arrows, or a handful of 6 darts. A blade keeps it for 3 hits, anything shot or thrown for 1 (first guess).
- It gets in only through a cut or stab that did harm, so armour stops it and blunt weapons can't use it. It drains Health over 10 seconds and lowers attributes for longer. What it does counts as the striker's.
- It works on mobs only, as players can't fight each other. Venomous creatures bite by the same rule.

## Learning from fights

Every blow that lands practises its weapon's skill, and Dual Wielding with two; being attacked practises Defence with what is held; shooting practises the weapon's own skill. How practice builds up, and how familiar foes teach less, is in [characters](characters.md#practice).

## Decided, not built

- **Being hit interrupting a wind-up,** through an opposed check and never automatically. Only a bash sets anyone back so far.
- **Injuries** by place, like RimWorld's but lighter.
- **Shields:** a neighbour's shield covering your weapon side in a shield wall; hooking and trapping with those made for it; arrows stuck in one adding weight; walking over a standing one costing as furniture does; mounted shields, once there are mounts.
- **Defend's recharge slowing a bow's draw,** as it slows blows.
- **Mobs** throwing javelins, bolas, nets and lassos, and entangling players, who would be held as by a spell; cutting themselves out of nets; poisoned ammunition; bashing; being slowed by Defend's recharge or a slung shield; town guards with heater shields and truncheons, once towns have guards.
- **Poison reaching players** from weapons mobs hold.
- **Siege engines** and anything else not carried by hand, as a plan of their own.
- **Throwing anything at all,** mostly as a distraction.
- **Work for the tools** that are only weapons so far (pickaxe, crowbar, shovel, threshing flail).
- **Archers' gear** (bracers, thumb rings, tabs) and recasting lead bullets. Left out on purpose for now: slingshots, kunai, stringing a bow, and damp weakening one.
- **The chigiriki's hidden chain,** which never comes into play because it strikes blunt as its weight does. It needs a rule of its own.
- **Telling a player** when they are out of position.

## Where to look

- Rules: [combat](../shared/combat.md), [protection](../shared/protection.md) (armour's figures), [hit location](../shared/hit_location.md), [shield](../shared/shield.md), [blunt](../shared/blunt.md), [blade](../shared/blade.md), [ranged](../shared/ranged.md), [coating](../shared/coating.md), [energy](../shared/energy.md), [noise](../shared/noise.md), [blood](../shared/blood.md), [durability](../shared/durability.md).
- Server: [server](../server/server.md), [arena](../server/arena.md).
- On screen: [target](../client/target.md), [abilities](../client/abilities.md), [damage numbers](../client/damage_numbers.md), [entities](../client/entities.md) (health bars and flashes).
- Research: [bladed weapons](../research-bladed-weapons.md), [blunt weapons](../research-blunt-weapons.md), [ranged weapons](../research-ranged-weapons.md), [shields](../research-shields.md).
- Players' pages: [fighting](../../fighting.md), [weapons](../../weapons/index.md), [blunt weapons](../../blunt-weapons/index.md), [ranged weapons](../../ranged-weapons/index.md), [shields](../../shields/index.md).
