# Magic

Spells are designed by the player from parts, not picked from a list. This covers how a spell is built, paid for, cast and resisted, and the spellbook and scrolls.

See also: [characters](characters.md) (Mana, checks, skills), [combat](combat.md), [mobs](mobs.md) (which mobs cast), [crafting](crafting.md) (ink and parchment), [looks and sound](looks-sound.md) (how spells are drawn).

## One ability, many spells

Everyone has one Magic ability, which opens the design panel. Spells are not abilities themselves: a finished design is kept in the character's spellbook and put on the action bar. There is no fixed list of spells to learn, because the point is putting parts together (owner).

## How a spell is built

- **A spell is up to 10 steps in order.** Each step holds either *wheres* (how the magic gets somewhere) or *effects* (what it does), never both. A spell that starts with effects lands them on its caster.
- **What a step hits is where the next step starts.** Missile, then Surround, then Fire: the missile finds a creature, and the fire burns the ring round it.
- A later where that hits nobody leads on from the place it ended. A Point ends nowhere, so one that finds nobody ends the spell. A first step that hits nobody makes the spell fizzle, unless its first effect can do something to a place, such as Fire at a fireplace.
- A spell can't end on a where, as that would do nothing.
- A step holds at most 5 wheres and at most 100 effects. The same part again makes it stronger, exactly as casting it twice would. The panel shows each one added and never a count (owner).

### Wheres

| Where | What it reaches | The same again | Opens at Magic |
|---|---|---|---|
| **Touch** | everyone within arm's reach, 45° either side of ahead | a wider arc | 0.17% |
| **Missile** | the first creature in its way, up to 8 cells, at 16 cells a second | faster | 1.3% |
| **Surround** | a ring one cell wide round its middle, but not the middle | a ring one cell wider | 4.5% |
| **Beam** | everyone along a line of up to 8 cells | another beam, 22½° to a side | 10.7% |
| **Point** | exactly the target, at once, up to 8 cells away | one more creature, the nearest on the same side | 20.8% |

- They open in that order. The number open is the cube root of six times the Magic percentage, rounded down. Every effect is open from the start.
- A missile flies to the spot its target stood on when it was sent, so it can be stepped out of the way of, and anyone who steps into its way is hit. Walls stop missiles and beams; fog and steam only hide what is behind them.
- Nothing reaches through walls. Ranges, arcs and speeds are first guesses.

### Wheres in one step, or in several

- **Merged in one step,** each leads on from what the one before hit, and the effects land on everything any of them hit. Missile and Surround together burn the target and everyone round it.
- **In separate steps,** only the last one's hits are kept. Missile, then Surround, burns the ring and spares the one hit.
- Only the very first where uses the caster's target.

### Filters: Self, Friend and Enemy

- They go on the first where only, and cost nothing.
- **Self means "ignore my target and do me instead"** (owner). It aims the first where at the caster and limits nothing it hits, so Self with Surround is a ring round the caster whoever is targeted. With Point it adds the caster to those picked: friends, or enemies with Enemy set too.
- **Self can't go on Touch, Missile or Beam** (owner), as they never hit their own caster. The panel greys it and says why. A spell saved with it before that stays in the book, but can't be cast until it is changed.
- **Friend and Enemy** take the target if it is on that side, else the nearest on that side in reach, else the spell fizzles. They also limit what the first step can hit, letting missiles and beams pass everyone else.
- A player's friends are their group and the companions on their side; enemies are creatures unfriendly to them; everyone else is neutral.

## What effects do

There are 18, each with its own skill. Each counts for more the better that skill, and lasting effects last longer the more there are of them.

| Effect | What it does | Reversed by Void |
|---|---|---|
| **Heal** | restores 12 Health, rising to 120 at full skill | harm |
| **Fire** | harm on the same line; lights a fireplace with kindling in it; dries the wet | cold, which also harms |
| **Water** | wets for 30 seconds, halving fire's harm; puts fires out | ice: slows by a third for 10 seconds, and freezes water to walk on for a minute |
| **Air** | knocks away 1 to 2 cells, at most 5 | pulls in, no further than beside whoever it came from (owner) |
| **Earth** | holds still for 3 seconds | Stoneskin: 15% to 30% less harm from blows, never more than 75% off with everything worn (owner) |
| **Poison** | harm over 10 seconds | cures poison |
| **Curse** | the target's blows do 15% to 30% less harm | lifts curses, on what is worn too |
| **Illusion** | 25% to 50% more Defence | ends illusions |
| **Warding** | 25% to 50% more resistance to magic | ends every spell's effect, good and bad |
| **Blessing** | 25% to 50% on every attribute | weakness: 15% to 30% off |
| **Haste** | 25% to 50% quicker, at most double | slow: 15% to 30% off |
| **Calm** | a creature stops fighting and fleeing for 15 seconds, until harmed | fear |
| **Levitate** | over holes and water for 15 seconds | brings it down |
| **Teleport** | the next move goes at once to a place in sight, in a clear line, within 10 cells | held from teleporting |
| **Light** | glows for 2 minutes, 6 to 12 cells, at most 16 | darkness: no light of one's own |
| **Identify** | tells whether what is worn is magical, blessed or cursed; finds secret doors and traps near where it lands | hides it again |
| **Mana** | hands over half to all of the spell's cost, shared by those hit | drains it, giving it back; all of a spell's Manas together give and give back at most the cost |
| **Void** | reverses every effect after it in its step | |

