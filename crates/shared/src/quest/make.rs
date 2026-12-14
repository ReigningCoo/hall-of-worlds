//! A plan made into a quest: its reward, what it does to alignment, and its
//! story told.

use super::givers::household;
use super::plan::Plan;
use super::reward::reward;
use super::telling::{Tale, tell_plan};
use super::{Quest, QuestId, QuestKind, QuestWorld, Requirement};
use crate::alignment::Deed;
use crate::poi::Poi;
use crate::rng::{Rng, Seed};
use crate::story::{Goal, Part, RewardPart, Story};

/// Everything about a quest but its plan.
pub(super) struct Making<'a> {
    pub id: QuestId,
    pub kind: QuestKind,
    pub building: u16,
    pub member: u32,
    pub requirements: Vec<Requirement>,
    /// Its place in its chain (0 first).
    pub chain: u8,
    /// How many quests its chain has (1 alone).
    pub parts: u8,
    pub earlier: Option<&'a Story>,
    pub dark: bool,
    pub continues: bool,
    pub text_seed: Seed,
    /// Paid on top of its coins, which the story then names (the artifact
    /// line's end).
    pub prize: Option<RewardPart>,
    /// Its coins, in copper, in place of the usual reckoning (a camp's
    /// bounty, pooled by the towns offering it).
    pub pay: Option<u64>,
}

pub(super) fn make(
    world: &QuestWorld,
    town: &Poi,
    plan: &Plan,
    making: Making,
    rng: &mut Rng,
) -> Quest {
    let daily = making.kind == QuestKind::Daily;
    let (mut reward, mut higher) = reward(world.pois, town, plan, making.chain, daily, rng);
    if let Some(pay) = making.pay {
        (reward, higher) = (vec![RewardPart::Coins(pay)], false);
    }
    if let Some(prize) = making.prize {
        reward.push(prize);
        higher = true;
    }
    let tale = Tale {
        household: household(town, making.building),
        member: making.member,
        text_seed: making.text_seed,
        reward: reward.clone(),
        higher,
        earlier: making.earlier,
        dark: making.dark,
        continues: making.continues,
        daily,
    };
    let mut telling = tell_plan(world, town, plan, tale);
    // The herb a gathering step asks for is named, as an item.
    telling.story.facts.herb = (plan.steps.iter())
        .find_map(|step| step.herb.as_ref())
        .map(|ask| ask.herb.clone());
    telling.story.part = (making.parts > 1).then_some(Part {
        number: making.chain + 1,
        of: Some(making.parts),
    });
    Quest {
        id: making.id,
        kind: making.kind,
        building: making.building,
        member: making.member,
        requirements: making.requirements,
        steps: plan.steps.clone(),
        reward,
        deeds: deeds(plan, making.dark),
        story: telling.story,
        ending: telling.ending,
        dungeon: plan.dungeon,
    }
}

/// What finishing it does to alignment: rescuing someone, seeing a pet home,
/// or helping; a dark quest's work weighs against them instead.
fn deeds(plan: &Plan, dark: bool) -> Vec<Deed> {
    if dark {
        return vec![Deed::DarkQuest];
    }
    let escort = plan.steps.iter().any(|step| step.goal == Goal::Escort);
    vec![match (escort, plan.pet.is_some()) {
        (true, true) => Deed::Escorted,
        (true, false) => Deed::Rescued,
        _ => Deed::Helped,
    }]
}
