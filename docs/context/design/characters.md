# Characters

What a creature is and what it is good at: kinds, attributes, Health and Mana, skills, abilities, difficulty and dying, and hidden alignment. Players and mobs share one sheet: a player is steered by a person, a mob by rules.

See also: [combat](combat.md), [magic](magic.md), [mobs](mobs.md), [movement and senses](movement-senses.md), [items](items.md), [quests](quests.md), [social](social.md).

## Three kinds of thing on the sheet

**Attributes are capacity, skills are competence, abilities are named actions.** Attributes say what a body, mind and spirit can do; skills say what has been learned; an ability draws on both. They are kept apart so that more attributes don't mean more crossed formulas.

**Every contest can go either way.** The chance is a ÷ (a + b), rolled in whole numbers. Something ten times weaker still wins about one time in eleven, so there are lucky escapes and no place a character can never risk going (owner). A side's power is the average of the attributes a skill leans on, times the skill's total, so doubling either doubles it. A skill never counts below 10%, so the untrained are poor at something and not hopeless.

## Kinds and bodies

- **A kind is a row of data:** its body, size, weight, speed, median attributes, starting skills, abilities, and the looks it may have. Size is separate from looks: a character's chosen height only scales the model (90% to 110%) and never touches a rule.
- **A body is a list of locations,** each with the layers it takes and how many places. An item fits if the body has all its locations at its layer. Different bodies simply have different locations (forelegs, wings), so there is no list of which item suits which kind. The rules for putting things on are in [items](items.md).
- **Bodies are worked out from a few proportions beside a person's** (owner), so a new kind is a row of numbers. Every body has one general layout: a spine that tilts from upright to level, limbs with roles, and parts such as tails and horns as numbers. That is what lets a taur be a beast with a person's upper body, wear a person's armour there, and lets one body turn into another.
- **Six size bands** go by the largest dimension, Tiny to Giant, at 1, 3, 4, 6, 9 and 12 quarters of a person. Players may only be kinds that fit in one cell (owner).
- **Ten peoples are playable:** birdfolk, dwarves, elves, goblins, halflings, humans, kobolds, lizardfolk, minotaurs and orcs. All share a person's medians (100) and differ by their bonuses. Other kinds have medians of their own.
- **Every kind has the same 54 points of bonus.** What a kind sets for itself comes first (a minotaur's Strength 30 and Toughness 20) and the rest is shared evenly among its other attributes, so no people is simply better. The values are placeholders.
- **Gender** is Male, Female or Neutral (the default), for every creature. Each adds 2 to every attribute of one row: Male Body, Female Mind, Neutral Spirit. The totals match, and it is a nudge, not a big part of anything (owner). It is on the sheet and not among the looks because it touches rules. Mobs, animals included, roll 45% male, 45% female, 10% neutral. Its one effect on looks is that females have no beard.

### Changing kind

- What the new body can still take stays on. What it can't, cursed things included, drops where the creature stands, along with anything its new pack has no room for. Nothing is lost.
- So it needs ground, and is refused on the world map and in the Hall.
- **A physical shapeshift** takes the form's body and Body row: its size, speed, what it can wear, and its medians and bonus, still leaned by the character's own triangle. Mind, Spirit and gender stay the character's own, and the sheet remembers what they really are.
- It shows as about a second of one body blending into the other. At present only the debug menu changes a kind.

## Attributes

Nine, in a grid. Each row is one side of a creature, each column one way of being strong.

| | Power | Finesse | Resistance |
|---|---|---|---|
| **Body** | Strength: harm in melee, carrying | Agility: speed in a fight, balance, quiet movement | Toughness: Health |
| **Mind** | Intellect: arcane magic, reasoning, lore | Perception: noticing, aim | Will: Mana, resisting what is done to the mind |
| **Spirit** | Presence: leading, persuading | Empathy: divine magic, reading creatures | Aura: resisting magic and curses |

### Choosing them: three triangles

- Each row is a triangle with its attributes at the corners and a dot inside. In the middle all three are the kind's median; at a corner that one is 60% over it and the other two 30% under (first guess).
- The triangles sit on a ring and turn together. There are 4 points: each row has 1, and the last is shared by how high the rows sit. One row at the top has 2; two level rows have 1½ each. Rows below the middle get none of it, so every character leans somewhere. A whole extra point raises its row by 25% (first guess).
- A radar chart behind each dot shows the result, with an inner layer for the kind's and gender's bonus, so what was chosen and what was given can be told apart.
- **The client sends only the dots and the turn, as whole numbers.** The server works out the attributes, so a client can't claim any.
- Mobs roll the same values from their seed, near the centre.
- Triangles stay the same way up while they turn, and Reset and Random move only the dots, so an attribute never moves out from under the player.

### Making one

- **Every people starts dressed** in a small outfit of its own style, in its size, made only of pieces its body can wear (owner): no footwear for those on toes, hooves or talons, and no sleeves for wings.
- An account has up to 8 characters, a guest 1. A name to suit the people is suggested.
- If the server turns a character down for something the player can put right, such as a name already taken, the screen comes back with everything they chose and the reason under the name.

## Health and Mana

- **The most of each** is a fifth of an attribute (Toughness for Health, Will for Mana, so 20 at the median), plus 1 for each 24 hours of play, plus the square root of practice ÷ 25, plus bonuses. Practice is harm taken or Mana spent, and at most 20 counts in an hour, so standing in a fire is no way to grow. Growth is modest on purpose: a lucky hit must still matter to an old character.
- **Refilling** takes 5 minutes from empty to full, in a straight line. Health waits until 10 seconds after being hurt, starting an attack or harming someone else with a spell (owner). Mana always refills: casting by itself isn't fighting (owner).
- On a networked server both go on refilling while the player is away, which is accepted because monsters refill too (owner).
- Both are kept in thousandths, as whole numbers, so server and client refill exactly alike and small blows aren't lost to rounding. They are shown rounded up.
- When a bonus changes the most there can be, the share left stays the same, so taking a ring off and on neither heals nor hurts. The most Health is never under 1; the most Mana can be 0.
- A draining poison stops at 1 Health, unless it is a deadly one, which kills. A deadly poison waits while its eater is logged out, so nobody dies while away (owner). Dying cures poisons.

## Bonuses and effects

- Bonuses from worn things and effects are totalled afresh each time and rounded once, never added and later taken off, so they can't drift. They are never written into the attributes themselves.
- An effect can start later than it was laid, and can be hidden. A hidden one is left out of what the client is told until the character recognises it, so a delayed poison is never shown wrongly, only not shown.
- **Requirements never refuse an item.** One too demanding works less well: its good bonuses grow in a straight line from nothing at half the requirement to all of them at the requirement, while its bad ones always count in full. The wearer's own attributes are checked, with effects but without other worn items, or two items could hold each other up.
- **Armour asks by its weight for the area it covers,** not by the piece, so a whole set asks the same all over. Armour that bends asks Agility; rigid armour, and anything over 600 mg a square centimetre, asks Strength (steel plate about 110). Bows and crossbows ask Strength by their draw, shields by their weight.

### Carrying

A Medium creature of median Strength carries 30 kg: more by Strength, by size, and by Weight Training, which doubles it at 100%. Past half of that a creature is burdened and has 75% of its speed; past all of it, overloaded, 40%.

## Skills

### The tree

- A strict tree with nine branches at the top: Combat, Magic, Athletics, Stealth, Survival, Gathering, Crafting, Social and Lore, at most four levels deep. The nodes are a draft the owner may change at any time, so saves keep a skill's path and not its number.
- **Learned by doing** (owner). A character knows a skill once they have practised it, and only known ones are shown.
- Each node names the attributes it leans on and its children inherit them unless they say otherwise, so combinations are written once a branch.
- **Defending is under Melee,** by type of weapon, unarmed and the four kinds of shield, because attack and defence overlap and each should build the other (owner). Ranged has no defence of its own; Dodging is in Athletics.
- **Runes are hidden skills** (owner): each of the 32, under a tenth branch, Runes, which is hidden too. They are on no list of skills, and their percentages are never shown as numbers. A rune is known once it has ever reached 50%, so rust can slow its writing but never takes it away. What a gate gives goes to that rune alone; only practice flows up to Runes. They lean on Intellect and Will (Claude). Becoming another kind of creature for good keeps them (Claude).
- Fighting unarmed is a skill for each kind of body, so a shapeshifted character practises the form they are in.

### Practice

- **Practice flows up, halving at each level, and a check adds the values along the whole path.** So a lifelong brawler picking up a sword for the first time still beats someone who has never fought.
- **A node's value is the cube root of its practice:** 100% is 1,000,000. Not a square root, which grew far too fast.
- A skill counts only its largest practice in any 5 seconds, so a quick weapon teaches no faster than a slow one.
- Fighting without a pause reaches 10% in about 10 minutes, 25% in under 3 hours, 50% in about 22 and 100% in about 174.
- **Familiar foes teach less.** Each 5 seconds spent fighting a kind of creature counts, and familiarity is the square root of that count. Practice is in full until familiarity passes the skill's own percentage, then halves for every 10 points beyond, so farming one kind stalls.
- A kill counts for everyone who harmed the creature in the last 2 minutes and is still on its level.

### Rust

- **Only Melee rusts from disuse:** after 8 hours of play without use, one step an hour, each 1% of what is above the floor. The floor is half the best that skill has been, and relearning up to that best is twice as fast.
- **Opposition** wears down what has been set aside: combat wears Magic, and melee and ranged wear each other. A link goes one way and hits only the node it names, never its children, so an hour's fighting costs a mage a little of Magic itself and nothing of each spell. A node can't oppose its own ancestor or descendant.
- Each node has one clock for both, so causes never stack, and using a skill pushes its own clock on. Someone who uses both sides keeps both.
- Only play time counts, up to 5 minutes after the player last did something. Time away never costs anything.

## Abilities

- An ability is **active** (done when asked), a **toggle** (Sneak) or **passive** (Night Vision). It costs energy; a cooldown exists only where one is needed, as for Defend and potions.
- **Ways to know one:** from the body worn (Attack, Defend, Magic, Sneak and Search for everyone, Kick for anything with legs, Flutter, Trample and Night Vision for some kinds), so a shapeshift changes them; from a known skill (the crafts); or learned once and kept, usually on first holding what it needs (an empty bottle teaches Collect Water, a one-handed axe Fell Tree, a bow Ranged Attack).
- Some also need a tool or a bench, and are greyed without it.
- **The action bar** has ten slots for active abilities, foods, potions (by exactly what is in them) and spells, each in one slot at most. The client asks for changes; the server applies the same rule and answers with the bar. A new bar holds Heal, Attack and Magic, in that order (first guess).
- **Automatic slots take turns in bar order:** the first whose time has come is used, so arranging the bar is how a player chooses to fight (owner). Only Attack, Ranged Attack, Defend, Bash and spells may be automatic, never foods or potions. What is asked for by hand goes first.
- **Colour says what an ability leans on:** its background blends the rows' colours (Body red, Mind blue, Spirit green). Active ones are darkened, passive ones pastel, and skills use the plain colours between.

## Difficulty and dying

Kept per character. A server allows some of the four; a character on one it stops allowing moves to the nearest, the easier on a tie.

| | Harm from creatures | Refilling | Dying costs |
|---|---|---|---|
| **Easy** | four fifths | twice as fast | nothing |
| **Normal** | full | normal | 8 hours of rust |
| **Hard** | six fifths | normal | 24 hours of rust, and everything but plain clothes on the Skin layer |
| **Ironman** | six fifths | normal | everything, and the character |

- Easy, Normal and Hard can be changed at any time. Ironman is chosen only when making a character, and a player can't move to or from it. A server's rules can.
- Only harm from creatures to players is scaled, so mobs fighting each other are the same for everyone.
- Hard and Ironman also see only ahead of them: see [movement and senses](movement-senses.md).
- **Dying is meant to be mild** (owner). The rust falls on every skill, whatever its clock says, but 8 hours of it takes a 50% skill only to 49.3%, and 24 hours to 48.1%.
- A character who dies wakes in their own bed at [The Way Inn](way-inn.md) with full Health (owner), keeping what they carry except as above. What Hard and Ironman drop, with all that is tied to the belt, lies where they fell. On Hard, where nothing left lying would last (the world map, the Hall, the inn), it is put away in their own room instead. Dying ends every poison, wound and harmful spell on them, and whatever was under way: a cast, work at a craft, and the time owed for either or for being held. What helps them runs on.

## Alignment

- A hidden number from −1000 (evil) to +1000 (good). Rules go by bands, never the number: Evil at −300 or lower, Good at 300 or higher, Neutral between.
- **It is never sent to a client.** Only debug tools show it.
- Players start at 0. Mobs of people kinds roll within 250 of their kind's leaning: hostile peoples −400, halflings and beggars +150. Animals have none, as they act by instinct and not by choice.
- **Only deeds move it,** and it never drifts. Killing an evil creature, or one that started it, costs nothing. Killing a neutral one costs 10, a good one up to 60. Rescues (+20), escorts (+15) and help (+5) through quests raise it; betraying a quest (−30) or finishing a dark one (−20) lowers it. All are first guesses.
- Some quests are offered to one band only, and nobody else is ever shown them. See [quests](quests.md).

## Decided, not built

- **Specialising.** A deliberate, permanent choice at any level but the top, one in each group of siblings, as many as can be earned. Every skill is capped at 100%; a specialised one may reach 120%, and its siblings are then capped as far under 100% as it is over. It is earned by reaching about 80%, finding a way in (a trainer, a book, a special item), choosing to try, and finishing a quest that usually includes reaching 100%. Shields can be specialised, weapon types under Defence can't. Unused, the part over 100% falls about a point per 24 hours of play. It would show as a second ring on the skill's circle.
- **Practising runes** (owner) by writing them and by disarming magical traps. Writing in the air needs 100% in Runes and in every rune written. See the [endgame](../endgame.md).
- **Attributes growing through use,** far more slowly than skills, and slower the further above the starting value.
- **Learning speed by attribute:** practice times a root of the attribute against the median, so first choices count and months of play catch up.
- **Rust set skill by skill,** with siblings in use slowing it or raising its floor. Heavy armour wearing down Sneaking is the owner's example of a link still to add.
- **Abilities that mix branches by weight,** practising each skill in the same share (throwing a spear as half spear, half throwing).
- **Dodge as an ability,** from Dodging with Anticipation against a blade, or with Observation against a trap. Anticipation and the light and heavy armour skills are in the tree and do nothing yet.
- **Disguises:** an illusion that changes looks only. Every rule keeps the real kind, and other players' clients are told only the disguised one, so none can see through it.
- **A kind's senses as abilities** (a wolf's nose), so they come with a form.
- **Real bonuses for each kind** in place of the placeholders.
- **In the final battle,** what Hard drops on dying goes into the chest in your room. Part of the [endgame](../endgame.md).
- **Learning Alchemy before using it.** Everyone is given it for now.
- **Alignment's visible effects:** timid animals coming nearer good characters and keeping further from evil ones, and hints from townsfolk. How killing another player moves it is to be settled when players can fight each other.
- **Starting classes:** ready-made settings for the triangles with a better starting kit. The details aren't settled.
- **A smaller purse to start with** than the 1 gold given for testing. The amount is to be settled when prices are balanced (owner).
- **Attributes shown as nested bars,** with fewer numbers.
- Investing in businesses and becoming a mayor are ideas only, not planned.

## Where to look

- Rules: [creature](../shared/creature.md), [gender](../shared/gender.md), [vitals](../shared/vitals.md), [bonus](../shared/bonus.md), [requirement](../shared/requirement.md), [skill](../shared/skill.md), [ability](../shared/ability.md), [difficulty](../shared/difficulty.md), [alignment](../shared/alignment.md), [name](../shared/name.md), [body](../shared/body.md).
- On screen: [character creation](../client/character_create.md), [character select](../client/character_select.md), [Character tab](../client/character.md), [Skills tab](../client/skills_page.md), [abilities and the action bar](../client/abilities.md), [Health and Mana](../client/vitals.md).
- Players' pages: [making a character](../../making-a-character.md), [difficulty](../../difficulty.md).
- Research: [creatures' bodies](../research-creatures.md).
