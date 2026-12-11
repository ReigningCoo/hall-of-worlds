//! The action layer (animation plan PR 3): what a creature does with an ability
//! (`common::Acting`, from the server's `AbilityStarted`) laid over walking on
//! the arms and trunk, eased in through the wind-up, struck as it lands and
//! eased out by the time they can act again; and a flinch when harmed. Shots
//! (PR 4) are drawn, loosed and reloaded by their own timing (`shot_timing`).

mod act;
mod activity;
mod cast;
mod chosen;
mod flinch;
pub(super) mod layer;
pub(super) mod limb;
mod melee;
mod natural;
mod shooting;
mod shot;
mod shot_keys;
mod shot_timing;
mod take;
mod timing;

pub(super) use act::act;
pub(super) use activity::{Activity, Doing, Sitting, doing, on_seat, seated, take_busy};
pub(super) use cast::{SpellCast, casting, take_casts};
use chosen::choose;
pub(super) use flinch::{Flinching, flinch_pose, notice_flinches};
use melee::melee;
pub(super) use take::take_acting;
use timing::moment;
