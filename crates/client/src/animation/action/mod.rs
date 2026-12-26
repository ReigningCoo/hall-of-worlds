//! The action layer (animation plan PR 3): what a creature does with an ability
//! (`common::Acting`, from the server's `AbilityStarted`) laid over walking on
//! the arms and trunk, eased in through the wind-up, struck as it lands and
//! eased out by the time they can act again; a flinch when harmed, a
//! shake when a critical hit lands, and a collapse on dying. Shots
//! (PR 4) are drawn, loosed and reloaded by their own timing (`shot_timing`).

mod act;
mod activity;
mod breath;
mod cast;
mod chosen;
mod collapse;
mod flinch;
mod kick;
pub(super) mod layer;
pub(super) mod limb;
mod melee;
mod natural;
mod shake;
mod shooting;
mod shot;
mod shot_keys;
mod shot_timing;
mod sting;
mod take;
mod timing;

pub(super) use act::act;
pub(super) use activity::{
    Activity, Doing, Sitting, doing, on_seat, pick_up_at_once, seated, take_busy,
};
pub(super) use breath::{breath_pose, take_breaths};
pub(super) use cast::{SpellCast, casting, take_casts};
use chosen::choose;
pub(super) use collapse::collapse_pose;
pub(super) use flinch::{Flinching, flinch_pose, notice_flinches};
use melee::melee;
pub(super) use shake::{Shaking, notice_shakes, shake_pose};
pub(super) use take::take_acting;
pub(super) use timing::moment;
