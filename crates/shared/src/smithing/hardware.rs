//! Tools and hardware a smith makes (smithing plan PR 6): plain items with
//! no form of their own (kitchen tools, lanterns, keys, the smith's and the
//! woodworker's tools), each worked from a Bar blank (Blacksmithing) of one
//! of the metals it can be made of, and finished by the steps it needs.
//! Knives and axes are blades (`Blank::Blade`), and axe heads parts, so they
//! are not here. Which metals and steps are Claude's first guesses.

use super::{SmithRefused, Step};
use crate::id::Id;
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;
use crate::material::Material;

/// One tool or piece of hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hardware {
    pub kind: ItemKind,
    /// The metals it can be made of; its ingot must be one.
    pub metals: &'static [Material],
    /// The finishing steps it must have, besides the Bar's.
    pub finish: &'static [Step],
    /// At least one of these too, if any (raised from a sheet, or a cast
    /// piece filed smooth).
    pub one_of: &'static [Step],
}

const fn hardware(
    kind: ItemKind,
    metals: &'static [Material],
    finish: &'static [Step],
) -> Hardware {
    Hardware {
        kind,
        metals,
        finish,
        one_of: &[],
    }
}

/// Raised from a forged sheet, or cast and filed: pots and pans.
const fn raised_or_cast(kind: ItemKind, metals: &'static [Material]) -> Hardware {
    Hardware {
        kind,
        metals,
        finish: &[],
        one_of: &[Step::Raise, Step::Finish],
    }
}

use ItemKind as K;
use Material::{Brass, Bronze, Copper, Iron, Steel, Tin};
use Step::{Finish, Fit, Harden, Raise, Sharpen, Swage};

const IRON_OR_STEEL: &[Material] = &[Iron, Steel];

/// Everything Smithing makes from a Bar besides parts, in the order the
/// Patterns tab lists them.
pub const HARDWARE: [Hardware; 20] = [
    // Kitchen tools.
    raised_or_cast(K::Pan, &[Iron, Steel, Copper, Brass]),
    raised_or_cast(K::Cauldron, &[Iron, Bronze, Copper, Brass]),
    // Cast, filed and its plug fitted.
    hardware(K::Tap, &[Brass, Bronze, Copper], &[Finish, Fit]),
    // A raised fount and frame; its horn or glass panes come with Glass and
    // Leatherwork, so for now it is all metal.
    hardware(K::Lantern, &[Iron, Tin, Copper, Brass], &[Raise, Fit]),
    // Filed to a carried key's lock (`SmithWork::Finish`'s `copy`).
    hardware(K::Key, &[Iron, Steel, Brass, Bronze], &[Finish]),
    // The smith's own tools (the Slack Tub is wooden, the Grindstone stone,
    // the Crucible and Moulds clay and stone: not smithed).
    hardware(K::Anvil, IRON_OR_STEEL, &[Finish]),
    hardware(K::SmallAnvil, IRON_OR_STEEL, &[Finish]),
    hardware(K::Tongs, IRON_OR_STEEL, &[Fit]),
    hardware(K::SwageBlock, &[Iron], &[Finish]),
    hardware(K::Stakes, IRON_OR_STEEL, &[Finish]),
    // Hardened steel: punched, then quenched.
    hardware(K::DrawPlate, &[Steel], &[Swage, Harden]),
    hardware(K::MailPliers, IRON_OR_STEEL, &[Fit]),
    // Teeth cut with a chisel, then quenched.
    hardware(K::Files, &[Steel], &[Swage, Harden]),
    hardware(K::Vise, IRON_OR_STEEL, &[Fit]),
    // The woodworker's tools.
    hardware(K::Saw, &[Steel], &[Sharpen]),
    hardware(K::Froe, IRON_OR_STEEL, &[Sharpen]),
    hardware(K::Drawknife, IRON_OR_STEEL, &[Sharpen, Fit]),
    hardware(K::Chisel, IRON_OR_STEEL, &[Sharpen]),
    // Alchemy's iron or bronze mortar and its pestle.
    hardware(K::MortarAndPestle, &[Iron, Bronze, Brass], &[Finish]),
    // Traps (traps plan PR 10): each piece's own steps (`trap_finish`).
    hardware(K::Trap, IRON_OR_STEEL, &[]),
];

impl Hardware {
    /// The tool or hardware of that kind, if Smithing makes it.
    pub fn of(kind: ItemKind) -> Option<&'static Hardware> {
        HARDWARE.iter().find(|hardware| hardware.kind == kind)
    }

    /// Whether it can be made of `metal`.
    pub fn takes_metal(&self, metal: Material) -> bool {
        self.metals.contains(&metal)
    }

    /// Whether a finishing row has every step it needs.
    pub fn check_finishing(&self, steps: &[Step]) -> Result<(), SmithRefused> {
        if let Some(&missing) = self.finish.iter().find(|step| !steps.contains(step)) {
            return Err(SmithRefused::MissingStep(missing));
        }
        match self.one_of.iter().any(|step| steps.contains(step)) {
            true => Ok(()),
            false if self.one_of.is_empty() => Ok(()),
            false => Err(SmithRefused::MissingStep(self.one_of[0])),
        }
    }
}

/// Whether `kind` (a tool or hardware, else anything) may be of `metal`.
pub fn check_metal(kind: ItemKind, metal: Material) -> Result<(), SmithRefused> {
    match Hardware::of(kind) {
        Some(hardware) if !hardware.takes_metal(metal) => Err(SmithRefused::WrongMetal),
        _ => Ok(()),
    }
}

/// The lock a carried key opens, if it is a key with one.
pub fn key_lock(item: &Item) -> Option<Id> {
    match item.kind {
        ItemKind::Key => item.form.as_ref()?.lock(),
        _ => None,
    }
}

/// A newly made key filed to `lock`: it opens what the copied key opens,
/// remembering nothing yet.
pub fn filed_to(key: &mut Item, lock: Id) {
    key.form = Some(ItemForm::key(lock));
}
