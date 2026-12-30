---
title: Sound
nav_order: 32
parent: Gameplay
---

# Sound

The game plays music and sound effects. What a sound effect tells you depends on what your character can hear, and every sound heard on the map can be shown as a marker, so you can play with the sound off. Footsteps, doors, things you handle, trades, tree felling, weather, fires, spells, weapons, bows, creatures dying or calling, and traps have sounds, and so does the interface. A few things don't yet, such as critical hits and most kinds of work, but every place they will play is already in the game, ready for them or for a mod.

## Settings

**Settings › Audio** has a slider for each kind of sound, each with its own mute:

| Slider | What it covers |
| --- | --- |
| General Volume | Everything. |
| Music Volume | The music. |
| Effects Volume | What happens near you: blows, spells, doors, things you pick up, and your own steps while you sneak. |
| Ambience Volume | The world round you: rain, wind, thunder, fires, and your own steps while you walk. |
| Interface Volume | Buttons, tabs, panels and notices. |

The same page has **Sound Markers**: Off, Only Sneaking (while you sneak), or On (the first choice).

## What you hear

A sound is made somewhere, as loud as what made it: a sword blow is louder than a dagger's, a kicked door louder than one opened. Walls, closed doors and fog muffle it on its way. Then your character's hearing decides whether it reaches you, and how loud: a creature with keen ears hears what you would miss. An oil or pitch [trap](traps) bursting is one of the loudest, and comes through wooden walls more easily than stone ones.

You don't listen alone. Your own companions and the members of your group on the same level, within about 20 cells of you, listen for you, each with their own ears. You hear a sound as loudly as the one who heard it best, from where it was made, so a pet's sharp ears can tell you of something behind a wall.

Sounds you can see being made play as they happen. Sounds made out of your sight are told to you by the server, only if someone listening for you heard them, and only by what made them (a blow, a door, a call, an explosion), never by who.

Your own steps play softly as ambience while you walk. While you sneak they move to Effects and show a marker, so you can hear and see how loud you are.

## Sound markers

Each sound heard on the map shows where it was made: a pale circle with arcs on either side (three for a loud sound, two for a quieter one) and a short wave through it. It shows as strongly as the sound was heard and fades over a second. A sound made off the screen is pinned at its edge, in its direction. Markers show whatever the volumes are, with the sound muted too, and never for interface sounds.

## Sounds for mods

Every sound the game plays has a **key**, a name in parts joined by dots, such as `ui.press`, `step.grass` or `combat.hit.cut.hard`. What plays for each key is set in **sound banks**: files ending `.sounds.ron` in the game's `assets/sounds/banks/` folder.

The game's own bank is `game.sounds.ron`. A mod adds its own bank beside it, `<name>.sounds.ron`; banks are read after the game's in order of their names, and a key in a later bank replaces the same key in an earlier one. In a browser only the game's bank is read.

A bank looks like this:

```ron
(
    sounds: {
        "combat.hit.cut": (files: ["sounds/my_mod/slash_1.ogg", "sounds/my_mod/slash_2.ogg"], gain: 0.8, pitch: 0.05, channel: Effects),
        "weather.rain": (files: ["sounds/my_mod/rain.ogg"], channel: Ambience, looped: true),
    },
)
```

Each key's entry has:

| Field | Meaning |
| --- | --- |
| `files` | The sound files, by their paths in `assets/`. One is picked at random each time. A file that is missing or can't be played is left out, with a warning in the log |
| `gain` | How loud it plays: 1 is as recorded (if left out), 0.5 half that |
| `pitch` | How far the pitch may stray each time, as a share: 0.05 is up to 5% higher or lower. 0 if left out |
| `channel` | Which volume in Settings it goes by: `Effects` (if left out), `Ambience` or `Interface` |
| `looped` | `true` for a sound that plays round and round, such as rain. `false` if left out |

**Fallback:** a key with no entry plays its parent's sound, the key with its last part taken off: `combat.hit.cut.hard` plays `combat.hit.cut`'s, then `combat.hit`'s, then `combat`'s. A key with nothing at any level plays nothing. So one entry for `step` gives every footstep a sound, and an entry for `step.snow` gives snow its own. Keys only differ where a sound could differ, so a bank can be as broad or as fine as you like.

A server or mod can also send its own keys, played the same way.

## Every key

Each key the game plays, by group, and what plays for it in the game's own bank: its own sound, another key's by fallback, or none yet.

### `ui`

The interface: using a control (by kind), panels and dialogs opening and closing, notices.

