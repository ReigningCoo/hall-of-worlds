//! What a trap going off does to one creature (traps plan PR 4), by the
//! shared rules (`Device::sprung`, `shared::trap`'s harm, bleeding, slowing,
//! holds and poison): worked out here, laid on by `connections` for a player
//! and `entities` for a mob. Its harm meets the armour where it lands: the
//! feet for what is stepped in, the hands for a door's or chest's needle, the
//! head for a deadfall. A spiked pit's spikes harm again after the fall; a
//! deadfall knocks down for `KNOCKDOWN_MS`; a gas trap's spores are breathed
//! (`shared::trap::breathe`) unless the mouth is covered (PR 8).

use shared::bonus::Effect;
use shared::combat::{Bleed, DamageType, Struck};
use shared::creature::Location;
use shared::fungus::{Eater, FungusDef, Guarded};
use shared::hit_location::PartKind;
use shared::id::Id;
use shared::item::Item;
use shared::protection::{guards_at, through};
use shared::ranged::Tangle;
use shared::rng::Seed;
use shared::sheet::Attributes;
use shared::trap::{
    Device, Dodge, HOLD_STEP_MS, KNOCKDOWN_MS, Mount, SetTrap, TrapHarm, TrapPiece,
    bleed_per_mille, breathe, harm_of, held, roll, slowed, trap_bleed,
};
use shared::vitals::Points;

use super::TrapNow;

/// What a creature brings against a trap.
#[derive(Clone, Debug)]
pub(crate) struct TrapBody {
    pub(crate) id: Id,
    pub(crate) attributes: Attributes,
    /// Athletics › Dodging and Survival › Observation, as percentages.
    pub(crate) dodging: u32,
    pub(crate) observation: u32,
    /// What it wears, for its armour.
    pub(crate) worn: Vec<Item>,
    /// Athletics › Climbing, as a percentage, for climbing out of a pit.
    pub(crate) climbing: u32,
    /// Whether its hands and mouth are covered, against spores.
    pub(crate) guarded: Guarded,
    /// Its most Health, for a deadly poison's drain.
    pub(crate) eater: Eater,
}

/// What a trap does to one creature.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TrapHit {
    /// Harm after armour, before the difficulty (a player's).
    pub(crate) harm: Points,
    /// Where its blow struck and its type, if it harmed: a cut or stab
    /// leaves blood.
    pub(crate) struck: Option<Struck>,
    pub(crate) bleed: Option<Bleed>,
    /// Lasting effects: slowing, and the poison of a coating (`poisoned`).
    pub(crate) effects: Vec<Effect>,
    pub(crate) poisoned: bool,
    /// The first second of being held (`HOLD_STEP_MS`), or a deadfall's
    /// knockdown.
    pub(crate) hold: Option<Effect>,
    /// The spores breathed in, and what they bring on (a gas trap's).
    pub(crate) spores: Option<(&'static FungusDef, Vec<Effect>)>,
}

impl TrapHit {
    /// Whether it does anything at all.
    pub(crate) fn is_nothing(&self) -> bool {
        *self == Self::default()
    }
}

/// What `trap` going off at `now` does to `body`.
pub(crate) fn hit_of(trap: &SetTrap, body: &TrapBody, now: TrapNow) -> TrapHit {
    let TrapPiece::Device(device) = trap.piece else {
        return TrapHit::default();
    };
    let sprung = device.sprung();
    let mut hit = TrapHit::default();
    let quality = trap.quality;
    if let Some(harm) = sprung.harm {
        let rolled = harm_of(harm, quality, roll(trap.id, body.id, now.ms, "harm"));
        (hit.harm, hit.struck) = match harm.kind {
            TrapHarm::Damage(damage) => {
                let struck = Struck {
                    part: part_of(trap),
                    side: None,
                    damage,
                };
                (armoured(trap, body, damage, rolled, now), Some(struck))
            }
            TrapHarm::Fire => (rolled, None),
        };
    }
    if let Some(spikes) = sprung.spikes {
        let rolled = harm_of(spikes, quality, roll(trap.id, body.id, now.ms, "spikes"));
        if let TrapHarm::Damage(damage) = spikes.kind {
            hit.harm = Points(hit.harm.milli() + armoured(trap, body, damage, rolled, now).milli());
            hit.struck = Some(Struck {
                part: part_of(trap),
                side: None,
                damage,
            });
        }
    }
    let dodge = Dodge {
        dodging: body.dodging,
        observation: body.observation,
        agility: body.attributes.agility,
    };
    let bleeds = sprung.bleeds && hit.harm > Points::ZERO;
    let chance = bleed_per_mille(dodge, body.attributes.toughness);
    if bleeds && roll(trap.id, body.id, now.ms, "bleed") < chance {
        hit.bleed = trap_bleed(hit.harm, now.tick);
    }
    if let Some((percent, ms)) = sprung.slows {
        hit.effects.push(slowed(percent, ms, now.tick));
    }
    let poison = trap.poison(hit.harm, now.tick);
    hit.poisoned = !poison.is_empty();
    hit.effects.extend(poison);
    hit.hold = sprung.holds.map(|tangle| match tangle {
        Tangle::Tripped => held(tangle, KNOCKDOWN_MS, now.tick),
        _ => held(tangle, HOLD_STEP_MS, now.tick),
    });
    if sprung.cloud {
        hit.spores = breathe(trap, body.guarded, now.tick, body.eater);
    }
    hit
}

/// What is left of `harm` of type `damage` past `body`'s armour where the
/// trap catches it.
fn armoured(
    trap: &SetTrap,
    body: &TrapBody,
    damage: DamageType,
    harm: Points,
    now: TrapNow,
) -> Points {
    let location = match part_of(trap) {
        PartKind::Hand => Location::Hands,
        PartKind::Head => Location::Head,
        _ => Location::Feet,
    };
    let guards = guards_at(&body.worn, location, &body.attributes);
    let seed = u64::from(roll(trap.id, body.id, now.ms, "armour"));
    let mut rng = Seed::new(seed).rng();
    let left = through(&guards, damage, u64::from(harm.milli()), &mut rng);
    Points(u32::try_from(left).unwrap_or(u32::MAX))
}

/// Where a trap catches someone: the head for a deadfall, the foot for what
/// is stepped in or a line, the hand for a door's or chest's.
fn part_of(trap: &SetTrap) -> PartKind {
    if trap.piece == TrapPiece::Device(Device::Deadfall) {
        return PartKind::Head;
    }
    match trap.at.mount() {
        Mount::Ground | Mount::Wall => PartKind::Foot,
        Mount::Door | Mount::Chest => PartKind::Hand,
    }
}
