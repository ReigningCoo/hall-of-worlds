//! What an effect step does where it lands, outcome by outcome
//! (`spell::outcomes`, Void read and mixtures made): Heal restores
//! (`heal.rs`); fire, cold, steam and harm take Health (`harm.rs`); Water
//! wets and ice chills (`conditions.rs`); and what they do to the cells
//! themselves (`place.rs`). PR 12: Air knocks (`knock.rs`); Earth, Poison,
//! Curse, Illusion and Warding lie on creatures for a while (`lasting.rs`)
//! or, reversed, take those away (`ending.rs`). PR 13: Identify and Conceal
//! (`identify.rs`), Mana given and drained (`mana.rs`), Light on a spot
//! (`place.rs`); Teleport, Light, Haste, Calm, Blessing and Levitate lie on
//! creatures as the lasting ones do. Void alone dispels (`ending.rs`).

use shared::creature::Size;
use shared::facing::Heading;
use shared::skill::SkillId;
use shared::spell::{Acts, Effect, EffectStep, Mixture, Outcome, Part, acts, outcomes};
use shared::spot::Spot;

use super::super::Client;
use super::at_item::identify_item;
use super::caster::Caster;
use super::conditions::{chill_targets, wet_targets};
use super::creatures::Present;
use super::ending::{dispel_on_targets, end_on_targets};
use super::harm::harm_targets;
use super::heal::{heal_amount, heal_targets};
use super::identify::{identify_cells, identify_targets};
use super::knock::knock_targets;
use super::lasting::lay_lasting;
use super::mana::mana_targets;
use super::place::act_on_cells;
use crate::ServerWorld;
use crate::storage::SiteId;

/// Where an effect step lands: who is about, the level, the caster's own
/// level index there, the tick, and the way away from where the where came
/// from for each target, in order (Air's).
pub(super) struct Landing<'a> {
    pub present: &'a Present,
    /// `None` off levels, where only the caster is present.
    pub place: Option<(SiteId, u32)>,
    pub index: u32,
    pub tick: u64,
    /// What the spell cost.
    pub cost: shared::vitals::Points,
    /// How much more Mana, in thousandths, the spell may give or give back:
    /// what it cost, less what it already has in this step or one before.
    pub mana_left: u32,
    pub away: Vec<Heading>,
    /// What each target would be pulled towards (`step::pull_ends`).
    pub pull: Vec<Option<(Spot, Option<Size>)>>,
    /// The item it was cast at (`at_item.rs`): Identify and Conceal land on
    /// it alone.
    pub item: Option<shared::id::Id>,
    /// Set for a breath rather than a spell (`breath.rs`).
    pub breath: Option<BreathOn>,
}

/// What makes a breath's harm its own.
pub(super) struct BreathOn {
    /// The share of the effects' harm it does, in percent.
    pub percent: u32,
    /// How much of it gets past the shield of each one present, per mille.
    pub past: Vec<u64>,
}

impl Landing<'_> {
    /// What gets past the shield of the one at `index` in `present`, per
    /// mille: all of a spell.
    pub fn past_shield(&self, index: usize) -> u64 {
        let past = self.breath.as_ref().and_then(|on| on.past.get(index));
        past.copied().unwrap_or(1000)
    }
}

/// Lands `step` on `targets` (by their place in `present`) and on `cells`.
/// The effects' skills to practise: those of every outcome that changed
/// something (Void's too, for a reversed one).
pub(super) fn land(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    at: &mut Landing,
    step: &EffectStep,
    (targets, cells): (&[usize], &[(i64, i64)]),
) -> Vec<SkillId> {
    let mut practised = Vec::new();
    for (outcome, count) in outcomes(step) {
        let does = acts(outcome);
        let mut did = false;
        if outcome == Outcome::Part(Part::plain(Effect::Heal)) {
            let amount = heal_amount(caster, count);
            let place = (at.present, at.place);
            did |= heal_targets(clients, caster, world, place, targets, amount);
        }
        if does.harms {
            did |= harm_targets(clients, caster, world, at, targets, (outcome, count));
        }
        if does.wets {
            did |= wet_targets(clients, at, targets, count);
        }
        if does.chills {
            did |= chill_targets(clients, caster, world, at, targets, count);
        }
        if let Some(knock) = does.knocks {
            did |= knock_targets(clients, caster, world, at, targets, (knock, count));
        }
        if let Some(part) = does.lasts {
            did |= lay_lasting(clients, caster, world, at, targets, (part, count));
        }
        if let Some(ends) = does.ends {
            did |= end_on_targets(clients, world, at, targets, ends);
        }
        if does.dispels {
            did |= dispel_on_targets(clients, world, at, targets, count);
        }
        if (does.identifies || does.conceals)
            && let Some(item) = at.item
        {
            did |= identify_item(clients, caster, world, item, does.identifies);
        } else if does.identifies || does.conceals {
            did |= identify_targets(clients, at, targets, does.identifies);
        }
        if does.identifies && at.item.is_none() {
            did |= identify_cells(clients, caster, world, cells);
        }
        if does.gives_mana || does.drains_mana {
            did |= mana_targets(
                clients,
                caster,
                world,
                at,
                targets,
                (does.gives_mana, count),
            );
        }
        // Light lights the spots it lands on only when it reached nobody.
        // Cast at an item, Identify finds nothing round the caster.
        let does = Acts {
            glows: does.glows && targets.is_empty(),
            identifies: does.identifies && at.item.is_none(),
            ..does
        };
        if does.on_place() {
            did |= act_on_cells(clients, caster, world, at, cells, (does, count));
        }
        if did {
            practised.extend(skills_of(outcome));
        }
    }
    practised.sort_unstable();
    practised.dedup();
    practised
}

/// The skills an outcome practises: its effect's, and Void's when reversed;
/// steam Fire's and Water's, fog Water's and Air's.
fn skills_of(outcome: Outcome) -> Vec<SkillId> {
    match outcome {
        Outcome::Part(part) if part.reversed => vec![part.effect.skill(), Effect::Void.skill()],
        Outcome::Part(part) => vec![part.effect.skill()],
        Outcome::Mixture(Mixture::Steam) => vec![Effect::Fire.skill(), Effect::Water.skill()],
        Outcome::Mixture(Mixture::Fog) => vec![Effect::Water.skill(), Effect::Air.skill()],
    }
}