| Key | Sound |
| --- | --- |
| `ui.choice` | Its own |
| `ui.choice.colour` | `ui.choice`'s |
| `ui.choice.select` | `ui.choice`'s |
| `ui.choice.tab` | Its own |
| `ui.choice.toggle` | `ui.choice`'s |
| `ui.key` | Its own |
| `ui.notice` | Its own |
| `ui.panel.close` | Its own |
| `ui.panel.open` | Its own |
| `ui.press` | Its own |
| `ui.slide` | Its own |
| `ui.switch` | Its own |
| `ui.switch.details` | Its own |

### `step`

Footsteps, yours and others', by the ground underfoot (snow where it lies).

| Key | Sound |
| --- | --- |
| `step.dirt` | Its own |
| `step.floor` | Its own |
| `step.grass` | Its own |
| `step.gravel` | Its own |
| `step.ice` | Its own |
| `step.mud` | Its own |
| `step.snow` | Its own |
| `step.stone` | Its own |
| `step.stone.rough` | `step.stone`'s |
| `step.water` | Its own |
| `step.wood` | Its own |

### `door`

Doors opening, closing and breaking, and a locked or stuck one refusing you.

| Key | Sound |
| --- | --- |
| `door.break` | Its own |
| `door.close` | Its own |
| `door.locked` | Its own |
| `door.open` | Its own |
| `door.stuck` | Its own |

### `item`

Things you handle: picking up, dropping, wearing, taking off, moving, throwing away, pouring.

| Key | Sound |
| --- | --- |
| `item.bin` | Its own |
| `item.drop` | Its own |
| `item.move` | Its own |
| `item.pick_up` | Its own |
| `item.pour` | Its own |
| `item.take_off` | Its own |
| `item.wear` | Its own |

### `busy`

Loops while someone is busy: picking, butchering, eating, drinking, setting something down, working.

| Key | Sound |
| --- | --- |
| `busy.butcher` | None yet |
| `busy.drink` | None yet |
| `busy.eat` | Its own |
| `busy.pick` | None yet |
| `busy.relight` | None yet |
| `busy.set_down` | None yet |
| `busy.work` | None yet |

### `tree`

Felling a tree: each chop, and its fall.

| Key | Sound |
| --- | --- |
| `tree.chop` | Its own |
| `tree.fall` | Its own |

### `pick`

Picking a plant, by what was picked.

| Key | Sound |
| --- | --- |
| `pick.fruit` | `pick`'s |
| `pick.fungus` | `pick`'s |
| `pick.herb` | `pick`'s |
| `pick.vegetable` | `pick`'s |

### `butcher`

A part taken from a body.

| Key | Sound |
| --- | --- |
| `butcher.taken` | Its own |

### `trade`

A trade completed: coins paid, or things exchanged.

| Key | Sound |
| --- | --- |
| `trade.coins` | Its own |
| `trade.exchange` | Its own |

### `weather`

Thunder after lightning (near or far, late by its distance), and rain and wind as loops.

| Key | Sound |
| --- | --- |
| `weather.rain` | Its own |
| `weather.thunder` | Its own |
| `weather.thunder.near` | Its own |
| `weather.wind` | Its own |

### `fire`

Lit campfires and hearths nearby, as loops.

| Key | Sound |
| --- | --- |
| `fire.campfire` | Its own |
| `fire.hearth` | Its own |

### `combat`

Fights: swings by weapon, bows drawn and loosed, hits by the way they harm and what they meet, blocks, misses, criticals, shots landing.

