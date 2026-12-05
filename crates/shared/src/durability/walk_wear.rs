//! Footwear wearing by walking (durability plan PR 4, owner's table): each
//! cell walked wears what is on the feet by the ground under it, barely on
//! grass, most on the rough stone of caves.

use super::{WearOwed, Wears, Worn, hardness, rules, toughness};
use crate::dungeon::Cell;
use crate::item::{Inventory, Item};
use crate::material::{Category, Material};

/// Wear on Common leather footwear for a cell of bare ground, in
/// thousandths of a hundredth of a percent (Claude's first guess): 0.0025%,
/// so a pair walks 40 000 cells of floor, 16 000 of cave, before breaking.
pub const FOOTWEAR_WEAR: u32 = 250;

/// The cells a step on the world map stands for: a world map point is 16
/// cells of the wilderness.
pub const WORLD_MAP_CELLS: u32 = 16;

/// The ground walked on, for wearing footwear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ground {
    /// Grass, gardens, fields and herb beds: barely (0.2×).
    Soft,
    /// Bare ground and buildings' floors (1×).
    Bare,
    /// Roads of every kind and bridges (1.5×).
    Road,
    /// The rough stone floors of caves (2.5×).
    Rough,
    /// Water and shallows (1×, leather wet 1.5×).
    Wet,
}

impl Ground {
    /// The ground a cell is; `rough` for a cave's floors.
    pub fn of(cell: Cell, rough: bool) -> Self {
        match cell {
            Cell::Grass | Cell::Garden | Cell::Field | Cell::FieldGate | Cell::HerbBed => {
                Self::Soft
            }
            Cell::Water | Cell::Shallows => Self::Wet,
            _ if cell.is_road() => Self::Road,
            Cell::Floor | Cell::Door | Cell::Hole if rough => Self::Rough,
            _ => Self::Bare,
        }
    }

    /// Its wear in hundredths of bare ground's, on `material`.
    fn percent(self, material: Option<Material>) -> u32 {
        let leather = material.is_some_and(|it| it.category() == Category::Leather);
        match self {
            Self::Soft => 20,
            Self::Bare => 100,
            Self::Road => 150,
            Self::Rough => 250,
            Self::Wet if leather => 150,
            Self::Wet => 100,
        }
    }
}

/// What a cell of `ground` wears `item` by, in thousandths of a hundredth:
/// `FOOTWEAR_WEAR` by the ground, × leather's hardness (30) ÷ its own (wood
/// a little less, cloth three times), ÷ its toughness. Nothing if it isn't
/// footwear.
pub fn footwear_wear(item: &Item, ground: Ground) -> u32 {
    let Some(rule) = rules(item)
        .wear
        .filter(|rule| rule.wears == Wears::Footwear)
    else {
        return 0;
    };
    let material = crate::value::main_material(item);
    let leather = u32::from(hardness(Material::Leather));
    FOOTWEAR_WEAR * ground.percent(material) / 100 * leather * 100
        / (u32::from(rule.hardness.max(1)) * u32::from(toughness(item.quality)))
}

impl Inventory {
    /// Walking `cells` cells of `ground`: the footwear worn wears by it.
    pub fn walk_wear(&mut self, owed: &mut WearOwed, ground: Ground, cells: u32) -> Worn {
        let worn: Vec<_> = (self.worn.iter())
            .map(|item| (item.id, footwear_wear(item, ground) * cells))
            .filter(|&(_, wear)| wear > 0)
            .collect();
        (worn.into_iter()).fold(Worn::default(), |done, (id, wear)| {
            done.and(owed.wear(self, id, wear))
        })
    }
}
