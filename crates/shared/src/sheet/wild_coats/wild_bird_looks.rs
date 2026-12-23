//! Wild birds' feathers and markings and bats' coats (Bestiary plan PR 18),
//! from the creature research (`docs/context/research-creatures.md`): black
//! crows and ravens (a hooded crow grey with a black hood), brown or white-headed
//! eagles, hawks barred pale underneath, owls tawny, grey, barn-pale or snowy
//! with their pale facial discs, vultures with bare heads, and brown to black
//! bats. Saved by place, so new ones go at the end; mobs roll them with the
//! weights in `mob::looks`.

use super::super::looks::{Choice, colour, word};
use super::super::markings::{CREAM, Face, Marks, WHITE, marked, marks};
use crate::creature::CreatureKind;

/// A wild bird's feathers, or `None` for a kind that isn't one.
pub(in super::super) fn wild_feathers(kind: CreatureKind) -> Option<&'static [Choice]> {
    use CreatureKind::*;
    Some(match kind {
        Crow => CROW,
        Raven => RAVEN,
        Eagle => EAGLE,
        Hawk => HAWK,
        Owl => OWL,
        Vulture => VULTURE,
        MuteSwan => MUTE_SWAN,
        _ => return None,
    })
}

/// A wild bird's markings; none for a kind without.
pub(in super::super) fn wild_bird_markings(kind: CreatureKind) -> &'static [Choice] {
    use CreatureKind::*;
    match kind {
        Crow => CROW_MARKS,
        Raven => RAVEN_MARKS,
        Eagle => EAGLE_MARKS,
        Hawk => HAWK_MARKS,
        Owl => OWL_MARKS,
        Vulture => VULTURE_MARKS,
        _ => &[],
    }
}

/// A bat's fur, or `None` for a kind that isn't one.
pub(in super::super) fn bat_coat(kind: CreatureKind) -> Option<&'static [Choice]> {
    (kind == CreatureKind::Bat).then_some(BAT_COAT)
}

/// The whole head and the neck's top half.
const fn hood(colour: [u8; 3]) -> Marks {
    Marks {
        hood: true,
        ..marks(colour, false, Face::Bare)
    }
}

/// Glossy black, or a hooded crow's grey.
const CROW: &[Choice] = &[
    colour("Black", [30, 30, 36]),
    colour("Grey", [132, 130, 128]),
];

const RAVEN: &[Choice] = &[colour("Black", [24, 24, 30])];

/// A golden eagle's dark brown, a sea eagle's paler brown.
const EAGLE: &[Choice] = &[
    colour("Dark brown", [74, 54, 38]),
    colour("Brown", [120, 92, 64]),
];

/// Brown, a goshawk's slate grey, a red-tail's rufous.
const HAWK: &[Choice] = &[
    colour("Brown", [112, 82, 56]),
    colour("Slate", [96, 100, 108]),
    colour("Rufous", [150, 90, 56]),
];

/// Tawny, grey, a barn owl's pale gold, a snowy owl's white.
const OWL: &[Choice] = &[
    colour("Tawny", [140, 98, 62]),
    colour("Grey", [128, 122, 114]),
    colour("Pale gold", [214, 178, 120]),
    colour("Snowy", [238, 236, 230]),
];

/// A griffon's tawny, a black vulture's black.
const VULTURE: &[Choice] = &[
    colour("Tawny", [160, 128, 90]),
    colour("Black", [40, 36, 36]),
];

/// White, or very rarely (`mob::looks`) a melanistic one's sooty black, its
/// bill as orange as any.
const MUTE_SWAN: &[Choice] = &[
    colour("White", [246, 246, 242]),
    colour("Black", [38, 36, 38]),
];

/// Plain, or (the grey ones) a hooded crow's black hood.
const CROW_MARKS: &[Choice] = &[word("Plain"), marked("Black hood", hood([30, 30, 36]))];

const RAVEN_MARKS: &[Choice] = &[word("Plain")];

/// Plain, a golden eagle's golden nape, or a white head (a bald eagle's).
const EAGLE_MARKS: &[Choice] = &[
    word("Plain"),
    marked(
        "Golden nape",
        Marks {
            hackles: true,
            ..marks([200, 150, 72], false, Face::Bare)
        },
    ),
    marked("White head", hood(WHITE)),
];

/// A pale barred belly, or plain.
const HAWK_MARKS: &[Choice] = &[
    marked("Pale belly", marks(CREAM, true, Face::Bare)),
    word("Plain"),
];

/// A pale facial disc and belly (a barn owl's white), or a plain face.
const OWL_MARKS: &[Choice] = &[
    marked("Pale face", marks(CREAM, true, Face::Whole)),
    marked("White face", marks(WHITE, true, Face::Whole)),
    word("Plain"),
];

/// The bare head and neck, pink or grey.
const VULTURE_MARKS: &[Choice] = &[
    marked("Bare pink head", hood([214, 160, 150])),
    marked("Bare grey head", hood([150, 146, 142])),
];

/// Brown, dark brown, a flying fox's golden mantle colour, and black.
const BAT_COAT: &[Choice] = &[
    colour("Brown", [96, 70, 50]),
    colour("Dark brown", [58, 42, 32]),
    colour("Golden", [170, 120, 64]),
    colour("Black", [32, 28, 28]),
];