- Where no time is given it is 30 seconds. What takes away (Stoneskin, Curse, slow, weakness) never passes 75%. What adds (Blessing, Illusion, Warding, Haste) at most doubles (owner).
- **A second Void puts things back.** A step of Void alone dispels: each takes one count's time off whichever spell effect would end soonest. It touches only what spells did, never food, potions, coatings or fungi.
- **There is no hit or miss in combat,** which is why Illusion raises Defence and Curse softens blows, not a chance to miss.
- **Mixtures.** Fire with Water is steam: half as much harm again as fire, fires put out, and a cloud nobody sees through for 5 seconds a pair. Water with Air is fog: harmless cover for 20 seconds a pair, thicker with more but never as thick as steam. A mixture not in the table simply does each of its parts.
- **Casting a lasting effect again** adds its time to what is left and keeps the stronger of the two. Strength never adds up across casts.
- Mobs keep spells' effects as players do, but can't be made wet, lit, floated or teleported.
- What a spell leaves on a place (ice, a cloud) is kept by the server for its time and never saved, and comes and goes for creatures there whether or not a player is. Ice cast on ice lasts longer. Creatures walk on it too, and one it thaws under is in the water by the same rule as players (owner). Fog as a rule is in [movement and senses](movement-senses.md).

## Resisting

- **Harm is shared out, never all or nothing.** What gets through is power ÷ (power + resistance), where resistance is Aura with the Warding skill. It is the way Defence shares a blow, and works the same for poison, drained Mana and how far Air pushes.
- **What can't be shared is a contest** at the same odds: being held still, Calm and Fear against Will with Warding; chills, curses, slowing and weakness against Aura with Warding.
- Taking an effect away is never resisted. Whoever was held still by it can act at once.
- **A player's spells never take the caster or any other player below 1 Health.** They can still hurt friends, so where a ring lands matters.
- Mobs cast through exactly the same steps and rules, from a list of spells the server keeps, so what a player learns by watching them is true. Theirs do a quarter of the harm and can kill. See [mobs](mobs.md).

## What a spell costs

- **An effect costs 5 Mana less the cube root of its skill's percentage,** and never under 1: 5 untrained, 3 at 8%, 1 from 64%. Each effect in a step after the first adds 1 more.
- **A where costs its place in the order (1 to 5) for each one of it,** and 1 more for each after the first. Its own Form skill takes off up to half, never leaving under 1. So Touch with Heal is never cheaper than Heal.
- **Steps multiply together,** and so do wheres merged in a step. Effect steps with no where between them cost as if they were one step (owner). Untrained, Heal costs 5, two Heals 11, a Healing Missile 10, and Missile, Heal, Surround, Fire 150. A new character has about 20, so long spells come with Mana grown and skills learned.
- Filters are free.
- **Mana is paid all at once when the first step lands.** A spell called off, or one that fizzles, costs only the time.

Mana is the real limit on a spell. The caps on steps, wheres and effects only keep one spell to what a server can work through and a screen can draw. For the same reason one step passes on at most 500 hits, the nearest to where the spell was aimed, and at most 200 of its wheres and missiles are drawn (first guess, for the owner to check).

## Casting

- A spell winds up before its first step, and moving or Esc calls it off until then. After that its steps run by themselves whatever the caster does.
- Effects land with the where that carried them. The next where after an effect comes a second later, falling to half a second at 100% Magic. The wind-up quickens the same way.
- **A spell with no where can be cast anywhere,** on the world map and in the Hall too, on the caster alone. One with a where, in any step, needs a level to stand on. In [The Way Inn](way-inn.md) no spell reaches anyone but its caster.
- **By itself:** a spell that only helps is cast when its target is down to a quarter of their Health. One that only harms is cast when an enemy targeted is in reach. One that does both, or neither, is cast only by hand, as no rule could guess when it is wanted.

