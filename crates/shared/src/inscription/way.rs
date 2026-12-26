//! Which tools write in what (owner's table), and which of the things one has
//! would do.

use super::Medium;
use crate::blade::Family;
use crate::durability::{best_tool, hardness};
use crate::id::Id;
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;

/// A way of writing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// A finger, or whatever is in the hand.
    Finger,
    PenAndInk,
    Knife,
    Chisel,
    HammerAndChisel,
    /// Anything sharp and harder than the stone.
    Point,
    /// An athame: a point made for it.
    Athame,
}

/// A way that can be used, and the items it uses (to wear, or ink to spend).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub way: Way,
    pub tools: Vec<Id>,
}

/// The blunt weapons a chisel is struck with, by their rows' names: not a
/// Sledgehammer, which takes both hands.
const STRIKERS: [&str; 2] = ["Hammer", "Mallet"];

impl Medium {
    /// The ways of writing in it, quickest first. None for metal: the runes
    /// in it are a craft's work, not done by hand.
    pub fn ways(self) -> &'static [Way] {
        match self {
            Self::Dirt => &[Way::Finger],
            Self::Paper => &[Way::PenAndInk],
            Self::Wood => &[Way::HammerAndChisel, Way::Chisel, Way::Knife],
            Self::ScratchedStone => &[Way::Athame, Way::Point],
            Self::CutStone => &[Way::HammerAndChisel],
            Self::Metal(_) => &[],
        }
    }
}

/// The quickest way to write in `medium` with these items, if there is one.
/// Broken ones are no use.
pub fn way_to_write(medium: Medium, items: &[&Item]) -> Option<Found> {
    let ways = medium.ways();
    ways.iter().find_map(|&way| way.found(medium, items))
}

impl Way {
    /// This way, if the items allow it.
    pub(super) fn found(self, medium: Medium, items: &[&Item]) -> Option<Found> {
        let best = |is: fn(&Item) -> bool| {
            let tool = best_tool(items.iter().copied(), is);
            tool.map(|tool| tool.id)
        };
        let point = |is: fn(&Item) -> bool| {
            let bites = |item: &Item| is(item) && sharp(item).is_some_and(|it| it > stone(medium));
            best_tool(items.iter().copied(), bites).map(|tool| tool.id)
        };
        let tools = match self {
            Self::Finger => vec![],
            // The emptiest bottle first, as for scrolls. There is no pen in
            // the game: ink brings its own, there too.
            Self::PenAndInk => {
                let inks = items.iter().filter(|item| item.ink_left().is_some());
                vec![inks.min_by_key(|item| item.ink_left())?.id]
            }
            Self::Knife => vec![best(is_knife)?],
            Self::Chisel => vec![best(is_chisel)?],
            Self::HammerAndChisel => vec![best(is_striker)?, best(is_chisel)?],
            Self::Point => vec![point(|_| true)?],
            Self::Athame => vec![point(is_athame)?],
        };
        Some(Found { way: self, tools })
    }
}

/// `medium`'s hardness on `durability`'s scale.
fn stone(medium: Medium) -> u16 {
    (medium.hardness_tenths() / 10) as u16
}

/// How hard an item's edge or point is, if it has one. Tools that don't say
/// what they are made of are smithed of iron at least.
fn sharp(item: &Item) -> Option<u16> {
    use crate::material::Material::Iron;
    match (&item.form, item.kind) {
        (Some(ItemForm::Blade(blade)), _) => Some(hardness(blade.blade_metal)),
        (_, ItemKind::Chisel | ItemKind::Awl | ItemKind::Graver) => Some(hardness(Iron)),
        _ => None,
    }
}

fn is_chisel(item: &Item) -> bool {
    item.kind == ItemKind::Chisel
}

/// Any knife or dagger, as in the kitchen.
fn is_knife(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Blade(blade))
        if matches!(blade.family, Family::Knife | Family::Dagger))
}

fn is_athame(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Blade(blade)) if blade.name() == "Athame")
}

fn is_striker(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Blunt(blunt)) if STRIKERS.contains(&blunt.name()))
}
