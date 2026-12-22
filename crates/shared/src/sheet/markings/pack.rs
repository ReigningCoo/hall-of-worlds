//! Markings of the animals kept for carrying: donkeys, mules, camels,
//! llamas, alpacas and reindeer.

use super::super::Choice;
use super::super::looks::word;
use super::{CREAM, DARK, Face, Marks, WHITE, marked, marks, patched};

/// Donkeys: mostly a dark cross over the shoulders and along the back, or a
/// pale muzzle, eyes and belly; mobs roll these with the weights in `mob::looks`.
/// (One colour each, so a donkey has the cross or the pale points, not both.)
pub(super) const DONKEY: &[Choice] = &[
    word("Plain"),
    marked("Dark cross", DONKEY_CROSS),
    marked("Pale points", marks(CREAM, true, Face::Mask)),
];

/// A donkey's dark stripe along the back and across the shoulders.
const DONKEY_CROSS: Marks = Marks {
    eel: true,
    cross: true,
    ..marks([58, 48, 42], false, Face::Bare)
};

/// Mules: mostly a donkey's mealy pale points, sometimes its cross, or a
/// horse's blaze.
pub(super) const MULE: &[Choice] = &[
    word("Plain"),
    marked("Pale points", marks(CREAM, true, Face::Mask)),
    marked("Dark cross", DONKEY_CROSS),
    marked("Blaze", marks(WHITE, false, Face::Blaze)),
];

/// Camels: plain, or paler underneath.
pub(super) const CAMEL: &[Choice] = &[
    word("Plain"),
    marked("Pale belly", marks(CREAM, true, Face::Bare)),
];

/// Llamas and alpacas: plain, a white face, or piebald.
pub(super) const LLAMA: &[Choice] = &[
    word("Plain"),
    marked("White face", marks(WHITE, false, Face::Whole)),
    patched("White patches", WHITE, 18),
    patched("Dark patches", DARK, 19),
];

/// Reindeer: mostly a pale neck and belly; mobs roll these with the weights in
/// `mob::looks`.
pub(super) const REINDEER: &[Choice] = &[
    word("Plain"),
    marked(
        "Pale neck and belly",
        Marks {
            hackles: true,
            ..marks(CREAM, true, Face::Bare)
        },
    ),
];
