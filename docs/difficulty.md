---
title: Difficulty
nav_order: 7
parent: Gameplay
---

# Difficulty

Each character plays on one of four difficulties. A server may allow only some of them. If yours stops allowing the one you play on, you are moved to the nearest it does allow (the easier one if two are as near).

| Difficulty | Harm you take | Health and Mana refill | Sight | When you die |
| ---------- | ------------- | ---------------------- | ----- | ------------ |
| Easy | A fifth less | Twice as fast | All round | Nothing is lost. |
| Normal | As usual | As usual | All round | Your skills slip a little. |
| Hard | A fifth more | As usual | A cone ahead | Your skills slip more, and you drop everything but what is worn against the skin. |
| Ironman | A fifth more | As usual | A cone ahead | You drop everything, and the character is gone for good. |

On Hard and Ironman you see only in a cone ahead of you and a step around you, so creatures can come up behind you unseen. See [Controls](controls).

## Choosing

When you make a character, choose their difficulty on the character screen, from those the server allows. It starts on your own difficulty, which you set in **Settings**, **Gameplay**, before you play.

While playing, you can change between Easy, Normal and Hard at any time in **Settings**, **Gameplay**, from those the server allows. Ironman is only chosen when making a character, and you are asked first, as death is then permanent. An Ironman character can never change to another difficulty, and no character can change to Ironman.

## Dying

Unless you play on Ironman, you wake in your own bed at [The Way Inn](the-way-inn) with full Health, wherever you died. Leave by the inn's front door and the Hall of Worlds to go on: you step out into the Hall near a World Gate of the planet you were on.

On Normal and Easy you keep everything when you die.

On Normal, every skill you know slips back a little, as much as eight hours without using it would take; on Hard, as much as a day would. It is a setback rather than a disaster: a skill never slips below half the most it has been, and you relearn the lost part twice as fast. See [Fighting](fighting#getting-better).

On Hard, everything you carry and wear stays with your body where you died, except clothes worn against the skin alone, such as a T-shirt or socks. Rings, necklaces, weapons, anything worn over other things, and everything tied to your belt with what is in it, drop. Your body holds it for a minute, then it lies there in a bag. Go back for it before someone else finds it. If you die on the world map, it lies in the wilderness at that spot, or in the place you were at, such as a town or a castle, with a mark on your map: go back there and explore to find it. If you die in the Hall of Worlds or in The Way Inn, there is nowhere for it to lie: it is in the chest in your own room at the inn, where you wake, or in a bag by the room's door if the chest is full.

On Ironman, everything you carry and wear falls where you died, and the character is deleted. You are taken back to making a new character.

## For server hosts

A server allows every difficulty unless `HOW_DIFFICULTIES` lists the ones it allows: see [Environment variables](environment-variables). When you play on the game's own server, tick the difficulties it allows in **Server Options** (the gear beside **Online**). At least one stays ticked.
