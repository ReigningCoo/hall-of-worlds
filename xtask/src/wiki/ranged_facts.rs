//! What a ranged weapon of a design is like in the game, found by rolling it many
//! times at an ordinary size from fixed seeds (`roll_design`). The first one is
//! the one pictured.

use shared::creature::Size;
use shared::id::Id;
use shared::item::{Item, Quality};
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::ranged::{Design, Profile, RangedForm, Spanning, roll_design};
use shared::rng::Seed;

/// How many are made of each design.
const MADE: u64 = 200;
/// Where the seeds start, so the pictures stay the same from run to run.
const FIRST_SEED: u64 = 0x5EED_B0A5;

/// What a design turns out like, most often first.
pub(super) struct Facts {
    /// Shortest and longest, in millimetres.
    pub length: (u16, u16),
    /// Lightest and heaviest draw, in kgf, for bows and crossbows.
    pub draw: Option<(u16, u16)>,
    pub hands: u8,
    pub mains: Vec<Material>,
    pub seconds: Vec<Material>,
    pub profiles: Vec<Profile>,
    pub spannings: Vec<Spanning>,
    /// The middle weight, in grams.
    pub grams: u32,
    /// Its cells, across by along, each once, smallest first.
    pub shapes: Vec<(u8, u8)>,
    /// The one pictured.
    pub example: Item,
}

/// Rolls the design `MADE` times and gathers what it is like.
pub(super) fn facts(design: Design) -> Facts {
    let made: Vec<RangedForm> = (0..MADE)
        .filter_map(|n| {
            let mut rng = Seed::new(FIRST_SEED + n).rng();
            roll_design(&mut rng, design, Size::Medium, None)
        })
        .collect();
    let first = *made
        .first()
        .unwrap_or_else(|| panic!("no {} can be made", design.name()));
    let span = |values: Vec<u16>| {
        let low = values.iter().copied().min().unwrap_or_default();
        (low, values.iter().copied().max().unwrap_or_default())
    };
    let mut grams: Vec<u32> = made.iter().map(RangedForm::grams).collect();
    grams.sort_unstable();
    let mut shapes: Vec<(u8, u8)> = made
        .iter()
        .map(|form| {
            let shape = form.shape();
            (shape.width, shape.height)
        })
        .collect();
    shapes.sort_unstable();
    shapes.dedup();
    let mut example = Item::new(Id::for_test(1), design.family().kind());
    example.quality = Some(Quality::Common);
    example.form = Some(ItemForm::Ranged(first));
    Facts {
        length: span(made.iter().map(|form| form.length).collect()),
        draw: design
            .family()
            .draws()
            .then(|| span(made.iter().map(|form| form.draw).collect())),
        hands: first.hands(),
        mains: most_often(made.iter().map(|form| form.main)),
        seconds: most_often(made.iter().filter_map(|form| form.second)),
        profiles: most_often(made.iter().filter_map(|form| form.profile)),
        spannings: most_often(made.iter().filter_map(|form| form.spanning)),
        grams: grams[grams.len() / 2],
        shapes,
        example,
    }
}

/// Each value once, the most often seen first; ties in the order first seen.
fn most_often<T: PartialEq + Copy>(values: impl Iterator<Item = T>) -> Vec<T> {
    let mut counted: Vec<(T, usize)> = Vec::new();
    for value in values {
        match counted.iter_mut().find(|(seen, _)| *seen == value) {
            Some((_, count)) => *count += 1,
            None => counted.push((value, 1)),
        }
    }
    counted.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    counted.into_iter().map(|(value, _)| value).collect()
}
