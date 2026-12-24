# Plan: realistic other creatures

Every creature that realistic animals (`animal-models.md`) and realistic peoples (`people-models.md`) left faceted gets a smooth, recognisable model, in 6 PRs approved by the owner on 2026-12-23. It reuses the blended skin (`item_art/body/skin/`, how it works: `animal-models.md`) and the painted details (`body/details/`).

## PRs

| PR | What | Needs |
| --- | --- | --- |
| 1 | **Birds' bodies** (built): one smooth skin, folded wings that open in flight, tail, legs and feet, for every `Plan::Bird` but the bat | |
| 2 | **The void skin** (built, for `endgame.md`): any creature drawn jet black with stars, below | 1 |
| 3 | **Birds, kind by kind, and the bat** (built): beaks, eyes, combs, wattles, markings, each kind's build | 1 |
| 4 | **Reptiles and snakes**: crocodile, giant lizard, tortoise, viper, python | |
| 5 | **Fish, eel and shark, then ooze and floating eye** | |
| 6 | **Insects, spiders and scorpions**, with the drider's and scorpion man's lower halves | |

## Rules

- Drawing only: how creatures move, fight, are hit, reach and collide stays the same. A figure in `crates/shared` changes only if there is no other way, listed in the PR.
- At most 3 times a body's triangles before. Bodies outside a PR's scope keep exactly the triangles they had (`others.txt`, below).
- Recognisable from the usual zoom first. The owner looks first at how necks and limbs join the body.

## Birds

- **What makes each kind itself** (`body/birds/kinds.rs`, one `Kind` a bird in `kinds/kept.rs`, `water.rs`, `wild.rs` and `prey.rs`): its build (breast, neck, throat, skull, feathered legs), beak, eye, ruff, legs, tail and wing, over the layout's size and stance. `Kind::of(layout)` goes by `shared::body`'s `Parts::animal`, which is only for looks. **To change a bird's look, change its row.** Tell kinds apart by outline first: colour alone doesn't carry at the usual zoom.