| Key | Sound |
| --- | --- |
| `combat.block` | Its own |
| `combat.critical` | None yet |
| `combat.defend` | None yet |
| `combat.draw` | None yet |
| `combat.draw.blowgun` | None yet |
| `combat.draw.bolas` | None yet |
| `combat.draw.boomerang` | None yet |
| `combat.draw.bow` | Its own |
| `combat.draw.club` | None yet |
| `combat.draw.crossbow` | Its own |
| `combat.draw.dart` | None yet |
| `combat.draw.lasso` | None yet |
| `combat.draw.net` | None yet |
| `combat.draw.sling` | None yet |
| `combat.draw.spear_thrower` | None yet |
| `combat.harm.bleed` | None yet |
| `combat.harm.poison` | None yet |
| `combat.hit` | Its own |
| `combat.hit.blunt` | Its own |
| `combat.hit.blunt.flesh` | `combat.hit.blunt`'s |
| `combat.hit.blunt.flesh.glance` | `combat.hit.blunt`'s |
| `combat.hit.blunt.glance` | `combat.hit.blunt`'s |
| `combat.hit.blunt.hard` | Its own |
| `combat.hit.blunt.hard.glance` | `combat.hit.blunt.hard`'s |
| `combat.hit.blunt.soft` | Its own |
| `combat.hit.blunt.soft.glance` | `combat.hit.blunt.soft`'s |
| `combat.hit.cut` | Its own |
| `combat.hit.cut.flesh` | `combat.hit.cut`'s |
| `combat.hit.cut.flesh.glance` | `combat.hit.cut`'s |
| `combat.hit.cut.glance` | Its own |
| `combat.hit.cut.hard` | Its own |
| `combat.hit.cut.hard.glance` | `combat.hit.cut.hard`'s |
| `combat.hit.cut.soft` | Its own |
| `combat.hit.cut.soft.glance` | `combat.hit.cut.soft`'s |
| `combat.hit.stab` | Its own |
| `combat.hit.stab.flesh` | `combat.hit.stab`'s |
| `combat.hit.stab.flesh.glance` | `combat.hit.stab`'s |
| `combat.hit.stab.glance` | Its own |
| `combat.hit.stab.hard` | Its own |
| `combat.hit.stab.hard.glance` | `combat.hit.stab.hard`'s |
| `combat.hit.stab.soft` | Its own |
| `combat.hit.stab.soft.glance` | `combat.hit.stab.soft`'s |
| `combat.killed` | None yet |
| `combat.loose` | Its own |
| `combat.loose.blowgun` | `combat.loose`'s |
| `combat.loose.bolas` | `combat.loose`'s |
| `combat.loose.boomerang` | `combat.loose`'s |
| `combat.loose.bow` | Its own |
| `combat.loose.club` | `combat.loose`'s |
| `combat.loose.crossbow` | Its own |
| `combat.loose.dart` | `combat.loose`'s |
| `combat.loose.lasso` | `combat.loose`'s |
| `combat.loose.net` | `combat.loose`'s |
| `combat.loose.sling` | `combat.loose`'s |
| `combat.loose.spear_thrower` | `combat.loose`'s |
| `combat.miss` | Its own |
| `combat.shot.holds` | None yet |
| `combat.shot.land` | Its own |
| `combat.shot.land.shatter` | Its own |
| `combat.swing.bash` | Its own |
| `combat.swing.blade.axe` | Its own |
| `combat.swing.blade.dagger` | Its own |
| `combat.swing.blade.knife` | Its own |
| `combat.swing.blade.longsword` | Its own |
| `combat.swing.blade.polearm` | Its own |
| `combat.swing.blade.shortsword` | Its own |
| `combat.swing.blade.spear` | Its own |
| `combat.swing.blade.sword` | Its own |
| `combat.swing.blunt.chain` | `combat.swing.blunt`'s |
| `combat.swing.blunt.club` | `combat.swing.blunt`'s |
| `combat.swing.blunt.flail` | `combat.swing.blunt`'s |
| `combat.swing.blunt.hammer` | `combat.swing.blunt`'s |
| `combat.swing.blunt.mace` | `combat.swing.blunt`'s |
| `combat.swing.blunt.staff` | `combat.swing.blunt`'s |
| `combat.swing.blunt.stick` | Its own |
| `combat.swing.blunt.unarmed` | Its own |
| `combat.swing.blunt.whip` | Its own |
| `combat.swing.kick` | Its own |
| `combat.swing.trample` | None yet |
| `combat.swing.unarmed` | Its own |

### `creature`

A creature dying.

| Key | Sound |
| --- | --- |
| `creature.death` | Its own |

### `breath`

A creature's breath: being drawn, which warns of it, and coming out, by what it is.

| Key | Sound |
| --- | --- |
| `breath.cold` | Its own |
| `breath.drawn` | Its own |
| `breath.fire` | Its own |
| `breath.poison` | Its own |
| `breath.steam` | Its own |

### `spell`

Spells: casting, how a spell is sent, missiles flying and landing, and each effect landing.

