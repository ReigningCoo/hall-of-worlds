//! Smithing's blanks (smithing plan, "Blanks"): what the first process
//! makes from an ingot, a work piece the second finishes. Blade: ingot →
//! Forge → Swage → blade blank → Sharpen → Harden → Fit. Plate: ingot →
//! Forge → sheet → Raise → Harden → Finish → Fit. Mail: ingot → Draw →
//! rings → Weave mail (ring mail sewn onto leather at Fit). Scale and lamellar: ingot → Forge → Swage → scales →
//! Fit. Heads: ingot → Forge or Found → head blank → Sharpen → Harden, a
//! whole blunt weapon's handle fitted at Fit (PR 7). Tools and hardware
//! (PR 6, `Hardware`): ingot → Forge or Found → a bar, finished as each
//! needs. Axes, spears, polearms, maces and hammers are made as heads
//! (`part::WeaponHead`) for Woodwork to haft, never whole (`made_whole`).

use super::{ARMOURSMITHING, BLACKSMITHING, Hardware, Step, WEAPONSMITHING};
use crate::armour::Construction;
use crate::craft::{Draft, WorkForm};
use crate::item::ItemKind;
use crate::item_form::{Field, fields};
use crate::part::HeadOf;

/// One blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blank {
    /// A blade's: its length, width and profile from the draft.
    Blade,
    /// A plate's sheet.
    Sheet,
    /// A coil of rings for mail, by weight.
    Rings,
    /// Scales or lamellae, punched and dished.
    Scale,
    /// A blunt weapon's head: a part's, or a whole blunt weapon's (its
    /// handle fitted at Fit).
    Head,
    /// A bar for tools and hardware.
    Bar,
}

/// The steps a blank is made and finished by: those each process must have
/// (one of `shape` and `shape_or`, when it has another way), and those it
/// may have besides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub shape: &'static [Step],
    /// Another way to shape it (casting heads and bars), if any.
    pub shape_or: &'static [Step],
    pub finish: &'static [Step],
    pub finish_may: &'static [Step],
}

use Step::*;

impl Blank {
    pub const ALL: [Self; 6] = [
        Self::Blade,
        Self::Sheet,
        Self::Rings,
        Self::Scale,
        Self::Head,
        Self::Bar,
    ];

    /// "Blade", "Sheet", ... for names.
    pub fn word(self) -> &'static str {
        match self {
            Self::Blade => "Blade",
            Self::Sheet => "Sheet",
            Self::Rings => "Rings",
            Self::Scale => "Scales",
            Self::Head => "Head",
            Self::Bar => "Bar",
        }
    }

    /// Its steps (Claude's reading of the plan's blanks).
    pub fn route(self) -> Route {
        let route = |shape, shape_or, finish, finish_may| Route {
            shape,
            shape_or,
            finish,
            finish_may,
        };
        match self {
            Self::Blade => route(&[Forge, Swage], &[], &[Sharpen, Fit], &[Harden, Finish]),
            Self::Sheet => route(&[Forge], &[], &[Raise, Fit], &[Harden, Finish, Swage]),
            // Ring mail's rings are sewn onto leather at Fit (PR 9).
            Self::Rings => route(&[Draw], &[], &[WeaveMail], &[Finish, Fit]),
            Self::Scale => route(&[Forge, Swage], &[], &[Fit], &[Harden, Finish]),
            Self::Head => route(
                &[Forge],
                &[Found],
                &[],
                &[Swage, Sharpen, Harden, Finish, Fit],
            ),
            Self::Bar => route(
                &[Forge],
                &[Found],
                &[],
                &[Swage, Raise, Sharpen, Harden, Finish, Fit],
            ),
        }
    }

    /// The product sub-skill checked when a pattern of it is used.
    pub fn product_skill(self) -> &'static str {
        match self {
            Self::Blade | Self::Head => WEAPONSMITHING,
            Self::Sheet | Self::Rings | Self::Scale => ARMOURSMITHING,
            Self::Bar => BLACKSMITHING,
        }
    }

    /// The blank `draft` is worked from (`of`).
    pub fn for_draft(draft: &Draft) -> Option<Self> {
        Self::of(draft.kind, draft.request.construction)
    }

    /// The blank a work piece is, by what it becomes.
    pub fn of_piece(work: &WorkForm) -> Option<Self> {
        Self::of(work.becomes, work.construction)
    }

    /// The blank `kind` is worked from: a blade's, a blunt weapon's head,
    /// armour's by its `construction` (smiths make plate, laminar, splint,
    /// mirror and mail and plate from sheet, mail and ring mail from rings,
    /// scale and lamellar from scales), a part's (PR 5: heads, arrowheads and
    /// bolt heads from a head, the rest from a bar), tools and hardware's
    /// (PR 6: a bar); `None` for armour with none or not of metal, and
    /// anything else.
    pub fn of(kind: ItemKind, construction: Option<Construction>) -> Option<Self> {
        if Hardware::of(kind).is_some() {
            return Some(Self::Bar);
        }
        if kind.is_part() {
            return Some(Self::of_part(kind));
        }
        if !made_whole(kind) {
            return None;
        }
        if kind.blade_family().is_some() {
            return Some(Self::Blade);
        }
        if kind.blunt_family().is_some() {
            return Some(Self::Head);
        }
        if !fields(kind).contains(&Field::Construction) {
            return None;
        }
        Self::for_construction(construction?)
    }

    /// The blank a part is smithed from: a weapon's head, arrowheads and bolt
    /// heads from a head blank (Weaponsmithing), the rest from a bar
    /// (Blacksmithing).
    fn of_part(kind: ItemKind) -> Self {
        match kind {
            ItemKind::WeaponHead | ItemKind::Arrowheads | ItemKind::BoltHeads => Self::Head,
            _ => Self::Bar,
        }
    }

    /// The blank armour of `construction` is smithed from.
    pub fn for_construction(construction: Construction) -> Option<Self> {
        use Construction as C;
        match construction {
            C::Plate | C::Laminar | C::Splint | C::Mirror | C::MailAndPlate => Some(Self::Sheet),
            C::Mail | C::RingMail => Some(Self::Rings),
            C::Scale | C::Lamellar => Some(Self::Scale),
            C::Padded | C::Leather | C::PlatesInCloth | C::Woven => None,
        }
    }

    /// The kinds of draft it can be: for the panel.
    pub fn takes(self, kind: ItemKind) -> bool {
        if kind.is_part() {
            return Self::of_part(kind) == self;
        }
        if Hardware::of(kind).is_some() {
            return self == Self::Bar;
        }
        if !made_whole(kind) {
            return false;
        }
        match self {
            Self::Blade => kind.blade_family().is_some(),
            Self::Head => kind.blunt_family().is_some(),
            Self::Sheet | Self::Rings | Self::Scale => fields(kind).contains(&Field::Construction),
            Self::Bar => false,
        }
    }
}

/// Whether a smith makes `kind` whole (smithing plan PR 7, owner's
/// production line): everything but the weapons whose heads leave the forge
/// as parts for Woodwork's Joinery to haft (axes, spears, polearms, maces and
/// hammers: `part::HeadOf`).
pub fn made_whole(kind: ItemKind) -> bool {
    HeadOf::of(kind).is_none()
}
