//! The player's group as the server last told it (`ServerMessage::Group`):
//! `group` keeps it, chat finds members by name in it, and the members shown
//! down the left (groups plan PR 3) and the minimap's dots draw from it. Called `OwnGroup` as
//! `Group` here is Settings' groups of keys.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::bonus::Effect;
use shared::group::Member;
use shared::id::Id;
use shared::spot::Spot;

use super::ToldVitals;

#[derive(Resource, Clone, Debug, Default)]
pub struct OwnGroup {
    /// The player's own character, from `Welcome`.
    pub me: Option<Id>,
    /// The leader, while in a group (`None` when not in one).
    pub leader: Option<Id>,
    /// Every member, the player too, in the server's order.
    pub members: Vec<Member>,
    /// Invites waiting for an answer: who, by name.
    pub invited: Vec<(Id, String)>,
    /// The server's limit, invites and hirelings counted (`HOW_GROUP_SIZE`); 0 until told.
    pub size: u8,
    /// Other members' Health and Mana, as last told.
    pub vitals: HashMap<Id, ToldVitals>,
    /// Other members' effects, as last told.
    pub effects: HashMap<Id, Vec<Effect>>,
    /// Where other members are on the player's own level or world map, in
    /// the map's measure (`GroupNews::Where`): the minimap's dots.
    pub places: HashMap<Id, Spot>,
    /// The companions shown down the left (`CompanionNews::Shown`): the
    /// player's own and their group mates', in owner order; kept when the
    /// group ends (their Health and Mana in `vitals` too).
    pub companions: Vec<shared::companion::ShownCompanion>,
}

impl OwnGroup {
    pub fn in_group(&self) -> bool {
        self.leader.is_some()
    }

    /// Whether the player may invite, remove, promote and cancel: they lead
    /// their group, or are in none (inviting starts one).
    pub fn leads(&self) -> bool {
        self.leader.is_none() || self.leader == self.me
    }

    /// The places taken, against `size`: members, their hirelings and
    /// invites.
    pub fn count(&self) -> usize {
        let hirelings = self.members.iter().map(|one| usize::from(one.hirelings));
        self.members.len() + self.invited.len() + hirelings.sum::<usize>()
    }

    /// No one more can be invited (not known until told).
    pub fn full(&self) -> bool {
        self.size > 0 && self.count() >= usize::from(self.size)
    }

    /// Whether `id` is a member or invited.
    pub fn has(&self, id: Id) -> bool {
        self.members.iter().any(|member| member.id == id)
            || self.invited.iter().any(|(one, _)| *one == id)
    }

    /// Whether `id` is on the player's side: a member of their group, or a
    /// companion of theirs or of a mate's.
    pub fn is_ours(&self, id: Id) -> bool {
        self.members.iter().any(|member| member.id == id)
            || self.companions.iter().any(|shown| shown.look.id == id)
    }

    /// A member by name as typed (`shared::name::key`).
    pub fn member_named(&self, name: &str) -> Option<&Member> {
        let key = shared::name::key(name);
        (self.members.iter()).find(|member| shared::name::key(&member.name) == key)
    }

    /// Someone invited, by name as typed.
    pub fn invited_named(&self, name: &str) -> Option<Id> {
        let key = shared::name::key(name);
        (self.invited.iter())
            .find(|(_, one)| shared::name::key(one) == key)
            .map(|(id, _)| *id)
    }

    /// Not in a group any more: all but who the player is forgotten.
    pub fn end(&mut self) {
        let companions = std::mem::take(&mut self.companions);
        let mut vitals = std::mem::take(&mut self.vitals);
        vitals.retain(|id, _| companions.iter().any(|shown| shown.look.id == *id));
        *self = Self {
            me: self.me,
            vitals,
            companions,
            ..default()
        };
    }
}

/// Opens (or raises) the Group panel: chat's `/group`.
#[derive(Message, Clone, Copy, Debug)]
pub struct OpenGroupPanel;

#[cfg(test)]
pub(crate) mod tests;
