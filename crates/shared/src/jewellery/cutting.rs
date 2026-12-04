//! Cutting gems at the Lap (jewellery plan, "Gems"): an abrasive cuts a stone
//! no harder than itself. Emery (corundum, 9) cuts anything up to topaz, ruby
//! and sapphire (9) slowly at a lower chance, and never diamond; Diamond Dust
//! cuts everything. The abrasive is used up by the stone's size. A faceted
//! stone drops one size (diamonds lose at least half their weight); a
//! cabochon keeps its size. The cut stone's quality is the least of the
//! rough's and the work's.

use crate::creature::Size;
use crate::id::Id;
use crate::item::{Item, ItemKind, Made, Quality};
use crate::item_form::{Cut, GemForm, ItemForm};
use crate::material::Material;
use crate::stock::Stock;

/// How an abrasive goes through a stone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cutting {
    Normal,
    /// As hard as the abrasive: `SLOW_TIMES` as long, and one more halving
    /// of the chance.
    Slow,
}

/// How much longer a slow cut takes.
pub const SLOW_TIMES: u32 = 2;
/// A Medium stone's abrasive, in grams (Claude's first guesses): emery wears
/// away far faster than diamond dust. Scaled by the stone's size, at least 1.
pub const EMERY_GRAMS: u32 = 20;
pub const DIAMOND_DUST_GRAMS: u32 = 2;

/// How `abrasive` cuts `stone`, or `None` when it can't (too hard, or not an
/// abrasive and a gem).
pub fn cutting(abrasive: Material, stone: Material) -> Option<Cutting> {
    let tool = abrasive.hardness()?.most;
    let hard = stone.hardness()?.most;
    if !Stock::Abrasive.takes(abrasive) || !Material::GEMS.contains(&stone) {
        return None;
    }
    match (abrasive, tool.cmp(&hard)) {
        (Material::DiamondDust, _) | (_, std::cmp::Ordering::Greater) => Some(Cutting::Normal),
        (_, std::cmp::Ordering::Equal) => Some(Cutting::Slow),
        _ => None,
    }
}

/// The grams of `abrasive` cutting a stone of `size` uses up.
pub fn abrasive_grams(abrasive: Material, size: Size) -> u32 {
    let medium = match abrasive {
        Material::DiamondDust => DIAMOND_DUST_GRAMS,
        _ => EMERY_GRAMS,
    };
    (medium * size.quarters() / Size::Medium.quarters()).max(1)
}

/// A stone's size once cut so: a size smaller faceted, the same as a
/// cabochon.
pub fn cut_size(size: Size, cut: Cut) -> Size {
    match cut {
        Cut::Cabochon | Cut::Uncut => size,
        _ => size.stepped(-1),
    }
}

/// A rough stone's material and size, if it is one (a gem, uncut).
pub fn rough_of(item: &Item) -> Option<(Material, Size)> {
    match &item.form {
        Some(ItemForm::Gem(gem)) if gem.cut == Cut::Uncut => Some((gem.material, item.made.size)),
        _ => None,
    }
}

/// Whether an item is a cut stone, ready to set.
pub fn is_cut(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Gem(gem)) if gem.cut != Cut::Uncut)
}

/// The stone `rough` is cut into: `cut`, its size by `cut_size`, its quality
/// the least of the rough's and `work` (the process's), with `id`.
pub fn cut_gem(rough: &Item, cut: Cut, work: Quality, id: Id) -> Option<Item> {
    let (material, size) = rough_of(rough)?;
    if cut == Cut::Uncut {
        return None;
    }
    let mut stone = Item::new(id, ItemKind::Gem);
    stone.made = Made::for_body(ItemKind::Gem, cut_size(size, cut), None, false);
    stone.quality = Some(rough.quality.unwrap_or_default().min(work));
    stone.made_at = rough.made_at;
    stone.form = Some(ItemForm::Gem(GemForm {
        material,
        cut,
        shape_seed: 0,
    }));
    Some(stone)
}
