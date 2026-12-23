# Plan: realistic other creatures

Every creature that realistic animals (`animal-models.md`) and realistic peoples (`people-models.md`) left faceted gets a smooth, recognisable model, in 6 PRs approved by the owner on 2026-12-23. It reuses the blended skin (`item_art/body/skin/`, how it works: `animal-models.md`) and the painted details (`body/details/`).

## PRs

| PR | What | Needs |
| --- | --- | --- |
| 1 | **Birds' bodies** (built): one smooth skin, folded wings that open in flight, tail, legs and feet, for every `Plan::Bird` but the bat | |
| 2 | **The void skin** (built, for `endgame.md`): any creature drawn jet black with stars, below | 1 |
| 3 | **Birds, kind by kind, and the bat**: beaks, eyes, combs, wattles, markings, each kind's build | 1 |
| 4 | **Reptiles and snakes**: crocodile, giant lizard, tortoise, viper, python | |
| 5 | **Fish, eel and shark, then ooze and floating eye** | |
| 6 | **Insects, spiders and scorpions**, with the drider's and scorpion man's lower halves | |

## Rules

- Drawing only: how creatures move, fight, are hit, reach and collide stays the same. A figure in `crates/shared` changes only if there is no other way, listed in the PR.
- At most 3 times a body's triangles before. Bodies outside a PR's scope keep exactly the triangles they had (`others.txt`, below).
- Recognisable from the usual zoom first. The owner looks first at how necks and limbs join the body.

## Birds

- **Which:** `skin/bird.rs`'s `is_bird`: folded feathered wings, two legs and nothing else. The bat has leather wings and is drawn as it always was.
- **Skin** (`body/skin/bird.rs`): an egg of a body (`BODY`, shares of the layout's chest and back, not the trunk's rings), a neck growing out of nearly the whole breast, the skull (a measured head's first rings: `skull_rings` leaves the beak's off), thighs feathered down to `FEATHERED` of the way to the hock, and the rump over the tail's roots. The rump is shorter and the belly shallower where they would reach the ground (`behind`: an owl, a quail chick). `MORE` makes the grid coarser than an animal's, as birds come in flocks.
- **Laid on it** (`body/birds/`, called from `details.rs`, each triangle in its own colour): `beak.rs` (bill or beak, knob) and `feet.rs` (scaly shanks, three toes and a hind one, webs, claws, spurs). Their colours are the same for every bird until PR 2.
- **Feathers**, a piece of their own: `wing.rs` and `tail.rs` (a trailing tail, a tom turkey's upright display when the tail is nearly as long as the back, a cock's sickles), both made of `sheet.rs`'s closed thin sheets. A comb means a fowl, which holds its tail up.
- **Markings** (`marks.rs`, `marks/belly.rs`) go by the skull, not the beak, and a pale belly ends before the rump.

### Wings that open

One sheet a wing, 12 feathers in rows of coverts over flight feathers, is both the folded and the open wing, so nothing is swapped as a bird takes off.

1. `folded.rs` lays it along the flank: `SHOULDER`, `ELBOW`, `WRIST`, `HAND` and `TIP` are places on the body (share of the back, turn round it). Its bones (`wing_joints`) are `common::rig::JointRole::Feathered(WingBone)`: `Arm`, `Forearm`, `Hand`, and `Inner` and `Outer`, which fan the feathers out from the elbow and the wrist.
2. Every corner says which two bones move it and by how much (`shaped.rs`'s `WingShare`, in `Shaped::shares`, one a triangle's corner), as folded feathers lie over each other and nearness can't tell them apart. `model/mesh.rs` uses the shares in place of `Weigher`'s own guess.
3. `client: animation`'s `flight/wings.rs` turns each bone from its fold to its place in an open wing (`spread`), eased by height, and beats it, the hand after the arm. It levels the body, trails the legs and keeps the head forwards.

To change how an open wing looks, change `spread`; how a folded one does, `folded.rs`'s places or `wing.rs`'s `ROWS`.

### Cost

A bird is 2,900 to 3,500 triangles (a fowl about 4,000 to 4,400, a turkey 6,300), against 1,500 to 2,600 plain and 4,400 to 8,000 marked or crested before.

## The void skin

A look laid over any model, not a body of its own (`client: view3d`'s `token/void_skin.rs`, `assets/shaders/void_skin.wesl`): no mesh is built or changed for it, so whatever a later PR makes of a body is covered too. It needs two things of a model's meshes: each vertex's place at rest (stars are fixed there) and its normal (they lie flat on the skin, and the edge glows). `ModelMeshes::body_parts` says how many of the pieces are the creature's own rather than worn or held: `character/dressed.rs`'s `BODY_PIECES` for a dressed one, everything but tack for a bare one. Killed, a void creature leaves nothing to loot or butcher, only its body, which lies a minute and then fades out where it lies (owner). Try it with Create Mob's Void, or `client.create_mob {..., void: true}`.

## Taking sheets

An ignored test draws every creature that is neither an animal nor a people, a row for each sex, stage, caste, marking and piece of tack, seen from the side, front, rear, three-quarters behind and in front, above, walking, then flying with wings low, high and from above:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_creature_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Crow,Owl` draws only those. `numbers.txt` has each model's triangles and time to build, `others.txt` a number for every body's meshes, to see that nothing out of scope changed. The outline is not in them: look in the game. Code: `item_art/tests/creature_sheets.rs`.

## Left for later

- PR 3: every bird has the same proportions of wing and tail, one colour of beak and feet, and no eyes. A turkey's red hood ends in a hard edge.
- A bird walks with its wings shut and does not open them to land until it leaves its height; none glides.
