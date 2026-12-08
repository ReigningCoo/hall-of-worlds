//! The action layer (animation plan PR 3): what a creature does with an ability
//! (`common::Acting`, from the server's `AbilityStarted`) laid over walking on
//! the arms and trunk, eased in through the wind-up, struck as it lands and
//! eased out by the time they can act again; and a flinch when harmed.

mod chosen;
mod flinch;
mod layer;
mod limb;
mod melee;
mod natural;
mod take;
mod timing;

pub(super) use chosen::choose;
pub(super) use flinch::{Flinching, flinch_pose, notice_flinches};
pub(super) use melee::melee;
pub(super) use take::take_acting;
pub(super) use timing::moment;
