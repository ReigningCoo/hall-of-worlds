//! What a hireling has to fight with (companions plan PR 12), from its gear,
//! the spells it knows and its attributes: the script that suits it (its
//! default) and why a script it lacks something for is greyed. A hireling
//! with a skill sheet (companions' home plan PR 4) is a thinker by its
//! skills; else its attributes stand for them.

use serde::{Deserialize, Serialize};

use super::Script;
use crate::grimoire::Role;
use crate::item::ItemKind;
use crate::sheet::{Attribute, Attributes};

/// What a hireling has, as far as scripts go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Kit {
    /// A bow, crossbow, sling, blowgun, spear-thrower or darts.
    pub ranged: bool,
    pub shield: bool,
    /// A knife, dagger or short sword.
    pub light_blade: bool,
    /// A larger weapon: a sword, axe, mace, hammer, flail, club, spear or polearm.
    pub heavy: bool,
    /// A spell healing a friend.
    pub heals: bool,
    /// A spell harming or weakening an enemy.
    pub harms: bool,
    /// A spell warding or blessing a friend (hireling jobs: Warder).
    #[serde(default)]
    pub wards: bool,
    /// Its Magic is above its Combat (`with_skills`); without a sheet, its
    /// Intellect above its Strength.
    pub thinker: bool,
}

/// What a script needs that a hireling lacks: the reason it is greyed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lack {
    RangedWeapon,
    HealingSpell,
    HarmfulSpell,
    LightBlade,
    WardingSpell,
}

impl Lack {
    /// Its words, as the Companions panel greys a script with them.
    pub fn words(self) -> &'static str {
        match self {
            Self::RangedWeapon => "no ranged weapon",
            Self::HealingSpell => "no healing spell",
            Self::HarmfulSpell => "no harmful spell",
            Self::LightBlade => "no light blade",
            Self::WardingSpell => "no warding spell",
        }
    }
}

const RANGED: [ItemKind; 6] = [
    ItemKind::Bow,
    ItemKind::Crossbow,
    ItemKind::Sling,
    ItemKind::Blowgun,
    ItemKind::SpearThrower,
    ItemKind::ThrowingDart,
];
const LIGHT: [ItemKind; 3] = [ItemKind::Knife, ItemKind::Dagger, ItemKind::ShortSword];
const HEAVY: [ItemKind; 9] = [
    ItemKind::Polearm,
    ItemKind::Hammer,
    ItemKind::Axe,
    ItemKind::Flail,
    ItemKind::Longsword,
    ItemKind::Mace,
    ItemKind::Club,
    ItemKind::Spear,
    ItemKind::Sword,
];

impl Kit {
    /// The kit of one with `attributes`, carrying `gear` and knowing spells
    /// with `roles`.
    pub fn of(
        attributes: &Attributes,
        gear: impl IntoIterator<Item = ItemKind>,
        roles: impl IntoIterator<Item = Role>,
    ) -> Self {
        let mut kit = Self {
            thinker: attributes.get(Attribute::Intellect) > attributes.get(Attribute::Strength),
            ..Self::default()
        };
        for kind in gear {
            kit.ranged |= RANGED.contains(&kind);
            kit.shield |= kind == ItemKind::Shield;
            kit.light_blade |= LIGHT.contains(&kind);
            kit.heavy |= HEAVY.contains(&kind);
        }
        for role in roles {
            kit.heals |= role == Role::HealFriend;
            kit.harms |= matches!(role, Role::Harm | Role::Weaken);
            kit.wards |= matches!(role, Role::Ward | Role::Bless);
        }
        kit
    }

    /// The same kit with its gear now `gear` (companions plan PR 13: gear
    /// given or taken back), its spells and attributes as they were.
    pub fn with_gear(self, gear: impl IntoIterator<Item = ItemKind>) -> Self {
        let mut kit = Self {
            ranged: false,
            shield: false,
            light_blade: false,
            heavy: false,
            ..self
        };
        for kind in gear {
            kit.ranged |= RANGED.contains(&kind);
            kit.shield |= kind == ItemKind::Shield;
            kit.light_blade |= LIGHT.contains(&kind);
            kit.heavy |= HEAVY.contains(&kind);
        }
        kit
    }

    /// The same kit judged by a skill sheet: a thinker when its Magic's
    /// value is above its Combat's (companions' home plan PR 4).
    pub fn with_skills(self, skills: &crate::skill::Skills) -> Self {
        let value = |path| crate::skill::SkillId::find(path).map_or(0, |id| skills.value(id));
        Self {
            thinker: value("magic") > value("combat"),
            ..self
        }
    }

    /// The same kit with its spells now those of `roles` (companions' home
    /// plan PR 5: what its own spellbook lets it cast), its gear and
    /// thinking as they were.
    pub fn with_spells(self, roles: impl IntoIterator<Item = Role>) -> Self {
        let mut kit = Self {
            heals: false,
            harms: false,
            wards: false,
            ..self
        };
        for role in roles {
            kit.heals |= role == Role::HealFriend;
            kit.harms |= matches!(role, Role::Harm | Role::Weaken);
            kit.wards |= matches!(role, Role::Ward | Role::Bless);
        }
        kit
    }

    /// The script that suits it, first that fits of: healing spells Healer,
    /// harmful spells Caster (over a ranged weapon only when its Intellect
    /// is above its Strength), warding spells Warder (only with Intellect
    /// above Strength and no weapon to shoot), a ranged weapon Archer, a shield Guardian, a
    /// light blade Skirmisher, a heavy weapon Berserker; else Guardian.
    pub fn suits(&self) -> Script {
        if self.heals {
            Script::Healer
        } else if self.harms && (self.thinker || !self.ranged) {
            Script::Caster
        } else if self.wards && self.thinker && !self.ranged {
            Script::Warder
        } else if self.ranged {
            Script::Archer
        } else if self.shield {
            Script::Guardian
        } else if self.light_blade {
            Script::Skirmisher
        } else if self.heavy {
            Script::Berserker
        } else {
            Script::Guardian
        }
    }

    /// What it lacks for `script`, if anything: Archer a ranged weapon,
    /// Healer a healing spell, Caster a harmful one, Warder a warding one,
    /// Skirmisher a light blade; Guardian and Berserker fight with whatever
    /// they have.
    pub fn lacks(&self, script: Script) -> Option<Lack> {
        match script {
            Script::Archer => (!self.ranged).then_some(Lack::RangedWeapon),
            Script::Healer => (!self.heals).then_some(Lack::HealingSpell),
            Script::Caster => (!self.harms).then_some(Lack::HarmfulSpell),
            Script::Skirmisher => (!self.light_blade).then_some(Lack::LightBlade),
            Script::Warder => (!self.wards).then_some(Lack::WardingSpell),
            Script::Guardian | Script::Berserker => None,
        }
    }

    /// The script it fights by: `chosen` if it has what that needs, else the
    /// one that suits it.
    pub fn script_now(&self, chosen: Option<Script>) -> Script {
        chosen
            .filter(|&script| self.lacks(script).is_none())
            .unwrap_or_else(|| self.suits())
    }
}
