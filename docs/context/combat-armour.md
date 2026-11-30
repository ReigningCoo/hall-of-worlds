# Weapon damage and armour plan

Every hit has a damage type (cut, stab or blunt) from the weapon's split, a hit location chosen on the server, and armour layers that reduce harm by type. In 7 PRs; PRs 5, 6 and 7 can land in any order once PR 4 is in. The owner's decisions (2026-11-29), planned in chat local_a7414b61 ("Weapon damage and armour"); this file is now the source for them. Marked **(built)** as each PR lands.

## Damage types (PR 1, built: `shared::combat`'s `split.rs`, `ideal.rs`; client `item_popup`'s `weapon.rs`)

- `DamageType { Cut, Stab, Blunt }`, and each weapon's `Split` in per mille, adding to 1000.
- Unnatural but possible ways get low numbers (the flat or pommel of a sword, an axe's or polearm's butt); a dagger has no blunt; fists and kicks are all blunt. First guesses: sword 600/300/100, dagger 400/600/0, axe 750/0/250, spear 0/850/150.
- Worked out from the blade rather than typed per family (as built, Claude's): a blade along the handle shares what isn't blunt by its family (dagger 60% stab, knife and short sword 40%, swords a third, spears all), a point with no edge all stab, no point no stab, a curve less stab (slight ¾, strong or inward ½), narrow more (×1.5 up to 90%); a head at the side by its parts (axe blade and hook cut, spikes and beaks stab, a hammer back blunt) plus the haft.
- Ideal damage: the blow stage only (no Defence, no armour) at the viewer's strength with bonuses, from the least luck (½) to the most (1½), the average in the middle.
- The weapon's popup: "Damage 1.2–3.6" and "Cut 60%, Stab 30%, Blunt 10%" (types it never does left out).
- Blunt weapon families (maces, hammers, clubs) come later, not in this plan.

## Armour figures (PR 2, built: `shared::protection`; client `item_popup`'s `armour.rs`)

- Per layer: material up to 25% + quality up to 25%, added (at most 50%).
- Shaped per type by the construction: plate very strong (fluffed), mail weak to stab and blunt, padding best against blunt.
- Each piece has a cover %, from its shape: a blow that misses the cover meets what is under it (or the bare part).
- Layers Outer → Middle → Skin, each checked in turn.
- The requirement's "Working at N%" (`shared::requirement`) scales it.
- The Toughness bonus by the kg stays (quality's health bonuses are the player's choice).
- The armour popup shows its figures per type and its coverage.
- As built (Claude's first guesses, `docs/context/shared/protection.md`): materials from 3% (grass) to 25% (adamantine), steel 20%, iron 16.5%, hardened leather 15%, linen 13%; quality Poor 0, Common 5%, 4% more a step, Artifact 25%. Profiles per mille of that, cut/stab/blunt: plate 1000/950/800, mail 900/450/350, padding 500/450/750, leather 650/500/500, and the rest between. Cover: limbs measured from their spans (one side half, open behind ¾), a breast without a back 60%, helmets by face (open 65% to closed 98%), waist pieces by shape (front only 60%). Each worn item is one check at its own layer; clothes give nothing yet. The popup: "Cut −25%, Stab −24%, Blunt −20%" and "Covers Torso 100%", or a line per place for a set made differently in places; the item's own figures, with "Working at N%" warning when less.

## Hit locations (PR 3, built: `shared::hit_location`; `shared::protection`'s `spread.rs`, `guards_on`)

- From `shared::body` layouts (people and beasts; left and right limbs), with chances by size and damage multipliers, and the armour location each maps to.
- Reachable by height: shoulder + arm + weapon + the ground's difference, with a small lunge allowance.
- By range: near parts only at the edge of reach.
- By facing: no rear leg from the front, no face from behind.
- As built (Claude's first guesses, `docs/context/shared/hit_location.md`): places from the layout's geometry (heights in mm, sizes as side areas): a person's head, face, neck, shoulders, upper arms, forearms, hands, chest, belly, back, waist, thighs, knees, shins, feet; beasts' breast, flanks (a bird's wings), back, belly, rump, fore and hind legs in three, tail; a spider's legs whole; a taur both. Damage ×1.5 head and neck to ×0.4 tail. Armour by place, and along a person's arms and legs by stretch (a vambrace guards the forearm, not the upper arm; one side's piece not the other side), front-only breasts not the back.
- Reach as built: the plain band shoulder ± (arm + weapon); bending to the hips − (arm + weapon) and lunging 150 mm higher or 20 units further count as lunges; within 40 units of the reach's end only hands, forearms, lower legs, feet and tails. Sectors 60° either side of ahead or behind; flanks hide the far side's limbs. The natural zone (for PR 5): no lunge, and the part's middle between the attacker's hips less a quarter arm and its crown plus half an arm.

## Hits on the server (PR 4, built: `shared::combat`'s `aim.rs`, `landing.rs`, `struck.rs`; the server's blows; `cargo xtask fight`)

- Weapon skill against the defender's Defence skill decides both:
  - Location: from size-weighted random towards the most vulnerable reachable, but the best at most about ⅓ even for masters.
  - Type: from random by the split (0%) to the most harmful for that location (100%).
- Harm passes through the layers; the location is sent with the hit; `cargo xtask fight` updated.
- Spells hit the whole body. Ranged weapons (later) are locational.
- As built (Claude's first guesses, `docs/context/shared/combat.md`): aim per mille = weapon (or Kick) skill % × 10 × 100 ÷ (100 + Defence %): a master on a novice 1000, equal masters 500, a novice (and mobs, with no skills yet) 0. Places: size shares at no aim; at full aim the most vulnerable (damage × what its armour lets through on average) gets ⅓ (`BEST_MOST` 333, or its size if bigger), the rest by size × vulnerability; between, mixed by aim. Type: the split at no aim, the type getting most through that place's armour at full aim. Then the place's multiplier and its layers. The defender's armour works by their attributes with every bonus. Kicks landed as bare hands until PR 6. Mobs keep what they were made wearing (`Mob::worn`). `Landed::Hit` and `Harmed` carry `Struck { part, side, damage }` (protocol 184), `None` for spells. The weapon skill each blow already practises is what aims; nothing else was added.
- `cargo xtask fight` (2026-11-30, 1000 fights, a step apart face to face, a Common torso piece): untrained in no armour, fists 22.6 s, dagger 19.3, sword 19.2, polearm 18.7, sword and dagger 23.5 (mastered 15.5); in steel plate 23.6, 20.5, 20.2, 18.7, 24.2 (16.3); all skills 100% bare 16.4 to 16.7 (two weapons 13.2), in plate 15.9 to 17.5 (13.8). Before places (PR 3) fists 20, weapons 15 to 16, a master of two 13: the places' multipliers average under 1 (limbs are large), so fights run about a fifth longer; a first guess to tune by playing.

## Out of position (PR 5, built: `shared::combat`'s `out_of_position.rs`; the server's `Fight::out_of_position`)

- Attacks off zone (legs, a full-reach lunge) lower the attacker's own Defence for a short time: first guess −25% for 3 s.
- As built (Claude's): a blow's `Hit::natural` (PR 3's zone) false starts or extends 3 s of Defence × 0.75 (`OutOfPosition`, `Guard`'s defence, so it stacks with an Illusion) for players and mobs, kept on the server, not saved, not told to clients yet. Kicks don't count. Nobody avoids it yet: aim still picks places by size and vulnerability.
- `cargo xtask fight` now fights both sides together (2026-11-30, 1000 fights): about 40% of blows land off zone untrained (legs are large), 30% at full skill, so both sides are open much of the time and fights run about a tenth shorter: untrained bare fists 20.1 s, dagger 16.9, sword 17.2, polearm 16.6, sword and dagger 21.0 (mastered 13.7); in steel plate 20.6 to 18.2 (14.3); all skills 100% 14.1 to 15.0 (two weapons 11). Left as the first guess for playing; a shorter time or aim avoiding legs would make it more a choice.

## Mobs' natural weapons and armour (PR 6, built: `shared::creature`'s `natural.rs`, `combat::Natural`, `protection`'s `natural.rs`)

- Natural weapons by kind: claws cut, bites and horns stab, hooves blunt.
- Natural armour by kind (hide, scales, shell).
- As built (Claude's first guesses): `Natural` ways of striking, each with its split and harm against a fist: fist and foot blunt ×1, butt blunt ×1.1, claws (800 cut) ×1.2, bite (600 stab, 300 cut) ×1.3, horns (700 stab) ×1.3, antlers ×1.2, tusks ×1.3, hooves blunt ×1.3, beak ×0.7, spurs ×0.9, sting all stab ×1.2; still unarmed (as quick as a punch, the kind's unarmed skill). Each kind's list takes turns with nothing in hand (people a fist; wolves bite; cattle, the coo, buffalo and yaks horns; sheep and goats butt; horses, donkeys and mules bite then hooves; pigs tusks and bite; fowl beak and spurs; minotaurs fist and horns; driders bite, scorpion men sting, lizardfolk claws and bite). Kicks strike with hooves (the hoofed), spurs (fowl) or a foot, from the hip with a leg's length (`Striker::kick`, a beast's hind leg).
- Natural armour: a coat (`creature::Coat`) as the innermost guard (Skin layer, after everything worn) on every place or only some (a drider's and a scorpion man's shell on their lower half): tough skin 4/3/2% (orcs, giants, minotaurs, centaurs, horses, donkeys, mules), fine scales 6/4/1% (kobolds, lizardfolk), feathers 6/2/5% over 80% (birds, birdfolk), fur 8/3/6% (wolves, goats, reindeer, rabbits), shaggy 12/4/12% (coo, yaks), fleece 12/5/18% (sheep, llamas, alpacas), hide 12/8/6% (cattle, buffalo, pigs, camels), chitin 20/15/8%; none for humans, elves, dwarves, halflings, goblins and beggars, and at most 6% for any playable kind.

## The hit flash (PR 7, built: client `view3d`'s `token/flash/`, `item_art`'s `model/struck.rs`)

- The whole model flashes dull red and the part hit the current red, by the models' vertex body-part tags.
- As built (Claude's): each model keeps where every place is on it (`FlashArea`: the bones' bits and a box in millimetres, from `hit_location::parts_of`); a blow's flash swaps its pieces to a material reading the vertex tags (`model_flash.wesl`), dull red `0.42, 0.08, 0.08` and the place `FLASH_RED`. A place the model lacks, a spell (`struck` `None`) or a picture with no model flash whole as before. Taurs' two chests and a spider's legs on one side light together (`Struck` doesn't say which). `client.flash {part, side, seconds}` shows it.

## Later

- Blunt weapon families; injuries (RimWorld-like, lighter); ranged weapons hitting locations.
