//! What a named blunt weapon is like in the game, found by making it many
//! times the way a shop would (`commission_blunt`): ordinary size, Common,
//! fixed seeds. Only those that come out with its own name count. The first
//! one is the one pictured, with any hidden part left out, as others see it.

use shared::blade::Hands;
use shared::blunt::{
    Back, BluntForm, Build, Head, Hidden, Join, Loudness, Snare, Top, commission_blunt,
};
use shared::creature::Size;
use shared::id::Id;
use shared::item::{Item, Quality};
use shared::item_form::{ItemForm, Limits};
use shared::material::Material;
use shared::rng::Seed;

/// How many are made of each weapon to find what it is like.
const MADE: u64 = 200;
/// Where the seeds start, so the pictures stay the same from run to run.
const FIRST_SEED: u64 = 0x5EED_B1A7;

/// What a weapon called this turns out like, most often first.
pub(super) struct Facts {
    pub build: Build,
    /// Shortest and longest end to end (`length`), in millimetres.
    pub length: (u16, u16),
    pub head: (u16, u16),
    pub handle: (u16, u16),
    pub hands: Vec<Hands>,
    pub heads: Vec<Head>,
    pub tops: Vec<Top>,
    pub backs: Vec<Back>,
    pub joins: Vec<Join>,
    pub head_materials: Vec<Material>,
    pub haft_materials: Vec<Material>,
    /// Cut, stab and blunt, in whole per cents adding up to 100, on average.
    pub shares: (u32, u32, u32),
    pub loudness: Vec<Loudness>,
    pub snare: Option<Snare>,
    /// Thrown with Ranged Attack too.
    pub thrown: bool,
    /// Thrown on its cord, and pulled back.
    pub on_a_line: bool,
    pub tool: bool,
    /// The middle weight, in grams.
    pub grams: u32,
    /// Its cells, across by along, each once, smallest first.
    pub shapes: Vec<(u8, u8)>,
    /// The one pictured.
    pub example: Item,
}

/// How long it is end to end, as the family tables give it: a hammer's haft,
/// a flail with its head hanging, a chain weapon's cord, a whip with its
/// lash, a knuckleduster across the knuckles.
pub(super) fn length(form: &BluntForm) -> u16 {
    match form.build {
        Build::Shaft | Build::Thickened | Build::Top | Build::Joined | Build::Lash => {
            form.head + form.handle
        }
        Build::Side | Build::Cord => form.handle,
        Build::Hand => form.head,
    }
}

/// Makes the weapon `MADE` times and gathers what those named it are like.
pub(super) fn facts(name: &str) -> Facts {
    let made: Vec<BluntForm> = (0..MADE)
        .filter_map(|n| {
            let mut rng = Seed::new(FIRST_SEED + n).rng();
            commission_blunt(&mut rng, name, Quality::Common, Size::Medium, &Limits::NONE)
        })
        .map(|rolled| rolled.form)
        .filter(|form| form.name() == name)
        .collect();
    let first = *made
        .first()
        .unwrap_or_else(|| panic!("no {name} made comes out with its name"));
    let span = |values: Vec<u16>| {
        let low = values.iter().copied().min().unwrap_or_default();
        (low, values.iter().copied().max().unwrap_or_default())
    };
    let mut grams: Vec<u32> = made.iter().map(BluntForm::grams).collect();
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
    let mut example = Item::new(Id::for_test(1), first.family.kind());
    example.quality = Some(Quality::Common);
    let shown = BluntForm {
        hidden: Hidden::None,
        ..first
    };
    example.form = Some(ItemForm::Blunt(Box::new(shown)));
    let thrown = shared::ranged::thrown_blunt(&first).is_some();
    Facts {
        build: first.build,
        length: span(made.iter().map(length).collect()),
        head: span(made.iter().map(|form| form.head).collect()),
        handle: span(made.iter().map(|form| form.handle).collect()),
        hands: most_often(made.iter().map(|form| form.hands)),
        heads: most_often(made.iter().map(|form| form.head_kind)),
        tops: most_often(made.iter().map(|form| form.top)),
        backs: most_often(made.iter().map(|form| form.back)),
        joins: most_often(made.iter().map(|form| form.join)),
        head_materials: most_often(made.iter().map(|form| form.head_material)),
        haft_materials: most_often(made.iter().map(|form| form.haft_material)),
        shares: shares(&made),
        loudness: most_often(made.iter().map(BluntForm::loudness)),
        snare: first.snare(),
        thrown,
        on_a_line: thrown && matches!(name, "Aklys" | "Rope Dart"),
        tool: first.is_tool(),
        grams: grams[grams.len() / 2],
        shapes,
        example,
    }
}

/// The average cut and stab, to the nearest 5%, and blunt the rest.
fn shares(made: &[BluntForm]) -> (u32, u32, u32) {
    let count = made.len() as u32;
    let average = |of: fn(&BluntForm) -> u16| {
        let total: u32 = made.iter().map(|form| u32::from(of(form))).sum();
        // Thousandths to per cents, rounded to the nearest 5.
        (total / count + 25) / 50 * 5
    };
    let cut = average(|form| form.shares().cut);
    let stab = average(|form| form.shares().stab);
    (cut, stab, 100 - cut - stab)
}

/// Each value once, the most often seen first; ties in the order first seen.
pub(super) fn most_often<T: PartialEq + Copy>(values: impl Iterator<Item = T>) -> Vec<T> {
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
