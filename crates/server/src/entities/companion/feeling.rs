//! How a companion feels about others and what it wants with them: a friend
//! to everyone on its side; to players outside it, nothing until they harm
//! it; going for its foes (`foes.rs`) as its stance says.

use shared::companion::Stance;
use shared::protocol::CharacterId;
use shared::sheet::Feeling;

use super::super::choice::Wants;
use super::super::{Mob, Spot, cells_apart};
use super::GUARD_REACH;

impl Mob {
    /// As a companion, how it starts out feeling about a player outside its
    /// side: nothing, so it never goes for strangers unharmed. `None` for any
    /// other mob.
    pub(in crate::entities) fn companion_start(&self) -> Option<Feeling> {
        self.companion.as_ref().map(|_| Feeling::None)
    }

    /// As a companion, `who` on its side is a friend, whatever happened.
    /// `None` for anyone else (or any other mob): its memory decides.
    pub(in crate::entities) fn companion_friend(
        &self,
        who: Option<&CharacterId>,
    ) -> Option<Feeling> {
        let tie = self.companion.as_ref()?;
        let who = who?;
        tie.sides_with(who.0).then_some(Feeling::Friendly)
    }
}

/// What a companion wants with someone it sees, feeling `feeling` about
/// them, by its stance: nothing with friends or whoever it has nothing
/// against; its foes it goes for, keeps away from (Passive) or guards its
/// place against (Stay, going for them only when they are on it; guarding a
/// spot, when they come within `GUARD_REACH` of it). Knocked
/// out, nothing at all. `None` for any other mob.
pub(in crate::entities) fn companion_wants(
    mob: &Mob,
    spot: &Spot,
    feeling: Feeling,
) -> Option<Wants> {
    let tie = mob.companion.as_ref()?;
    if tie.out || feeling != Feeling::Unfriendly {
        return Some(Wants::Nothing);
    }
    if let Some(guarded) = tie.guarding() {
        return Some(match cells_apart(spot.position, guarded) <= GUARD_REACH {
            true => Wants::Attack,
            false => Wants::Guard,
        });
    }
    Some(match tie.stance {
        Stance::Passive => Wants::KeepAway,
        Stance::Stay if cells_apart(spot.position, mob.position) > 1 => Wants::Guard,
        _ => Wants::Attack,
    })
}
