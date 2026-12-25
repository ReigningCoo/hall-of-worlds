---
title: Sound
nav_order: 31
parent: Gameplay
---

# Sound

The game plays music and sound effects. What a sound effect tells you depends on what your character can hear, and every sound heard on the map can be shown as a marker, so you can play with the sound off. Footsteps, doors, things you handle, trades, tree felling, hits, blocks and traps have sounds, and so does the interface. Weather, fires, spells, weapon swings and creatures' voices don't yet, but every place they will play is already in the game, ready for them or for a mod.

## Settings

**Settings › Audio** has a slider for each kind of sound, each with its own mute:

| Slider | What it covers |
| --- | --- |
| General Volume | Everything. |
| Music Volume | The music. |
| Effects Volume | What happens near you: blows, spells, doors, things you pick up, and your own steps while you sneak. |
| Ambience Volume | The world round you: rain, wind, fires, and your own steps while you walk. |
| Interface Volume | Buttons, tabs, panels and notices. |

The same page has **Sound Markers**: Off, Only Sneaking (while you sneak), or On (the first choice).

## What you hear

A sound is made somewhere, as loud as what made it: a sword blow is louder than a dagger's, a kicked door louder than one opened. Walls, closed doors and fog muffle it on its way. Then your character's hearing decides whether it reaches you, and how loud: a creature with keen ears hears what you would miss.

You don't listen alone. Your own companions and the members of your group on the same level, within about 20 cells of you, listen for you, each with their own ears. You hear a sound as loudly as the one who heard it best, from where it was made, so a pet's sharp ears can tell you of something behind a wall.

Sounds you can see being made play as they happen. Sounds made out of your sight are told to you by the server, only if someone listening for you heard them, and only by what made them (a blow, a door, a call), never by who.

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

<!-- sound keys: written from the game's hooks and bank; a test checks it -->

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
| `step.water` | None yet |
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
| `item.pour` | None yet |
| `item.take_off` | Its own |
| `item.wear` | Its own |

### `busy`

Loops while someone is busy: picking, butchering, eating, drinking, setting something down, working.

| Key | Sound |
| --- | --- |
| `busy.butcher` | None yet |
| `busy.drink` | None yet |
| `busy.eat` | None yet |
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
| `weather.rain` | None yet |
| `weather.thunder` | None yet |
| `weather.thunder.near` | None yet |
| `weather.wind` | None yet |

### `fire`

Lit campfires and hearths nearby, as loops.

| Key | Sound |
| --- | --- |
| `fire.campfire` | None yet |
| `fire.hearth` | None yet |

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
| `combat.draw.bow` | None yet |
| `combat.draw.club` | None yet |
| `combat.draw.crossbow` | None yet |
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
| `combat.loose` | None yet |
| `combat.loose.blowgun` | None yet |
| `combat.loose.bolas` | None yet |
| `combat.loose.boomerang` | None yet |
| `combat.loose.bow` | None yet |
| `combat.loose.club` | None yet |
| `combat.loose.crossbow` | None yet |
| `combat.loose.dart` | None yet |
| `combat.loose.lasso` | None yet |
| `combat.loose.net` | None yet |
| `combat.loose.sling` | None yet |
| `combat.loose.spear_thrower` | None yet |
| `combat.miss` | None yet |
| `combat.shot.holds` | None yet |
| `combat.shot.land` | Its own |
| `combat.shot.land.shatter` | Its own |
| `combat.swing.bash` | None yet |
| `combat.swing.blade.axe` | None yet |
| `combat.swing.blade.dagger` | None yet |
| `combat.swing.blade.knife` | None yet |
| `combat.swing.blade.longsword` | None yet |
| `combat.swing.blade.polearm` | None yet |
| `combat.swing.blade.shortsword` | None yet |
| `combat.swing.blade.spear` | None yet |
| `combat.swing.blade.sword` | None yet |
| `combat.swing.blunt.chain` | None yet |
| `combat.swing.blunt.club` | None yet |
| `combat.swing.blunt.flail` | None yet |
| `combat.swing.blunt.hammer` | None yet |
| `combat.swing.blunt.mace` | None yet |
| `combat.swing.blunt.staff` | None yet |
| `combat.swing.blunt.stick` | None yet |
| `combat.swing.blunt.unarmed` | None yet |
| `combat.swing.blunt.whip` | None yet |
| `combat.swing.kick` | None yet |
| `combat.swing.trample` | None yet |
| `combat.swing.unarmed` | None yet |

