# shared: hit_location

Where on a body a blow can land (weapon damage and armour plan PR 3, `docs/context/design/combat.md`): every body's places from its `shared::body` layout, and which of them an attacker can reach by height, range and facing. Pure rules; not choosing among them or applying harm (the server's hits, PR 4), nor what armour does there (`shared::protection`).

## Files

- `crates/shared/src/hit_location.rs`: the module list, re-exports.
- `hit_location/part.rs`: `PartKind` (person's places, beasts' own: fore and hind legs in three, flank, rump; a spider's `Leg`, `Tail`, a bird's `Wing`) with `damage` (per mille), `location` (`creature::Location`), `along`, `leads`; `Facing` (Front, Rear, All); `HitPart`.
- `hit_location/along.rs`: `Along` (a stretch of a person's arm, shoulder to wrist, or leg, crotch to ankle, per mille; `of_arm`, `of_leg`, `share_under`), `WHOLE_LIMB`.
- `hit_location/body_parts.rs`: `hit_parts(kind)`, `parts_of(layout)` (a taur's person's parts after its beast's).
- `hit_location/trunk.rs`: an upright spine's waist, belly, chest, back; a level one's breast (`Chest`), rump, flanks (wings on a bird), back, belly; `area` (sizes in cm²). `hit_location/coils.rs` (Bestiary plan PR 13): a snake's (`Parts::slither`): its forebody (`Chest`), a flank each side and its back, all from the ground up, never its belly (it lies on it) or rump (the tail's). `hit_location/mass.rs` (Bestiary plan PR 14): an ooze's or a slime's (`Parts::jelly`): one `PartKind::Mass` (the torso's armour place) from the ground to its top, facing every way.
- `hit_location/orb.rs` (bestiary PR 16): a floating eye's (`Parts::floating`): its ball as one `Mass` from all sides, and `PartKind::Eye` in front, a sixth of its height either side of the middle, harm × 1.5, armour location Torso.
- `hit_location/head.rs`: neck, head and face (a beast's head out in front by its `HeadShape`), tail (curled up with a sting).
- `hit_location/limbs.rs`: limbs bone by bone: shoulder, upper arm, forearm, hand; thigh, knee, shin, foot; fore and hind legs' upper, lower, foot; a jointed leg whole.
- `hit_location/striker.rs`: `Striker { shoulder, arm, hip, crown }` (`of`, `of_kind`; `kick`, `kick_of`: from the hip with a leg's length, a beast's hind leg, down to the ground): an arm's from its shoulder, a taur's from its person, a beast's with no arms its head on its neck (hip 0: it can bring it to the ground).
- `hit_location/sector.rs`: `Sector` (Front, `Flank(Side)`, Rear: `of(heading, target, attacker)`, 60° each way front and back), `sees(part)`.
- `hit_location/reach.rs`: `Approach` (`new` from `combat::Body`s, the `Weapon` and the target's `Heading`), `Reached { part, lunge, natural }`, `reachable`, `size_shares`, `LUNGE_MM`, `LUNGE_UNITS`, `EDGE_UNITS`.

- `hit_location/wings.rs` (dragons plan PR 3): a `Wing` on each side for every pair beside four legs (`Wings::Beside`), folded over the flank, which stays in reach. A wing walked on (`Wings::Walked`, a wyvern's) is one `Wing` in place of the foreleg's parts (`limbs.rs`).

## Public API

- `hit_parts(kind)` / `parts_of(layout)`: every `HitPart { kind, side, facing, low, high, size }`, heights in mm above the body's own ground at its usual size (`Layout::at_size`), left and right limbs apart; sizes are areas seen from the side, as weights.
- `hit_parts_in(kind, form)`: the same for a dragon in its own form; `combat::Fighter::form` carries it to blows and shots.
- `PartKind::damage` (head and neck 1500, face 1400, chest, belly and flank 1100 ... hands and feet 500, tail 400), `location`, `along` (only the person's arm and leg stretches: upper arm, forearm, thigh, knee, shin), `leads` (hands, forearms, lower legs, feet, a tail: struck at the very edge of reach).
- `reachable(parts, approach)`: the places a blow can land on. By height: the plain band is the attacker's shoulder ± (arm + weapon), with the ground's difference (`rise`); bending reaches down to its hips − (arm + weapon), lunging `LUNGE_MM` higher. By range: within `EDGE_UNITS` of the reach's end only leading parts, unless lunging (`LUNGE_UNITS` further). By facing: `Sector::sees` (no face, chest or belly from behind; no back, hind legs or tail from in front; no far-side limb from a flank). `lunge` marks bending or lunging; `natural` is no lunge and the part's middle between the attacker's hips less a quarter arm and its crown plus half an arm (legs, a giant's blows at a person: out of position, PR 5).
- `Along::share_under`: how much of a part's stretch a piece's reaches over; `protection::Spread` uses it.

## Depends on

- `body` (`Layout`, `Role`, `Girdle`, `Side`, `Frame`, `Wings`), `creature` (`CreatureKind`, `Location`), `combat` (`Body`, `Weapon`, `distance`, `reach_between`, `MM_PER_UNIT`), `facing` (`Heading`, `TURN`), `spot`.

## Used by

- `protection` (`guards_on`, `Spread`). `combat`'s `landing.rs` (`hit_parts`, `Approach`, `reachable`, `size_shares`; `PartKind` in `combat::Struck`), so every blow on the server (PR 4).

## Notes

- First guesses, to balance by playing: the damage multipliers, the lunge and edge allowances, the sectors' 60°, the face's 40% of a head.
- Stretches along limbs are measured on a person's frame, as armour's cover is, so they are the same at every size. Beasts' legs have none: armour over them is even.
- A beast's head span is rough (its line from the chin dropped by its pitch); `Striker::crown` of a beast is its chin plus its head's length, only for the natural zone.
- Kicks have their own `Striker` (PR 6); natural weapons strike from the arm or the head as before.
