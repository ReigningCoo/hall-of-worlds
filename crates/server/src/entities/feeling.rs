//! A mob's speed and how it feels about someone.

use shared::creature::CreatureKind;
use shared::protocol::CharacterId;
use shared::sheet::Feeling;

use super::Mob;

impl Mob {
    /// How fast it acts: energy a tick.
    pub(super) fn speed(&self) -> u32 {
        self.speed
    }

    /// How it feels about a creature of this kind, played by this character, with
    /// what it remembers of them: its standing starts from how its kind, or
    /// its band where that sets a temper (bandits), feels about the kind.
    /// A companion starts out feeling nothing about players (`companion`).
    pub(super) fn feeling(&self, kind: CreatureKind, character: Option<&CharacterId>) -> Feeling {
        // A dark gate's guard is against every player, whatever its kind.
        if self.is_guard() {
            return self.feeling_from(character, Feeling::Unfriendly);
        }
        let start = (self.companion_start())
            .unwrap_or_else(|| self.kind.band_feeling_about(self.band, kind));
        self.feeling_from(character, start)
    }

    /// How it takes to strangers: its band's own temper (bandits: Hostile),
    /// else its kind's.
    pub(crate) fn temper(&self) -> shared::creature::Temper {
        match self.is_guard() {
            true => shared::creature::Temper::Hostile,
            false => self.member().temper(),
        }
    }

    /// How it feels about someone it starts out feeling `start` about, with
    /// what it remembers of them (players by their character; other mobs by
    /// their own id, `foes.rs`).
    pub(super) fn feeling_from(&self, who: Option<&CharacterId>, start: Feeling) -> Feeling {
        if self.peaceful() {
            // The inn's patrons are strangers minding their own drink, shown
            // blue, as is a gate's guard leaving; its staff, Garrick and anyone escorted are friends, green.
            let patron = self.inn.is_some_and(|role| role.is_patron());
            return if patron || self.is_leaving() {
                Feeling::Neutral
            } else {
                Feeling::Friendly
            };
        }
        // Its side is a companion's friends, whatever happened (`companion`).
        if let Some(friend) = self.companion_friend(who) {
            return friend;
        }
        let feeling = who.map_or(start, |who| self.memory.standing(who, start));
        // A Calm leaves it unfriendly to nobody (magic plan PR 13).
        match feeling {
            Feeling::Unfriendly if self.spells.has(shared::spell::CALMED) => Feeling::Neutral,
            feeling => feeling,
        }
    }

    /// Whether Fear lies on it: it keeps far from whoever it flees.
    pub(super) fn frightened(&self) -> bool {
        self.spells.has(shared::spell::FRIGHTENED)
    }

    /// Whether a Calm lies on it: it stops fleeing and lets anyone come
    /// close (`timid.rs`), until harmed (`uncalm`).
    pub(super) fn calmed(&self) -> bool {
        self.spells.has(shared::spell::CALMED)
    }

    /// Any harm, poison and bleeding too, takes a Calm off it (owner,
    /// 2026-12-17), so a creature is healed or cured before it is calmed
    /// and tamed.
    pub(super) fn uncalm(&mut self, tick: u64) {
        let calm = shared::bonus::Source::Spell(shared::spell::CALMED);
        if self.spells.take_off(calm) {
            self.refresh_spells(tick);
        }
    }
}
