//! A client asking to use an ability: toggles (Sneak, Search) at once, anything
//! else waiting its turn behind moves.

use shared::ability::Ability;
use shared::id::Id;

use crate::connections::Client;
use crate::connections::action::Action;

/// Answers `ClientMessage::UseAbility`; `false` if the client has gone.
///
/// A toggle takes effect on arrival, not behind moves waiting for energy, so
/// starting or stopping sneaking changes the pace and the crouch mid-walk. A move
/// the client sent just before may then be priced at the new pace: a small hitch
/// at most.
pub(in crate::connections) fn use_ability(
    client: &mut Client,
    ability: Ability,
    target: Option<Id>,
) -> bool {
    if ability.is_toggle() && ability.can_use(&client.inventory, &client.sheet) {
        return client.toggle(ability);
    }
    // One at a time: an automatic one asks again once it can.
    if !client
        .waiting
        .iter()
        .any(|action| matches!(action, Action::UseAbility { .. }))
    {
        client
            .waiting
            .push_back(Action::UseAbility { ability, target });
    }
    true
}

#[cfg(test)]
mod tests;
