//! Runes: each of the 32 a hidden skill, in `hall::RUNES`' order, so a rune's
//! number is its place here (`rune::skill_of`). Never shown to players (owner).
//! What they lean on is Claude's first guess.

use crate::sheet::Attribute::{Intellect, Will};

use super::super::draft::{Draft, branch, hidden, leaf};

pub(in super::super) const RUNES: Draft = hidden(branch(
    "runes",
    "Runes",
    &[Intellect, Will],
    &[
        leaf("feoh", "Feoh", &[]),
        leaf("ur", "Ur", &[]),
        leaf("thorn", "Þorn", &[]),
        leaf("os", "Os", &[]),
        leaf("rad", "Rad", &[]),
        leaf("cen", "Cen", &[]),
        leaf("gyfu", "Gyfu", &[]),
        leaf("wynn", "Wynn", &[]),
        leaf("haegl", "Hægl", &[]),
        leaf("nyd", "Nyd", &[]),
        leaf("is", "Is", &[]),
        leaf("ger", "Ger", &[]),
        leaf("eoh", "Eoh", &[]),
        leaf("peorth", "Peorð", &[]),
        leaf("eolh", "Eolh", &[]),
        leaf("sigel", "Sigel", &[]),
        leaf("tiw", "Tiw", &[]),
        leaf("beorc", "Beorc", &[]),
        leaf("eh", "Eh", &[]),
        leaf("mann", "Mann", &[]),
        leaf("lagu", "Lagu", &[]),
        leaf("ing", "Ing", &[]),
        leaf("ethel", "Eþel", &[]),
        leaf("daeg", "Dæg", &[]),
        leaf("ac", "Ac", &[]),
        leaf("yr", "Yr", &[]),
        leaf("ior", "Ior", &[]),
        leaf("ear", "Ear", &[]),
        leaf("gar", "Gar", &[]),
        leaf("calc", "Calc", &[]),
        leaf("cweorth", "Cweorð", &[]),
        leaf("stan", "Stan", &[]),
    ],
));
