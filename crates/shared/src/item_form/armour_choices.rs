//! What can be asked of a kind of armour or footwear: each value of each option that
//! a roll asked for it, with the rest of the request, makes from a fixed seed or two,
//! so the same everywhere and never one that can't be made.

use super::armour::Piece;
use super::armour_ask::armour_form_to;
use super::choices::Choices;
use super::fields::fields;
use super::request::{Field, RollRequest};
use crate::armour::torso::{Links, PlateSize, Rings, ScaleShape, Weave};
use crate::armour::{Construction, Dye, Finish, Style};
use crate::footwear::{Build, Decoration, Fastening, Heel, Height, Toe};
use crate::item::{ItemKind, Quality};
use crate::material::Material;
use crate::rng::Seed;

/// How many seeds a value is tried with. Each roll already tries many times over.
const SEEDS: u64 = 2;

/// Each option's values for this piece.
pub(super) fn armour_choices(
    kind: ItemKind,
    piece: Piece,
    quality: Quality,
    request: &RollRequest,
) -> Choices {
    let options = Options {
        kind,
        piece,
        quality,
        request,
    };
    Choices {
        styles: options.values(Field::Style, Style::ALL, |request, style| RollRequest {
            style: Some(style),
            ..request
        }),
        constructions: options.values(Field::Construction, Construction::ALL, |request, made| {
            RollRequest {
                construction: Some(made),
                ..request
            }
        }),
        materials: options.values(Field::Material, Material::ALL, |request, material| {
            RollRequest {
                material: Some(material),
                ..request
            }
        }),
        finishes: options.values(Field::Finish, Finish::all(), |request, finish| {
            RollRequest {
                finish: Some(finish),
                ..request
            }
        }),
        dyes: options.values(Field::Dye, Dye::ALL, |request, dye| RollRequest {
            dye: Some(dye),
            ..request
        }),
        links: options.values(Field::Links, Links::ALL, |request, links| RollRequest {
            links: Some(links),
            ..request
        }),
        weaves: options.values(Field::Weave, Weave::ALL, |request, weave| RollRequest {
            weave: Some(weave),
            ..request
        }),
        rings: options.values(Field::Rings, Rings::ALL, |request, rings| RollRequest {
            rings: Some(rings),
            ..request
        }),
        sleeves: options.values(Field::Sleeves, [true, false], |request, sleeves| {
            RollRequest {
                sleeves: Some(sleeves),
                ..request
            }
        }),
        scale_shapes: options.values(Field::ScaleShape, ScaleShape::ALL, |request, shape| {
            RollRequest {
                scale_shape: Some(shape),
                ..request
            }
        }),
        plate_sizes: options.values(Field::PlateSize, PlateSize::ALL, |request, size| {
            RollRequest {
                plate_size: Some(size),
                ..request
            }
        }),
        ..footwear_choices(&options)
    }
}

/// Footwear's own options (leatherwork plan PR 4); none for armour.
fn footwear_choices(options: &Options) -> Choices {
    Choices {
        builds: options.values(Field::Build, Build::ALL, |request, build| RollRequest {
            build: Some(build),
            ..request
        }),
        heights: options.values(Field::Height, Height::ALL, |request, height| RollRequest {
            height: Some(height),
            ..request
        }),
        toes: options.values(Field::Toe, Toe::ALL, |request, toe| RollRequest {
            toe: Some(toe),
            ..request
        }),
        heels: options.values(Field::Heel, Heel::ALL, |request, heel| RollRequest {
            heel: Some(heel),
            ..request
        }),
        fastenings: options.values(Field::Fastening, Fastening::ALL, |request, fastening| {
            RollRequest {
                fastening: Some(fastening),
                ..request
            }
        }),
        decorations: options.values(Field::Decoration, Decoration::ALL, |request, decoration| {
            RollRequest {
                decoration: Some(decoration),
                ..request
            }
        }),
        ..Choices::default()
    }
}

/// What is being asked about.
struct Options<'a> {
    kind: ItemKind,
    piece: Piece,
    quality: Quality,
    request: &'a RollRequest,
}

impl Options<'_> {
    /// The values of one option that can be made with the rest of the request, in
    /// order: none if the piece doesn't take it.
    fn values<T: Copy>(
        &self,
        field: Field,
        all: impl IntoIterator<Item = T>,
        ask: impl Fn(RollRequest, T) -> RollRequest,
    ) -> Vec<T> {
        if !fields(self.kind).contains(&field) {
            return Vec::new();
        }
        let rest = self.request.without(field);
        let made = |request: &RollRequest| {
            (0..SEEDS).any(|n| {
                let mut rng = Seed::new(n).derive("roll choices").rng();
                armour_form_to(self.piece, &mut rng, self.quality, request).is_ok()
            })
        };
        all.into_iter()
            .filter(|&value| made(&ask(rest, value)))
            .collect()
    }
}