### `creature`

A creature dying.

| Key | Sound |
| --- | --- |
| `creature.death` | None yet |

### `spell`

Spells: casting, how a spell is sent, missiles flying and landing, and each effect landing.

| Key | Sound |
| --- | --- |
| `spell.air` | None yet |
| `spell.anchor` | None yet |
| `spell.blessing` | None yet |
| `spell.calm` | None yet |
| `spell.cast` | None yet |
| `spell.cold` | None yet |
| `spell.conceal` | None yet |
| `spell.cure` | None yet |
| `spell.curse` | None yet |
| `spell.darkness` | None yet |
| `spell.disillusion` | None yet |
| `spell.dispel` | None yet |
| `spell.drain` | None yet |
| `spell.earth` | None yet |
| `spell.fear` | None yet |
| `spell.fire` | None yet |
| `spell.grounding` | None yet |
| `spell.harm` | None yet |
| `spell.haste` | None yet |
| `spell.heal` | None yet |
| `spell.ice` | None yet |
| `spell.identify` | None yet |
| `spell.illusion` | None yet |
| `spell.levitate` | None yet |
| `spell.light` | None yet |
| `spell.mana` | None yet |
| `spell.missile` | None yet |
| `spell.missile.air` | None yet |
| `spell.missile.anchor` | None yet |
| `spell.missile.blessing` | None yet |
| `spell.missile.calm` | None yet |
| `spell.missile.cold` | None yet |
| `spell.missile.conceal` | None yet |
| `spell.missile.cure` | None yet |
| `spell.missile.curse` | None yet |
| `spell.missile.darkness` | None yet |
| `spell.missile.disillusion` | None yet |
| `spell.missile.dispel` | None yet |
| `spell.missile.drain` | None yet |
| `spell.missile.earth` | None yet |
| `spell.missile.fear` | None yet |
| `spell.missile.fire` | None yet |
| `spell.missile.grounding` | None yet |
| `spell.missile.harm` | None yet |
| `spell.missile.haste` | None yet |
| `spell.missile.heal` | None yet |
| `spell.missile.ice` | None yet |
| `spell.missile.identify` | None yet |
| `spell.missile.illusion` | None yet |
| `spell.missile.land` | None yet |
| `spell.missile.levitate` | None yet |
| `spell.missile.light` | None yet |
| `spell.missile.mana` | None yet |
| `spell.missile.poison` | None yet |
| `spell.missile.slow` | None yet |
| `spell.missile.stoneskin` | None yet |
| `spell.missile.teleport` | None yet |
| `spell.missile.uncurse` | None yet |
| `spell.missile.vacuum` | None yet |
| `spell.missile.void` | None yet |
| `spell.missile.warding` | None yet |
| `spell.missile.water` | None yet |
| `spell.missile.weakness` | None yet |
| `spell.poison` | None yet |
| `spell.slow` | None yet |
| `spell.stoneskin` | None yet |
| `spell.teleport` | None yet |
| `spell.uncurse` | None yet |
| `spell.vacuum` | None yet |
| `spell.void` | None yet |
| `spell.warding` | None yet |
| `spell.water` | None yet |
| `spell.weakness` | None yet |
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
| `trap.burst.fire` | None yet |
| `trap.burst.spores` | None yet |
| `trap.disarm.done` | Its own |
| `trap.disarm.failed` | Its own |
| `trap.set` | Its own |
| `trap.spring` | Its own |
| `trap.spring.alarm` | Its own |
| `trap.spring.arrow` | `trap.spring`'s |
| `trap.spring.deadfall` | Its own |
| `trap.spring.flaming` | `trap.spring`'s |
| `trap.spring.gas` | `trap.spring`'s |
| `trap.spring.jaws` | Its own |
| `trap.spring.needle` | `trap.spring`'s |
| `trap.spring.net` | `trap.spring`'s |
| `trap.spring.pit` | `trap.spring`'s |
| `trap.spring.snare` | `trap.spring`'s |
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
| `heard.call` | None yet |
| `heard.door` | Its own |
| `heard.door.kicked` | Its own |
| `heard.impact` | Its own |
| `heard.shot` | None yet |
| `heard.spell` | None yet |
| `heard.step` | Its own |
| `heard.trap` | Its own |
| `heard.work` | Its own |

<!-- end of sound keys -->
