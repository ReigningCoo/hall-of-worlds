//! What a shield design is like in the game, found by making it many times
//! as a shop would (`roll_design`): ordinary size, Common, fixed seeds. The
//! first one is the one pictured.

use shared::creature::Size;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::rng::Seed;
use shared::shield::{
    Boss, Construction, Design, Extra, Facing, Grip, Pattern, Profile, Rim, ShieldForm, roll_design,
};

use super::blunt_facts::most_often;

/// How many are made of each design to find what it is like.
const MADE: u64 = 200;
/// Where the seeds start, so the pictures stay the same from run to run.
const FIRST_SEED: u64 = 0x5EED_5D1E;

/// What a design turns out like, most often first.
pub(super) struct Facts {
    /// Shortest and tallest, narrowest and widest, in centimetres.
    pub height: (u16, u16),
    pub width: (u16, u16),
    pub constructions: Vec<Construction>,
    pub mains: Vec<Material>,
    pub facings: Vec<Facing>,
    pub rims: Vec<Rim>,
    pub bosses: Vec<Boss>,
    pub grips: Vec<Grip>,
    pub profiles: Vec<Profile>,
    pub patterns: Vec<Pattern>,
    /// What every one has.
    pub extras: Vec<Extra>,
    /// Darts its hollow holds.
    pub darts: u8,
    /// The middle weight, in grams.
    pub grams: u32,
    /// Its cells, across by along, each once, smallest first.
    pub shapes: Vec<(u8, u8)>,
    /// The one pictured.
    pub example: Item,
}

/// Makes the design `MADE` times and gathers what it is like.
pub(super) fn facts(design: Design) -> Facts {
    let made: Vec<ShieldForm> = (0..MADE)
        .filter_map(|n| {
            let mut rng = Seed::new(FIRST_SEED + n).derive(design.name()).rng();
            roll_design(&mut rng, design, Size::Medium, None)
        })
        .collect();
    let first = *made
        .first()
        .unwrap_or_else(|| panic!("no {} made", design.name()));
    let span = |values: Vec<u16>| {
        let low = values.iter().copied().min().unwrap_or_default();
        (low, values.iter().copied().max().unwrap_or_default())
    };
    let mut grams: Vec<u32> = made.iter().map(ShieldForm::grams).collect();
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
    let mut example = Item::new(Id::for_test(1), ItemKind::Shield);
    example.quality = Some(Quality::Common);
    example.form = Some(ItemForm::Shield(Box::new(first)));
    Facts {
        height: span(made.iter().map(|form| form.height).collect()),
        width: span(made.iter().map(|form| form.width).collect()),
        constructions: most_often(made.iter().map(|form| form.construction)),
        mains: most_often(made.iter().map(|form| form.main)),
        facings: most_often(made.iter().map(|form| form.facing)),
        rims: most_often(made.iter().map(|form| form.rim)),
        bosses: most_often(made.iter().map(|form| form.boss)),
        grips: most_often(made.iter().map(|form| form.grip)),
        profiles: most_often(made.iter().map(|form| form.profile)),
        patterns: most_often(made.iter().map(|form| form.paint.pattern)),
        extras: Extra::ALL
            .into_iter()
            .filter(|&extra| made.iter().all(|form| form.extras.has(extra)))
            .collect(),
        darts: first.darts,
        grams: grams[grams.len() / 2],
        shapes,
        example,
    }
}
