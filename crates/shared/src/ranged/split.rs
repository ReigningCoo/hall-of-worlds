//! How a shot harms (ranged weapons plan PR 4): what share of it cuts, stabs
//! or strikes blunt (`combat::Split`), by an arrow's or bolt's head, the
//! ammunition, or the thing thrown; and how much each head harms against its
//! energy. First guesses after the research's heads.

use super::{Ammo, AmmoForm, Design, Family, Head, Launcher};
use crate::combat::Split;

/// What a fire arrow or bolt adds besides its blow, in thousandths of Health
/// (owner: a little, until there is more to burn).
pub const FIRE_HARM: u64 = 500;

impl Head {
    /// Its share of cut, stab and blunt: a bodkin a point, a broadhead blades
    /// most, blunts a knob.
    pub const fn split(self) -> Split {
        match self {
            Self::Bodkin => Split::new(0, 900, 100),
            Self::Broadhead => Split::new(600, 400, 0),
            Self::Barbed | Self::Trilobate => Split::new(500, 500, 0),
            Self::Blunt => Split::BLUNT,
            Self::Fire => Split::new(0, 700, 300),
            Self::Whistling | Self::FluFlu => Split::new(0, 600, 400),
        }
    }

    /// How much of its energy it turns to harm, per mille: wide blades most,
    /// blunt, burning and whistling heads least.
    pub const fn harm(self) -> u64 {
        match self {
            Self::Broadhead | Self::Barbed => 1100,
            Self::Trilobate => 1050,
            Self::Bodkin => 1000,
            Self::Whistling => 800,
            Self::Blunt | Self::FluFlu => 700,
            Self::Fire => 600,
        }
    }
}

impl AmmoForm {
    /// Its share of cut, stab and blunt: by its head, a dart's point, or a
    /// ball's weight.
    pub fn split(&self) -> Split {
        if let Some(head) = self.make.head {
            return head.split();
        }
        match self.make.ammo {
            Ammo::BlowgunDart => Split::new(0, 1000, 0),
            Ammo::SpearThrowerDart | Ammo::Arrow | Ammo::Bolt => Split::new(0, 900, 100),
            Ammo::SlingStone | Ammo::ClayShot | Ammo::LeadBullet | Ammo::ClayPellet => Split::BLUNT,
        }
    }

    /// How much of its energy it turns to harm, per mille: its head's, its
    /// damage's (`harm_percent`).
    pub fn harm_per_mille(&self) -> u64 {
        let head = self.make.head.map_or(1000, Head::harm);
        head * u64::from(self.harm_percent()) / 100
    }

    /// Whether it burns (a fire head).
    pub fn burns(&self) -> bool {
        self.make.head == Some(Head::Fire)
    }
}

impl Launcher<'_> {
    /// The split of what is thrown itself: a blade's own, a dart's point, a
    /// chakram's edge, a club's weight (a blunt weapon's own); nets and lassos blunt, though they harm
    /// nobody (`loose`).
    pub fn thrown_split(&self) -> Option<Split> {
        let form = match self {
            Self::Blade(blade) => return Some(Split::of(blade)),
            Self::Blunt(blunt) => return Some(Split::of_blunt(blunt)),
            Self::Ranged(form) => form,
        };
        Some(match (form.family(), form.design) {
            (Family::Dart, Design::Chakram | Design::ThrowingIron) => Split::new(800, 200, 0),
            (Family::Dart, Design::ThrowingStar | Design::Shuriken) => Split::new(500, 500, 0),
            (Family::Dart, _) => Split::new(0, 900, 100),
            _ => Split::BLUNT,
        })
    }
}
