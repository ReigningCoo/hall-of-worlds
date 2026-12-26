# Plan: realistic other creatures

Every creature that the realistic animals and peoples (`client/models-howto.md`) left faceted gets a smooth, recognisable model, in 6 PRs approved by the owner on 2026-12-23, all built. It reuses the blended skin (`item_art/body/skin/`, how it works: `client/models-howto.md`) and the painted details (`body/details/`).

## PRs

| PR | What | Needs |
| --- | --- | --- |
| 1 | **Birds' bodies** (built): one smooth skin, folded wings that open in flight, tail, legs and feet, for every `Plan::Bird` but the bat | |
| 2 | **The void skin** (built, for `endgame.md`): any creature drawn jet black with stars, below | 1 |
| 3 | **Birds, kind by kind, and the bat** (built): beaks, eyes, combs, wattles, markings, each kind's build | 1 |
| 4 | **Reptiles and snakes** (built): crocodile, giant lizard, tortoise, viper, python | |
| 5 | **Fish, eel and shark, ooze, slime and floating eye** (built) | |
| 6 | **Insects, spiders and scorpions** (built), with the drider's and scorpion man's lower halves | |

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

## Reptiles

`body/reptiles.rs`: the crocodile, the giant lizard and the tortoise (`skin/reptile.rs`'s `is_reptile`: a level sprawling beast with a measured head). Lizardfolk are people (`body/hide.rs`) and share none of it but the hide's shades.

- **`reptiles/kinds.rs`**: a `Kind` each: the head's own outline (in shares of its measured length), raised eyes and nostrils (`Bump`), how stout the neck and tail are. `head_shape` is the measured head in that outline: everything on the head goes by it, not by `layout.head.shape`.
- **Skin** (`skin/reptile.rs`): trunk, the tail's thick root out of the hips, neck, head, and each leg from the side to below its elbow or knee.
- **Laid on it:** `tail.rs` (the rest of the tail along its bones), `leg.rs` (clawed feet, a tortoise's stumps with nails), `face.rs` (nostrils, mouth, a crocodile's teeth), `eye.rs` (`Eye`, snakes' too), `scutes.rs` (a crocodile's rows of ridges and the crest on its tail).
- **`shell.rs`**: the tortoise's dome of plates with grooves between, its rim and flat underside. There is no trunk under it, so a shelled beast's tack lies on the shell (`tack/fit.rs`), and its markings are the middles of its plates.

## Dragons

A drake (dragons plan PR 1) is a reptile with its legs held under it (`Parts::raised`) and `body/dragons.rs`'s parts laid on. **Every dragon is to be made of these**, each sized by its own body's measurements:

- **`reptiles/kinds.rs`'s `DRAGON`**: the head's outline, neck and tail, shared by dragons; the measured head is `shared::body`'s `DRAKE_HEAD`. `Is::Dragon` in `face.rs` gives it teeth, a slit eye and nostrils.
- **`dragons/ridge.rs`**: the line along the back, from the skull to the tail's end, that the rest stands on. **`crest.rs`**: a spine at each step of it (`Parts::crest` high). **`scales.rs`**: rows of keeled scales either side. **`horns.rs`**: the short horns at jaw and brow; the two long ones are `body/horns.rs`'s `Horns::Dragon`.
- **Colours are values, never shapes** (owner): `shared::sheet::DragonColours`, a named list per kind in `sheet/dragon_coats.rs`, reaches the model as `Colours::dragon`. A new colour is a new set of values there and nothing here.
- **Forms** (owner): one Dragon kind whose body is heavy with one pair of wings or two, or long, thin and wingless (`shared::sheet::DragonForm`, a look like any other; a planet has one). `Layout::of_look` picks the body; nothing else branches on the form, only on what the body has (`Wings::Beside`, `Parts::winds`).
- **Winding** (`Parts::winds`, `Rig::winds`): the trunk is a chain of bones as a snake's (`model/coils.rs`), the forelegs on the first and the hind legs and tail on the last. The trunk's share of every weight goes along the chain (`weights.rs`, `along_trunk`).
- **A wyrm** (`body::is_wyrm`: `slither` with a crest) has the same skin, head and parts on a snake's chain of bones, 16 in the trunk, and no legs. `reptiles/kinds.rs`'s `WYRM` differs from `DRAGON` only in its neck, its tail and finer cubes. It isn't a snake to `is_snake`, and moves by `animation/wyrm.rs`.
- **Cost:** a drake is 6,800 triangles, built in 15 to 25 ms, a wyvern and a wyrm 8,000, and a dragon 6,600 to 10,100; a dragon may have 12,000 (a test).

## Leather wings beside legs

`body/wings.rs` puts a pair or two of wings on **any body with its legs under it**: for the next one, set `Parts::wings` to `Wings::Beside(pairs)` and `Parts::wing` to how far each reaches open. Folding, bones, weights, hit places, blending into other bodies and flight all follow from those two.

- **`fold.rs`**: where each bone lies folded, as shares of the reach: arm, forearm, four fingers, and the innermost fold of skin at the elbow. Folded, parts of the skin lie over others, so which side of it is up is told by how it goes when open (`Sheet::add_wound`), not by how it lies.
- **`membrane.rs`**: columns of points between neighbouring lines, each moving with both by how near it is, so opening the bones stretches the skin flat. **`bones.rs`**: the round bones and the claws.
- **In the rig** they are `JointRole::Feathered` with `WingBone::Finger(n)`, `RigJoint::nth` telling the pairs apart. `animation/flight/beside.rs` opens and beats them, a second pair behind the first.
- **Colours** are the dragon's own (`DragonColours::wings`, hide on the arms, claws), or shades of the coat for a body with none.
- **A wyvern's are its forelegs** (`Wings::Walked`): the arm and forearm are the leg's first two bones, in the body's own skin, and only the fingers and the fold at the elbow hang from them. `Rig::wing_bone` and `wing_joint` find either sort. `wings/walked.rs` lays the fingers back along the side from the wrist; `animation/folded.rs` keeps them there as the arm strides. The skin, finger bones, opening and beat are shared.
- **Its barb** (`Parts::barb`) is `dragons/barb.rs`: a bulb and a hooked spike at the tail's end. It is not `Parts::sting`, which is a scorpion's whole tail.
- Feathered wings (griffins, pegasi) can take the fold, the joints and the beat, with feathers in the skin's place.

## Snakes

`body/snakes.rs`: one tube of ovals from the tail's tip to the nose, built straight. `snakes/kinds.rs` has the viper's broad, wedge-shaped head on a thin neck and the python's long one.

- **Its curves are the animation's** (`gait/slither.rs`), not the model's. Twelve bones along the trunk, and weights by place along it alone (`model/weights/line.rs`), bend it without pinching. Sheets show it lying in them.
- **`ovals.rs`**: `Oval` and `through`, a smooth loft that may start on a skin. Meant for reuse: tails and long necks.

## Fish

`body/fishes.rs`: the fish, eel and shark (`is_fish`: anything with fins), one tube of ovals from the stalk of the tail to the nose, so the head has no join. Built straight; `animation`'s swimming bends it, weighted by place along it (`model/weights/line.rs`), as a snake is.

- **`fishes/kinds.rs`**: a `Kind` each in `kinds/`: the outline (half width, back and belly along it, in shares of the layout's thickest), the fins and the face. **To change a fish's look, change its row.** Fins go by rays: where each starts, how far out it reaches and how far back it leans.
- **Laid on it**, in colours of their own: `fins.rs` (thin sheets, thicker at the root) and `face.rs` (eyes, mouth, gill cover or slits, a shark's teeth).
- **`laid.rs`**: `Laid`, for putting lines, spots and domes on any smooth surface told by two numbers a place. Meant for reuse.

## Ooze and slime

`body/jelly.rs`: one uneven mass (`OOZE`, `SLIME`: rows of height and width), its lobes and folds from sines of the way round, so no two sides are alike but each builds the same every time. Models are drawn solid, so it can't be see-through: `jelly/caught.rs` paints bones and bubbles on it in colours already mixed with the jelly's, as if a little way in.

## Floating eye

`body/orb.rs`: a leathery ball with heavy lids round a bulging eyeball (veins, iris, pupil, glint), so which way it looks shows from the side too, and nerves trailing behind, so its back is plainly its back.

## Insects, spiders and scorpions

`body/arthropods.rs`: the giant ant (every caste), beetle, centipede, scorpion and spider, and the lower halves of the drider and the scorpion man (`is_arthropod`: any jointed leg).

- **Hard plates:** each is a smooth loft of its own (`plates.rs`), overlapping the one behind, so a plate is smooth and its edge is crisp. A body is an `Outline`: rows of how far along, half width, up, down and raised, in shares of the layout's size. **To change a kind's shape, change the rows in its file in `arthropods/bodies/`.**
- **Legs** (`legs.rs`): hip, thigh, shin and foot along the leg's own bones, pinched at the joints, with claws. `of(kind)` has each kind's thickness, bow and spines.
- **Laid on it**, in colours of their own: pale skin between plates (`Made::bands`), a beetle's grooves, a spider's bars, eyes, jaws.
- **Colour:** most shells are named nearly black, which hid every plate. `shining` draws the darkest lighter.
- **What moves** (`model/weights/shell.rs`): a leg's points go by nearness to their own bones, along its bow, and everything else stays with the trunk, so no plate bends. Beetles' and centipedes' legs come out so close to their plates that the plates' corners are kept by place.
- **A hit's flash** (`model/bones.rs`, `model/struck.rs`): a spider's and a scorpion's head does not move apart from its body, so `head_at` says where it begins, and any of these heads is Face in front of its middle and Head behind it.
- **Taurs:** the front of the body stays as full as the person on it (`TAURS` in `spider.rs` and `scorpion.rs`), narrowing where their hands hang.
- **Dead:** on its back with its legs drawn in (`client: animation`'s `fall/belly_up.rs`), as high as `back_height` says; a new shape needs that kept right (a test checks it).

## Markings by place

`reptiles/marks.rs`, `snakes/marks.rs` and `fishes/marks.rs` say what is marked by where a point is along and round the body, not by noise: bands, rows of spots, a zigzag, blotches, a stripe through the eye. `marks/smooth.rs` cuts triangles along their edges by testing their corners, so a marking, or a gap between two, narrower than a triangle's side comes out as stray slivers: keep them wider, or make the body's rows finer (`TRUNK`, `CORNERS`, `OVALS`).

### Cost

Adults: crocodile 6,700 triangles, giant lizard 7,700, tortoise 4,500, viper 5,700, python 5,500, against 7,800, 7,800, 2,200 (8,700 with pale plates), 2,200 and 2,400 before. A model is built once, in 8 to 22 ms.

Fish 2,500 triangles, eel and shark 2,800, ooze 580, slime 420, floating eye 1,360, against 1,840, 1,740, 1,930, 220, 240 and 890 before; built in 1 to 6 ms.

Ant 3,200 triangles, beetle 3,700 to 3,800, spider 4,000, scorpion 5,200, centipede 5,700, against 1,630, 2,060 to 2,140, 1,730, 2,710 and 2,380 before; a bare drider 9,600 to 9,800 and scorpion man 10,100 to 10,500, person included. Built in 8 to 15 ms (4 to 20 before). 40 ants in view: a median of about 4 million GPU cycles a frame both before and after, in five runs each of 3.3 to 5.4 (no difference that shows).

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
- A dead beetle's horn, and an ant's feelers, go into the ground it lies on.
- An ant's feelers do not move by themselves, and jaws and pincers do not open and shut.
- None of the creatures has been looked at in a browser.
