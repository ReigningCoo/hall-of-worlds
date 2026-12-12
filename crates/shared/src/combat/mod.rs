//! Combat's rules: what an attack costs and how much harm it does, the same for
//! players and mobs. See `docs/context/shared/combat.md`, and the design in
//! `docs/context/abilities-skills.md`.

mod aim;
mod bash;
mod bleed;
mod block;
mod cost;
mod critical;
mod damage;
mod defend;
mod fighter;
mod guard;
mod harm_kind;
mod held_shield;
mod hidden;
mod ideal;
mod kick;
mod landing;
mod met;
mod natural;
mod out_of_position;
mod placed_block;
mod power;
mod reach;
mod shot;
mod shot_block;
mod split;
mod struck;
mod weapon;
mod weapon_blunt;
mod weapon_type;
mod weapon_wear;
mod wielded;

pub use aim::{BEST_MOST, aim, best_type, choose_place, choose_type};
pub use bash::{
    BASH_CLUB_HARM, BASH_COST_PER_MILLE, BASH_HEAVY_COST, BASH_HEAVY_GRAMS, BASH_STAGGER,
    bash_harm_per_mille,
};
pub use bleed::{BLEED_LEAST_PERCENT, Bleed, LEAST_RATE, MOST_RATE, SECONDS_PER_POINT, bleed_rate};
pub use block::{Block, ROUNDED_SHARE, SHIELD_SIDE, WEAPON_SIDE_SHARE, sector_of, shield_share};
pub use cost::{
    ATTACK_WIND_UP, CANCEL_PENALTY, COST_PER_GRAM_MILLI, DUAL_SAVING, MEDIAN, SKILL_SAVING,
    UNARMED_COST, agility_quickens, attack_cost, skill_percent, weapon_cost, wind_up,
};
pub use critical::{
    CRITICAL_TIMES, Critical, SKILL_CRITICAL_FROM, SKILL_CRITICAL_MOST, critical_harm,
    rolls_skill_critical, skill_chance,
};
pub use damage::{
    Blow, EDGE, UNARMED_DAMAGE, blow, metal_factor, off_hand_share, past_defence, quality_factor,
    roll_blow, strength_hits, weapon_base,
};
pub use defend::{
    DEFEND_COST, FREE_COVER, GUARD_PERCENT, GUARD_SECONDS, MOST_MOVE_PERCENT, RECHARGE_SECONDS,
    WIND_UP_PERCENT, defend, move_slowing, recharge_span, recharging,
};
pub use fighter::{FLAIL_RECOVERY, Fighter, PRACTICE_PER_BLOW, Swing};
pub use guard::Guard;
pub use harm_kind::HarmKind;
pub use held_shield::HeldShield;
pub use hidden::{HIDDEN_LEAST_PERCENT, REVEALED_KEPT, Revealed, hidden_strike};
pub use ideal::{DamageRange, ideal_damage};
pub use kick::{KICK_COST_PER_MILLE, KICK_FORCE_PER_MILLE, KICK_HARM_PER_MILLE, kick_skill};
pub use met::{Layered, MOST_MET, Met};
pub use natural::Natural;
pub use out_of_position::{OUT_OF_POSITION_DEFENCE, OUT_OF_POSITION_TICKS, OutOfPosition};
pub use placed_block::{placed_block, placed_block_chance};
pub use power::{SKILL_FLOOR, power};
pub use reach::{
    ARM_PER_QUARTER, Body, MM_PER_UNIT, arm_reach, distance, in_reach, reach_between, within,
};
pub use shot::{Shot, ShotHit};
pub use shot_block::{SEEN_PER_MILLE, SKILL_LEAST, block_chance};
pub use split::{DamageType, Split};
pub use struck::{Hit, Placed, Struck};
pub use weapon::Weapon;
pub use weapon_blunt::LASH_MOST_MM;
pub use weapon_type::WeaponType;
pub use weapon_wear::{BEAK_BITE, FLANGE_BITE, SPLIT_FACE_BITE, WeaponWear, head_bite};
pub use wielded::Wielded;

#[cfg(test)]
mod aim_tests;
#[cfg(test)]
mod bash_tests;
#[cfg(test)]
mod bleed_tests;
#[cfg(test)]
mod block_tests;
#[cfg(test)]
mod blunt_tests;
#[cfg(test)]
mod critical_tests;
#[cfg(test)]
mod held_shield_tests;
#[cfg(test)]
mod hidden_tests;
#[cfg(test)]
mod kick_tests;
#[cfg(test)]
mod knuckle_tests;
#[cfg(test)]
mod met_tests;
#[cfg(test)]
mod natural_tests;
#[cfg(test)]
mod out_of_position_tests;
#[cfg(test)]
mod placed_block_tests;
#[cfg(test)]
mod shot_block_tests;
#[cfg(test)]
mod slung_tests;
#[cfg(test)]
mod split_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wielded_tests;