## Skills and practice

| Branch | Skills | Leans on |
|---|---|---|
| **Arcane** | Fire, Water, Air, Earth, Void, Teleport, Haste, Levitate, Mana | Intellect |
| **Divine** | Healing, Warding, Blessing, Curse, Poison, Calm | Empathy (Warding also Aura) |
| **Insight** | Identify, Illusion, Light | Perception and Intellect (Illusion: Intellect and Will) |
| **Form** | the five wheres | Intellect and Will |

- **A skill grows only when it changed something:** Health restored, harm done, a fire lit. Otherwise magic would be trained by healing the healthy. A where grows when an effect it carried did something, and Void when what it reversed did.
- Practice is 8 at a time and at most once every 5 seconds a skill, as in a fight.
- There is no Wild branch. Animals are a Social skill, plants belong to Earth and weather to Air.
- Fighting slowly wears Magic down if it is left aside, but casting never wears down fighting. See [characters](characters.md#rust).

## Spellbook, panel and action bar

- **A spellbook holds 100 spells,** with names up to 40 characters. One left without a name is called after its parts (Healing Missile, Ball of Fire). A new character's book has Heal and Healing Missile. The same design is never kept twice.
- The Magic panel has two tabs, Design and Grimoire. Grimoire lists the book, favourites first. Edit loads a spell into Design, where Replace changes it in the book and on the bar, and Save keeps it as a new one.
- Cost and faults show while a spell is being built, by the same rules the server checks. Wheres not open yet are pale and say what Magic they need, so players can see what is ahead.
- **The bar holds a spell by its design,** not its name, so renaming changes nothing. One taken out of the book stays in its slot, greyed.
- A spell's popup gives numbers for the caster as they are now, before any resisting, since nobody can know how much a target will shrug off.
- A spell with Identify can also be cast at one item from its menu. Only that item is identified, and the rest of the spell lands on the caster.

## Scrolls

- A scroll holds one spell. Scribing one takes 20 g of Parchment, a tenth of a bottle of Ink and the spell's Mana, and the scribe must be able to cast it.
- Learning puts the spell in the book and uses the scroll up. Someone who knows it already keeps the scroll.
- A spell can be learned before its wheres are open, and cast once they are. Otherwise a good scroll would be useless to the very people who want it.
- Herbalists sell a few any beginner can cast. Hirelings learn new spells the same way: see [social](social.md).

## Decided, not built

- **Rune magic** (owner), a second kind of magic that costs time and not Mana. Runes a character knows are written on places and things as words of a runic language, and wait there until something sets them off: traps, transport and longer-lasting effects, where a spell acts at once on a target. A sentence is one to five runes: when, do, with what, and an ending. How long it lasts and how often it works go by what it is made in, from dirt to stone inlaid with gold, and anyone with the tools can erase it. Rune magic affects everyone unless the sentence says otherwise, but never takes a player below 1 Health when another player wrote it. The language and every rule are in the [endgame](../endgame.md).
- **Cursing an item** chosen from the inventory, so that it can't be taken off.
- **Darkness on a place,** and Light on a place kept for those who come later. At present a light on bare ground is only seen by those there when it was cast.
- **Calm and Fear on players.** They work on creatures only. What they would do to a player isn't settled.
- **More mixtures.** The owner is to choose them.
- **Rare effects learned from trainers or books** (Teleport, say). Every effect is open from the start until there are trainers (owner).
- **Mobs designing spells of their own.** They cast from the server's list, and never yet choose one meant for escaping.
- **Fire lighting lanterns,** once a lantern can be unlit.
- **Magical traps**, written in runes, for Identify and Dispel to work on: see [places](places.md).

Claude's choices the owner has yet to check: merged wheres multiplying their costs, how strong and how long each effect is, fog's thickness, and the caps on a step.

## Where to look

- Rules: [spell](../shared/spell.md), [grimoire](../shared/grimoire.md) (mobs' spells), [spell scrolls](../shared/spell_scroll.md), [magic](../shared/magic.md) (Heal's amounts), [fog](../shared/fog.md), [skill](../shared/skill.md).
- Server: [server](../server/server.md).
- On screen: [the Magic panel](../client/spell_design.md), [spell popup](../client/spell_popup.md), [abilities](../client/abilities.md) (the Grimoire tab and the bar), [animation](../client/animation.md) (casting gestures), [dungeon map](../client/dungeon_map.md) (spells drawn).
- Players' page: [magic](../../magic.md).
