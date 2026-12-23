//! A creature look's pieces in millimetres, at its real size, standing on the ground.

use bevy::prelude::*;
use shared::body::{Hair, Layout};

use super::super::body::{Hold, Shaped, Triangle, bare_pieces, great_eye, tack_on};
use super::super::colours::{Colours, FLESH, PAINTED, jelly, material};
use super::super::hand::Grips;
use super::super::morph::blend_colours;
use super::super::{Look, character};
use super::bones::BodyPart;

/// How a piece of a model moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art) enum Bends {
    /// With the body by place: the skin and hair.
    ByPlace,
    /// By place but never with the forearms or hands: what is worn on the body,
    /// so a hem by the hands stays put when they are raised.
    Body,
    /// By place but never with the legs: the arms' skin, and what is worn on them.
    Arms,
    /// By place, folded wings too: feathers.
    Feathers,
    /// Whole with this body part (`BodyPart`): what is held, slung or hung.
    With(u32),
}

/// How many of a dressed character's first pieces are its skin and coat
/// (`character::dressed`): the skin, its markings, the underwear, a taur's
/// coat, then the arms'
/// skin and markings.
const SKIN_PIECES: usize = 6;
/// Where the arms' are among those.
const ARM_PIECES: usize = 4;

/// One piece of a model.
pub(super) struct Piece {
    /// In millimetres.
    pub(super) shaped: Shaped,
    pub(super) material: StandardMaterial,
    pub(super) bends: Bends,
}

/// What a model is made of.
pub(super) struct Pieces {
    pub(super) pieces: Vec<Piece>,
    /// How many of them, from the first, are the body's own, not worn or held.
    pub(super) body: usize,
    /// The skin and any coat alone: the body's closed surface, without what is worn
    /// or sheets of hair (whose inner faces would look hidden by the body).
    pub(super) skin: Vec<Triangle>,
    /// The same of the arms, where they are apart from the rest.
    pub(super) arms: Vec<Triangle>,
    /// How its hands are held.
    pub(super) grips: Grips,
    /// The body as built, at its real size, for telling which part each point is on.
    pub(super) layout: Layout,
}

/// The pieces of a creature's look, `None` for a look that isn't a body.
pub(super) fn pieces(look: &Look) -> Option<Pieces> {
    match look {
        Look::Character {
            kind,
            worn,
            colours,
            hair,
            height,
        } => {
            let (pieces, bends, layout) = character::dressed(*kind, worn, *colours, *hair)?;
            // Every frame is a person's height: shrunk or grown to the kind's own, as
            // `Layout::at_size` does, then to its own Height.
            let standing = Layout::at_size(*kind)?.scaled(*height);
            let share = standing.spine.base[1] as f32 / (layout.spine.base[1] as f32).max(1.0);
            let mut pieces: Vec<Piece> = (pieces.into_iter().zip(bends))
                .map(|((shaped, material), bends)| Piece {
                    shaped: shaped.placed(Quat::IDENTITY, |corner| corner * share),
                    material,
                    bends,
                })
                .collect();
            let surface = |pieces: &[Piece]| -> Vec<Triangle> {
                (pieces.iter())
                    .flat_map(|piece| &piece.shaped.triangles)
                    .copied()
                    .collect()
            };
            let skin = surface(&pieces[..ARM_PIECES]);
            let arms = surface(&pieces[ARM_PIECES..SKIN_PIECES]);
            let body = (pieces.iter().take(character::BODY_PIECES))
                .filter(|piece| !piece.shaped.is_empty())
                .count();
            pieces.retain(|piece| !piece.shaped.is_empty());
            Some(Pieces {
                pieces,
                body,
                skin,
                arms,
                grips: Grips::of(worn),
                layout: standing,
            })
        }
        Look::Body {
            layout,
            height,
            colours,
            hair,
            tack,
        } => {
            // A body standing on two legs is drawn as tall as `height`; an animal's
            // layout is its own size already.
            let share = match layout.frame() {
                Some(frame) => *height as f32 / frame.height as f32,
                None => 1.0,
            };
            let layout = layout.scaled((share * WHOLE as f32) as i32);
            let mut pieces = bare(&layout, *colours, *hair);
            if let Some(tack) = tack {
                let worn = tack_on(&layout, tack).0.into_iter();
                pieces
                    .pieces
                    .extend(worn.map(|(stuff, hold, triangles)| Piece {
                        shaped: triangles.into(),
                        material: material(stuff.colour(tack)),
                        bends: match hold {
                            Hold::Trunk => Bends::With(BodyPart::TRUNK),
                            Hold::Neck => Bends::With(BodyPart::NECK),
                            Hold::Skin => Bends::ByPlace,
                        },
                    }));
            }
            Some(pieces)
        }
        Look::Morph(morph) => {
            let t = morph.along();
            let layout = Layout::blend(&morph.from, &morph.to, t);
            let colours = blend_colours(&morph.colours[0], &morph.colours[1], t);
            let hair = morph.hair[usize::from(t >= shared::body::BLEND_WHOLE / 2)];
            Some(bare(&layout, colours, hair))
        }
        Look::Portrait(inner) => pieces(inner),
        _ => None,
    }
}

/// Thousandths, as `Layout::scaled` takes.
const WHOLE: i32 = 1000;

/// The great eye's white, gold iris and black pupil (a floating eye's).
const EYE: [[u8; 3]; 3] = [[240, 236, 222], [212, 160, 40], [16, 12, 10]];

/// A bare body: skin, its markings, a taur's coat, feathers, hair, an animal's long hair
/// and bare red skin, an animal's details in their own colours, and a floating eye's
/// great eye; a body of jelly see-through.
fn bare(layout: &Layout, colours: Colours, hair: Hair) -> Pieces {
    let see_through = layout.parts.jelly != shared::body::Jelly::None;
    let [skin, marked, coat, feathers, hair, mane, flesh, details] =
        bare_pieces(layout, hair, &colours);
    let surface = [&skin, &marked, &coat, &details]
        .into_iter()
        .flat_map(|shaped| &shaped.triangles)
        .copied()
        .collect();
    let pieces: Vec<Piece> = [
        (skin, colours.skin, Bends::ByPlace),
        (
            marked,
            colours.marks.map_or(colours.skin, |marks| marks.colour),
            Bends::ByPlace,
        ),
        (coat, colours.coat, Bends::ByPlace),
        (feathers, colours.feathers, Bends::Feathers),
        (hair, colours.hair, Bends::ByPlace),
        (mane, colours.mane, Bends::ByPlace),
        (flesh, FLESH, Bends::ByPlace),
        (details, PAINTED, Bends::ByPlace),
    ]
    .into_iter()
    .chain(
        (great_eye(layout).into_iter().zip(EYE))
            .map(|(eye, colour)| (eye.into(), colour, Bends::ByPlace)),
    )
    .filter(|(shaped, ..)| !shaped.is_empty())
    .map(|(shaped, colour, bends)| Piece {
        shaped,
        material: match see_through {
            true => jelly(colour),
            false => material(colour),
        },
        bends,
    })
    .collect();
    Pieces {
        body: pieces.len(),
        pieces,
        skin: surface,
        arms: Vec::new(),
        grips: Grips::default(),
        layout: *layout,
    }
}
