//! Clubs: rows of the blunt table.

use super::templates::{CLUB_END, COMMON, HARDWOODS, IRON, KNOWN, ONE, RARE, SHAFT, TWO, USUAL};
use super::{Family, Fitting, Head, Row, Section};
use crate::material::Material;

const CLUB: Family = Family::Club;

/// Clubs, in the order they are rolled from.
pub(super) const CLUBS: &[Row] = &[
    Row {
        name: "Club",
        family: CLUB,
        head: (100, 600),
        handle: (300, 1000),
        ..Row {
            generic: true,
            weight: USUAL,
            ..CLUB_END
        }
    },
    Row {
        name: "Great Club",
        family: CLUB,
        weight: KNOWN,
        head: (400, 800),
        handle: (1000, 1500),
        girth: (2500, 4500),
        hands: TWO,
        ..Row {
            generic: true,
            weight: USUAL,
            ..CLUB_END
        }
    },
    Row {
        name: "Cosh",
        family: CLUB,
        weight: KNOWN,
        heads: &[Head::Sap],
        head: (60, 200),
        handle: (120, 300),
        girth: (200, 300),
        thickness: (18, 24),
        hands: ONE,
        head_materials: &[(Material::Lead, 1)],
        haft_materials: &[(Material::Leather, 1)],
        ..Row {
            generic: true,
            weight: USUAL,
            ..CLUB_END
        }
    },
    Row {
        name: "War Club",
        family: CLUB,
        weight: COMMON,
        heads: &[Head::Knob, Head::Thickened],
        head: (200, 400),
        handle: (600, 900),
        must: &[Fitting::Strap],
        ..CLUB_END
    },
    Row {
        name: "Truncheon",
        family: CLUB,
        weight: COMMON,
        handle: (460, 910),
        thickness: (30, 36),
        section: &[Section::Round],
        must: &[Fitting::Grip],
        hands: ONE,
        haft_materials: HARDWOODS,
        ..SHAFT
    },
    Row {
        name: "Blackjack",
        family: CLUB,
        weight: COMMON,
        heads: &[Head::Sap],
        head: (80, 160),
        handle: (150, 250),
        girth: (200, 300),
        thickness: (18, 24),
        section: &[Section::Round],
        must: &[Fitting::Strap],
        head_materials: &[(Material::Lead, 1)],
        haft_materials: &[(Material::Leather, 1)],
        ..CLUB_END
    },
    Row {
        name: "Sap",
        family: CLUB,
        heads: &[Head::Sap],
        head: (80, 160),
        handle: (150, 250),
        girth: (200, 300),
        thickness: (18, 24),
        section: &[Section::Square],
        head_materials: &[(Material::Lead, 1)],
        haft_materials: &[(Material::Leather, 1)],
        ..CLUB_END
    },
    Row {
        name: "Shillelagh",
        family: CLUB,
        heads: &[Head::Knob],
        head: (80, 150),
        handle: (850, 1450),
        thickness: (25, 30),
        must: &[Fitting::Ferrule, Fitting::Strap],
        girth: (1200, 2000),
        haft_materials: &[(Material::Thorn, 1)],
        ..CLUB_END
    },
    Row {
        name: "Knobkerrie",
        family: CLUB,
        heads: &[Head::Knob],
        head: (100, 150),
        handle: (350, 800),
        girth: (2500, 4000),
        thickness: (20, 26),
        ..CLUB_END
    },
    Row {
        name: "Patu",
        family: CLUB,
        heads: &[Head::Paddle],
        head: (200, 330),
        handle: (100, 200),
        girth: (1500, 3000),
        must: &[Fitting::Strap],
        haft_materials: &[
            (Material::Ebony, 2),
            (Material::Oak, 2),
            (Material::Bone, 1),
        ],
        ..CLUB_END
    },
    Row {
        name: "Waddy",
        family: CLUB,
        weight: RARE,
        heads: &[Head::Crook, Head::Knob],
        head: (150, 300),
        handle: (700, 1000),
        hands: ONE,
        ..CLUB_END
    },
    Row {
        name: "Kanabō",
        family: CLUB,
        weight: RARE,
        heads: &[Head::Studded],
        head: (500, 800),
        handle: (700, 1000),
        girth: (3500, 6000),
        thickness: (35, 45),
        section: &[Section::Hexagonal, Section::Octagonal],
        hands: TWO,
        haft_materials: &[(Material::Oak, 1)],
        ..CLUB_END
    },
    Row {
        name: "Rungu",
        family: CLUB,
        weight: RARE,
        heads: &[Head::Knob],
        head: (100, 140),
        handle: (330, 400),
        girth: (2500, 4000),
        thickness: (20, 26),
        hands: ONE,
        ..CLUB_END
    },
    Row {
        name: "Gunstock War Club",
        family: CLUB,
        weight: RARE,
        heads: &[Head::Crook],
        head: (200, 350),
        handle: (450, 600),
        girth: (1500, 2500),
        ..CLUB_END
    },
    Row {
        name: "Throwing Club",
        family: CLUB,
        heads: &[Head::Knob, Head::Thickened],
        head: (100, 250),
        handle: (300, 450),
        thickness: (22, 28),
        section: &[Section::Round],
        ..CLUB_END
    },
    Row {
        name: "Crowbar",
        family: CLUB,
        tool: true,
        heads: &[Head::Crook],
        handle: (600, 1500),
        thickness: (16, 22),
        section: &[Section::Hexagonal],
        haft_materials: IRON,
        ..SHAFT
    },
];
