# Plan: realistic peoples

Every people's model as a believable body: one continuous skin, hands, feet and faces, each people told apart, and clothes to match, in 6 PRs. Approved by the owner on 2026-12-22, after the animals (`animal-models.md`).

## Scope

- **In:** everyone who wears things: every people, the beast peoples, and the upper halves of the centaur, drider and scorpion man (`skin::is_person`, the same kinds as `Layout::worn_frame`; a test checks).
- **Out:** every other body, which keeps exactly the triangles it had.

## Owner's decisions

- Bare bodies stay as plain as a shop dummy, on every people, sex and age: no nipples, genitals or other sexual detail.
- **Everyone has plain white underwear** (2026-12-22): tight shorts, and a short top on women. Colour only, painted on the skin, so nothing fits differently.
- Male and female differ modestly (shoulders, waist, hips, jaw), so the same clothes and armour fit both (PR 4).
- What is worn must still fit: the skin keeps inside the outline clothes are built on, and `Frame`'s figures don't change unless there is no other way.
- At most 3 times the triangles a bare body took before PR 1 (6,600 for the smallest).

## PRs

| PR | What | Needs |
| --- | --- | --- |
| 1 | **Body** (built): one smooth skin from neck to ankles, underwear, sheets for people, a test that no skin shows through clothes | |
| 2 | **Hands and feet** (built): palm, thumb and fingers, open or closed round what is held; feet with heel and toes. No finger bones yet | 1 |
| 3 | **Faces** (built): eyes, brows, nose, mouth, jaw, ears, a neck flowing into the head; hair, beards and helmets still fitting | 1 |
| 4 | **Peoples:** human, halfling, dwarf, elf, orc, goblin, giant, each with its own face and build; male and female told apart | 2, 3 |
| 5 | **Beast peoples:** kobold, lizardfolk, minotaur, birdfolk; the joins of centaur, drider and scorpion man | 4 |
| 6 | **Clothes and armour:** soft things smooth-shaded, plate keeping hard edges; every kind of garment checked on every people | 5 |

## How a body is made (`item_art/body/person.rs`)

It uses the animals' way of blending solids into a skin (`animal-models.md`, "How a skin is made").

1. **The outline** (`skin/outline.rs`) is what worn things are fitted to: the trunk's ovals, straight from ring to ring, the round neck, shoulders, upper arms and thighs. Underclothes lie only 1.5 mm outside it.
2. **The solids** (`skin/person.rs`, `skin/torso.rs`) are the same shapes a little smaller, blended: the trunk smooth from ring to ring and rounded off between the legs, the round of the shoulder with the upper arm, the thighs, the seat, the neck. `Torso::hollows` carves the spine, breastbone, the line under the chest and the cleft of the seat *into* it. **Shape is made by taking away, never by adding outside the outline**: `Blend::outline` holds the whole skin inside it, eased over 10 mm so no crease shows.
3. **The arms and legs** below are too thin for the skin's cubes. `person/cut.rs` cuts the skin straight across the upper arm (0.6 of the way down) and the thigh (0.45), and `person/oval.rs` goes on from the very points of the cut through ovals (`arm.rs`, `leg.rs`: outer and inner side, front and back as shares, never over 1, of how thick sleeves and hose take the limb to be). So it is one closed surface, open only inside the hands and feet; a test checks every edge.
4. **Underwear** (`person/underwear.rs`) splits the skin along its hems, a piece of its own in white. `Colours::top` says whether there is a top: a woman's, set by `character_look_at`.
5. **The head** (`person/head.rs`) goes on from a cut across the neck (0.42 of the way up), so neck, jaw and skull are one surface. Beast peoples' heads are the shapes they were, shaded smooth, until PR 5.

**Sitting:** `model/weights/hips.rs` keeps flesh and clothes above a hip joint with the trunk and hands them over to the thigh smoothly below it, by height alone, so skin and what lies over it bend alike. A garment needs rows of points about every 40 mm there to fold with the hips (`armour/waist/cover.rs`, `sheet`; the mail skirt had two in all, and the seat came through). Going by the nearest bone alone, the sides of the hips swung back as someone sat down, out through their clothes.

A skin is remembered by its `Layout` (`remembered`, 64 of them), since a crowd shares a few bodies: the trunk and the edges it is cut at. Arms and legs go on from those each time, as hands and feet differ with what is held and worn.

## How hands and feet are made

**Hands.** `item_art/hand/` is where a hand's fingers and thumb are, as lines through their joints (`Digit`), for this many digits (`Parts::digits`: 5; 4 for kobolds and lizardfolk, 3 for birdfolk; half the kind's fingers, tested). Bare hands (`body/person/hand.rs`), gloves and gauntlets (`armour/hands`, `clothing/gloves.rs`) are all built along the same lines, so they agree in every grip:

- `Grip::Flat` in gloves' own pictures, `Relaxed` when empty, `Closed` round something lying across the palm, `Upright` the same turned forwards at the wrist (bows, spears, shields). `Grips::of(worn)` says which hand does which, by `held.rs`' `Hold`.
- What is held goes where the closed fingers go round (`Shape::held_at`), not through the middle of the hand.
- The hand is still one bone. Each finger is a tube with a ring of points at each joint, so finger bones can come later.
- The arms' skin bends apart from the rest (`Bends::Arms`): the wrist shares its points between forearm and hand by a plane across it (`model/weights/hands.rs`), and gloves go with it (`Cover::Arm`).

**Feet.** `foot_shape.rs` is the room a person's foot takes up, heel, arch, ball and toes; the bare foot (`body/person/foot.rs`) is inside it and shoes and foot armour are made round it (`armour/feet/last.rs`), tested. Kobolds and lizardfolk stand on a pad with four clawed toes, birdfolk on a bird's toes (`foot/clawed.rs`), a minotaur on cloven hooves below a pastern; hooves and claws are in their own colour (`foot/horny.rs`).

