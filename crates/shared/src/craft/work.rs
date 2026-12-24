//! Work pieces (owner): a few tool steps make an unstyled blank, an item that
//! is the input to the next process (a sword: most likely two). Its form keeps
//! what it will become, its material, grams, the materials' least quality and
//! every step so far (`WorkHistory`); the item's own quality is its least
//! quality so far.

use serde::{Deserialize, Serialize};

use super::WorkHistory;
use crate::armour::Construction;
use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Quality, Shape};
use crate::item_form::{Field, ItemForm, Refused};
use crate::material::Material;
use crate::stock::Stock;

/// Labour in a work piece's worth, as a share of a Common item's own: half
/// made (first guess, `item::work_def`).
pub const WORK_LABOUR_PERCENT: u64 = 50;

/// One work piece: what it becomes and what it has been through.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkForm {
    /// The kind it will be finished into.
    pub becomes: ItemKind,
    /// Its main material (a blade's metal, a shield's wood).
    pub material: Material,
    /// What it weighs.
    pub grams: u32,
    /// The least quality of the materials that went into it.
    pub materials: Quality,
    /// Every step so far.
    pub history: WorkHistory,
    /// Processes it has been through: 1 after the first.
    pub stage: u8,
    /// Armour's construction, when what it becomes asked for one: a smith's
    /// sheet, rings or scales (smithing plan PR 2). Older saves have none.
    #[serde(default)]
    pub construction: Option<Construction>,
    /// The pattern of the pattern-welded ingot it was shaped from (smithing
    /// plan PR 7), carried into what it is finished as. Older saves have
    /// none.
    #[serde(default)]
    pub pattern: Option<crate::smithing::Pattern>,
    /// The jewellery blank it is (jewellery plan PR 2): a ring blank, chain,
    /// torc blank, mount or charm. Older saves have none.
    #[serde(default)]
    pub jewel: Option<crate::jewellery::Blank>,
    /// What its finishing is rolled from (`roll_id`), as it was when it was
    /// weighed; its own id if `None`, as in older saves.
    #[serde(default)]
    pub rolls: Option<Id>,
    /// Greenware's form: the vessel and size it was thrown to. Older saves
    /// have none.
    #[serde(default)]
    pub pot: Option<crate::pottery::PotShape>,
}

impl WorkForm {
    /// "Iron Longsword Blank".
    /// "Gold Chain", "Silver Ring Blank" for jewellery's; "Greenware
    /// Stoneware Jug" for an unfired pot (`pottery`).
    pub fn name(&self) -> String {
        let (material, kind) = (self.material.name(), self.becomes.def().name);
        match self.jewel {
            Some(blank) => format!("{material} {}", blank.word()),
            None if self.is_greenware() => {
                let vessel = self.pot.and_then(|pot| pot.vessel);
                let kind = vessel.map_or(kind, |vessel| vessel.name());
                format!("Greenware {material} {kind}")
            }
            None => format!("{material} {kind} Blank"),
        }
    }

    /// The cells it takes: those of what it becomes.
    pub fn shape(&self) -> Shape {
        self.becomes.def().shape
    }
}

/// Give Item's: an Iron longsword's blank, or of the metal asked for
/// (refused for anything an ingot can't be).
pub fn dev_work_piece(material: Option<Material>) -> Result<WorkForm, Refused> {
    let material = material.unwrap_or(Material::Iron);
    if !Stock::Ingot.takes(material) {
        return Err(Refused(Field::Material));
    }
    Ok(WorkForm {
        becomes: ItemKind::Longsword,
        material,
        grams: 1500,
        materials: Quality::Common,
        history: WorkHistory::default(),
        stage: 1,
        construction: None,
        pattern: None,
        jewel: None,
        rolls: None,
        pot: None,
    })
}

/// A new work piece at `quality` (its least so far) with id `id`.
pub fn new_work_piece(form: WorkForm, quality: Quality, id: Id, made_at: Option<MadeAt>) -> Item {
    let mut item = Item::new(id, ItemKind::WorkPiece);
    item.quality = Some(quality);
    item.made_at = made_at;
    item.form = Some(ItemForm::Work(Box::new(form)));
    item
}

/// Keeps what `piece` was weighed by, so its finishing makes just that.
pub fn rolled_from(piece: &mut Item, rolls: Id) {
    if let Some(ItemForm::Work(work)) = &mut piece.form {
        work.rolls = Some(rolls);
    }
}

impl Item {
    /// Which work piece it is, if it is one.
    pub fn work(&self) -> Option<&WorkForm> {
        match &self.form {
            Some(ItemForm::Work(work)) => Some(work),
            _ => None,
        }
    }

    /// What finishing it as a work piece is rolled from (`finish_seed`):
    /// what it was weighed by, else its own id.
    pub fn rolls_from(&self) -> Id {
        self.work().and_then(|work| work.rolls).unwrap_or(self.id)
    }
}