- **Which:** `skin/bird.rs`'s `is_bird`: folded feathered wings, two legs and nothing else. The bat (`is_bat`, leather wings) shares the trunk, thighs, feet and wing bones; `flies` is either.
- **Skin** (`body/skin/bird.rs`): an egg of a body (`BODY`, shares of the layout's chest and back, not the trunk's rings), a neck growing out of nearly the whole breast, the skull (a measured head's first rings: `skull_rings` leaves the beak's off), thighs feathered down to `FEATHERED` of the way to the hock, and the rump over the tail's roots. The rump is shorter and the belly shallower where they would reach the ground (`behind`: an owl, a quail chick). `MORE` makes the grid coarser than an animal's, as birds come in flocks.
- **Laid on it** (`body/birds/`, called from `details.rs`, each triangle in its own colour): `beak.rs` (bill or beak, knob) with a hook, a cere and a darker lower half), `eyes.rs` (eyes, a hunter's brow, an owl's discs of feathers), `crest.rs` (an owl's tufts, which are skin; a guineafowl's casque), `ruff.rs` (a vulture's) and `feet.rs` (scaly shanks, three toes and a hind one, webs, claws, spurs), each in its kind's colours. `skull.rs`'s `head_shape` is the measured head as the kind's skull: everything on the head goes by it, not by `layout.head.shape`. A cock's comb is one blade cut into points (`flesh.rs`).
- **Feathers**, a piece of their own: `wing.rs` and `tail.rs` (a trailing tail, a tom turkey's upright display when the tail is nearly as long as the back, a cock's sickles), both made of `sheet.rs`'s closed thin sheets. A comb means a fowl, which holds its tail up.
- **Markings** (`marks.rs`, `marks/belly.rs`) go by the skull, not the beak, and a pale belly ends before the rump.

### Wings that open

One sheet a wing, 12 feathers in rows of coverts over flight feathers, is both the folded and the open wing, so nothing is swapped as a bird takes off.

1. `folded.rs` lays it along the flank: `Places::of` gives the shoulder, elbow, wrist, hand and tip as places on the body (share of the back, turn round it). Its bones (`wing_joints`) are `common::rig::JointRole::Feathered(WingBone)`: `Arm`, `Forearm`, `Hand`, and `Inner` and `Outer`, which fan the feathers out from the elbow and the wrist.
2. Every corner says which two bones move it and by how much (`shaped.rs`'s `WingShare`, in `Shaped::shares`, one a triangle's corner), as folded feathers lie over each other and nearness can't tell them apart. `model/mesh.rs` uses the shares in place of `Weigher`'s own guess.
3. `client: animation`'s `flight/wings.rs` turns each bone from its fold to its place in an open wing (`spread`), eased by height, and beats it, the hand after the arm. It levels the body, trails the legs and keeps the head forwards.

To change how every open wing looks, change `spread`; how one kind's does, its `Wing` row (`arm`, `tip`, `broad`, `round`, `fingers`, `swept`, `bars`), whose `swept` reaches the animation as `Rig::swept`.

### The mute swan

A creature of its own, asked for by the owner on 2026-12-23. `birds/kinds/swan.rs`: `MUTE_SWAN` and `CYGNET` (no knob: a slate bill and grey legs; half-grown ones too, whose knob `Layout::of_stage` leaves off). Tuned to the owner's photos: `Build::back` heaps the back its folded wings lie on, `birds/mask.rs` is the bare black skin from the bill to the eyes. A knob takes its cere's colour. `character/down.rs`'s `at_stage` gives cygnets fawn-grey down, half-grown ones dusty grey-brown feathers; a grown one is one colour all over (`Wing::even`: no darker flight feathers; owner). Its poses are `client: animation`'s `swan.rs`: `afloat` sits it in the water, `swan/raised.rs` arches its wings over its back (busking), and it beats them as it strikes, lunging (`swan/lunge.rs`); `busking.rs` says when.

### The bat

`birds/bat.rs`: its `Kind`, its skin with great cupped ears (`details/ears.rs`) and its feet. Its body is a bird's with a round rump, its head and face an animal's (`details/face.rs`'s `Kind::Bat`). `birds/membrane.rs`: its wings, one thin sheet a side on the same columns and bones as a bird's, its edge drawn in between three fingers and the ankle (`drawn_in`), with the arm and fingers as rods (`rod`) and a thumb claw.

### Cost

A bird is 3,000 to 3,900 triangles (a Muscovy drake 5,900, a turkey 6,400) and a bat 3,100, against 1,500 to 2,600 plain and 4,400 to 8,000 marked or crested before.

## The void skin

A look laid over any model, not a body of its own (`client: view3d`'s `token/void_skin.rs`, `assets/shaders/void_skin.wesl`): no mesh is built or changed for it, so whatever a later PR makes of a body is covered too. It needs two things of a model's meshes: each vertex's place at rest (stars are fixed there) and its normal (they lie flat on the skin, and the edge glows). `ModelMeshes::body_parts` says how many of the pieces are the creature's own rather than worn or held: `character/dressed.rs`'s `BODY_PIECES` for a dressed one, everything but tack for a bare one. Killed, a void creature leaves nothing to loot or butcher, only its body, which lies a minute and then fades out where it lies (owner). Try it with Create Mob's Void, or `client.create_mob {..., void: true}`.

## Taking sheets

An ignored test draws every creature that is neither an animal nor a people, a row for each sex, stage, caste, marking and piece of tack, seen from the side, front, rear, three-quarters behind and in front, above, walking, then flying with wings low, high and from above:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_creature_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Crow,Owl` draws only those. `numbers.txt` has each model's triangles and time to build, `others.txt` a number for every body's meshes, to see that nothing out of scope changed. The outline is not in them: look in the game. Code: `item_art/tests/creature_sheets.rs`.

## Left for later

- Markings of feathers (a drake's neck ring and wing patch, a guineafowl's spots, a hawk's streaks): a bird's skin and feathers are each one colour with shades.
- A turkey's and a guineafowl's bare hood ends in a hard edge.
- A bird walks with its wings shut and does not open them to land until it leaves its height; none glides.