**Covered.** `Ends::of(worn)`: fingers inside gloves, and toes, claws and hooves inside shoes, hose or socks, are not drawn, so none can poke out. Fingerless gloves, sandals and classical foot guards show them, and backless shoes a hoof or a bird's foot.

**Tails** of upright peoples are held out behind, nearly level (`tail_path`), so none hangs into sight between the legs from in front (owner, 2026-12-22).

**Known, for later PRs:** a kobold's and lizardfolk's shins, leaning, come out through the front of a boot's shaft, as they did (PR 5). A kobold's and lizardfolk's bent knees stand out of straight hose and trousers, as they always have, so the test leaves those two out (PRs 5, 6). Sleeves and torsos leave gaps at the shoulders where skin or lining shows (PR 6). The horse, spider and scorpion halves still meet the upper body at a hard edge (PR 5).

## How a head and face are made

**The shape** is `item_art/face_shape.rs`' `FaceShape`: how far the skin is from the middle of the head in 19 rows by 12 columns a side, in shares of the head's half width, height and depth, so every people's head has it at its own size. It is measured from MakeHuman's base person by `cargo xtask shapes` (`shared::body::PERSON_FACE`; `cargo xtask test` checks it), then settled to fit what is worn on heads: the skull kept inside the rounded head (`Frame::head`) everything is built round, the lower face 0.12 further back, and only 0.6 of the nose's reach past the skull.

- `FaceShape::on(turn, rise, off)` is a point laid on the skin as drawn: degrees round from the front, degrees up. Everything on a face goes through it, so it follows any shape or size of head.
- `head::shape(layout)` is `None` for beasts' heads and between two bodies while shapeshifting, which keep the old head and no face.
- **To change a people's face** (PR 4), change `settled`, or the measured table by layout; eyes, lips, beards and hairlines follow. What stands further out than `front` (the profile neck pieces and cloth go round) will poke through: a test tells.

**On it** (`body/details/person.rs`): eyes (white, iris, pupil, glint, lash line), brows in the hair's colour, lips tinted from the skin, nostrils, the hollows of the ears, tusks. Eyes are brown for everyone: there is no look for their colour yet.

**Ears** (`body/person/ear.rs`): a rim round a hollow, drawn out to a point by `Parts::ears`. `Ends::ears_hidden` leaves them out under helmets, hoods and linen coifs reaching below their middle, and under long hair unless they are long (40 mm), which stand out of it.

**Hair** is smooth, from a hairline by degrees round (`hair/scalp.rs`, `HAIRLINE`) and thinning into the skin; beards lie on the jaw (`beard.rs`), and what hangs is tapering ovals (`lock.rs`). Under linen caps long hair is pressed flat (`Cover::pressed`).

**Known:** the face disappears at the first step of a shapeshift to a beast. Under some hats a corner of the hair shows in front of the ear.

## Taking sheets

An ignored test draws every people: a picture each, a bare man and woman and then seven sets of clothes and armour (`tests/people_sheets/sets.rs`), a row each, from the side, front, rear, three-quarters behind and in front, then at three moments of a walk. It needs no window:

`HOW_DEBUG_SHEETS=<folder> cargo test -p client --lib --features debug-api draw_people_sheets -- --ignored`

`HOW_DEBUG_SHEETS_ONLY=Human,Dwarf` draws only those, `HOW_DEBUG_SHEETS_BARE=true` only the bare rows, `HOW_DEBUG_SHEETS_TRUNK=true` knees to chin close up, `_LEGS` and `_HEADS` those, `_HANDS` and `_FEET` those with sets of their own (`people_sheets/ends.rs`: things held, gloves, footwear), `_HEADS` shows every way of wearing hair and a beard and one of each thing worn on a head or neck (`people_sheets/heads.rs`; `HOW_DEBUG_SHEETS_WORN=true` only the worn), `HOW_DEBUG_SHEETS_SITTING=true` sits them down where they would stand, and `HOW_DEBUG_SHEETS_SIDE=480` makes each drawing that many pixels across (300 otherwise). `numbers.txt` and `others.txt` are as for the animals: compare `others.txt` with the last to see nothing out of scope changed. The drawing itself is shared with the animals' (`tests/sheets/`).

`tests/people_dressed_tests.rs` tries every people in every set, standing, walking and sitting, and fails if more than 4% of the skin (underwear counted) is out through what is worn (before PR 1 up to 19% was, in underclothes; now under 4%, most of it at necklines). It does the same for a human's, a goblin's and a dwarf's face in every hair, beard and head or neck piece (3%, over a bald head's own).

## Speed

Faces (PR 3): in the same room, 6.3 to 6.4 ms a frame against 6.0 to 6.1 before (two runs each, in turn; the patrons differ from run to run).

Hands and feet (PR 2) cost nothing that could be measured: in a full Way Inn's main room (High lighting, 1920 × 1200) the graphics card takes 6.5 ms a frame, 6.5 to 6.7 before: no measurable change. A bare human is 5,674 triangles (5,452 before); the most for any people but the furry-footed halfling is a centaur woman's 8,688.

After PR 1: A bare body takes 4,700 to 8,500 triangles (a halfling's curls 8,000 more), where it took 2,200 to 5,800. Building one takes about 8 ms the first time and little more than its clothes after, being remembered; before it was about 1.5 ms (all times: development builds, one after another, on a busy computer). In a full Way Inn (about 50 in sight, High lighting, 1920 × 1200) the graphics card took 5.2 ms a frame before and 6.3 after, of which about 0.9 is the bodies'.