| Key | Sound |
| --- | --- |
| `spell.air` | Its own |
| `spell.anchor` | Its own |
| `spell.blessing` | Its own |
| `spell.calm` | Its own |
| `spell.cast` | Its own |
| `spell.cold` | Its own |
| `spell.conceal` | Its own |
| `spell.cure` | Its own |
| `spell.curse` | Its own |
| `spell.darkness` | Its own |
| `spell.disillusion` | Its own |
| `spell.dispel` | Its own |
| `spell.drain` | Its own |
| `spell.earth` | Its own |
| `spell.fear` | Its own |
| `spell.fire` | Its own |
| `spell.grounding` | Its own |
| `spell.harm` | Its own |
| `spell.haste` | Its own |
| `spell.heal` | Its own |
| `spell.ice` | Its own |
| `spell.identify` | Its own |
| `spell.illusion` | Its own |
| `spell.levitate` | Its own |
| `spell.light` | Its own |
| `spell.mana` | Its own |
| `spell.missile` | Its own |
| `spell.missile.air` | Its own |
| `spell.missile.anchor` | `spell.missile`'s |
| `spell.missile.blessing` | `spell.missile`'s |
| `spell.missile.calm` | `spell.missile`'s |
| `spell.missile.cold` | Its own |
| `spell.missile.conceal` | `spell.missile`'s |
| `spell.missile.cure` | `spell.missile`'s |
| `spell.missile.curse` | `spell.missile`'s |
| `spell.missile.darkness` | `spell.missile`'s |
| `spell.missile.disillusion` | `spell.missile`'s |
| `spell.missile.dispel` | `spell.missile`'s |
| `spell.missile.drain` | `spell.missile`'s |
| `spell.missile.earth` | Its own |
| `spell.missile.fear` | `spell.missile`'s |
| `spell.missile.fire` | Its own |
| `spell.missile.grounding` | `spell.missile`'s |
| `spell.missile.harm` | `spell.missile`'s |
| `spell.missile.haste` | `spell.missile`'s |
| `spell.missile.heal` | `spell.missile`'s |
| `spell.missile.ice` | Its own |
| `spell.missile.identify` | `spell.missile`'s |
| `spell.missile.illusion` | `spell.missile`'s |
| `spell.missile.land` | Its own |
| `spell.missile.levitate` | `spell.missile`'s |
| `spell.missile.light` | `spell.missile`'s |
| `spell.missile.mana` | `spell.missile`'s |
| `spell.missile.poison` | Its own |
| `spell.missile.slow` | `spell.missile`'s |
| `spell.missile.stoneskin` | Its own |
| `spell.missile.teleport` | `spell.missile`'s |
| `spell.missile.uncurse` | `spell.missile`'s |
| `spell.missile.vacuum` | Its own |
| `spell.missile.void` | `spell.missile`'s |
| `spell.missile.warding` | `spell.missile`'s |
| `spell.missile.water` | Its own |
| `spell.missile.weakness` | `spell.missile`'s |
| `spell.poison` | Its own |
| `spell.slow` | Its own |
| `spell.stoneskin` | Its own |
| `spell.teleport` | Its own |
| `spell.uncurse` | Its own |
| `spell.vacuum` | Its own |
| `spell.void` | Its own |
| `spell.warding` | Its own |
| `spell.water` | Its own |
| `spell.weakness` | Its own |
| `spell.where.beam` | None yet |
| `spell.where.missile` | None yet |
| `spell.where.point` | None yet |
| `spell.where.surround` | None yet |
| `spell.where.touch` | None yet |

### `trap`

Traps going off (by device), their bursts, and disarming and setting them.

| Key | Sound |
| --- | --- |
| `trap.burst.dust` | None yet |
| `trap.burst.fire` | Its own |
| `trap.burst.spores` | None yet |
| `trap.disarm.done` | Its own |
| `trap.disarm.failed` | Its own |
| `trap.set` | Its own |
| `trap.spring` | Its own |
| `trap.spring.alarm` | Its own |
| `trap.spring.arrow` | Its own |
| `trap.spring.deadfall` | Its own |
| `trap.spring.flaming` | `trap.spring`'s |
| `trap.spring.gas` | `trap.spring`'s |
| `trap.spring.jaws` | Its own |
| `trap.spring.needle` | Its own |
| `trap.spring.net` | Its own |
| `trap.spring.pit` | `trap.spring`'s |
| `trap.spring.snare` | Its own |
| `trap.spring.spikes` | Its own |
| `trap.spring.trapdoor` | Its own |

### `heard`

Sounds heard but not seen, as the server tells them, by what made them.

| Key | Sound |
| --- | --- |
| `heard.blow.loud` | Its own |
| `heard.blow.ordinary` | `heard.blow`'s |
| `heard.blow.quiet` | `heard.blow`'s |
| `heard.blow.silent` | `heard.blow`'s |
| `heard.call` | Its own |
| `heard.coins` | Its own |
| `heard.door` | Its own |
| `heard.door.kicked` | Its own |
| `heard.explosion` | Its own |
| `heard.impact` | Its own |
| `heard.patter` | Its own |
| `heard.shot` | Its own |
| `heard.spell` | Its own |
| `heard.step` | Its own |
| `heard.trap` | Its own |
| `heard.work` | Its own |

