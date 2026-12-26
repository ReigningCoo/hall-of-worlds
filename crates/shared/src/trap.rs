//! Traps (traps plan PR 1, `docs/context/design/places.md`): the data only. Devices,
//! each set off by its own built-in trigger (`Device`, `Trigger`), the
//! separate trigger items (`TriggerItem`: tripwire, pressure plate), both as
//! items (`ItemKind::Trap`, `ItemKind::TrapTrigger` with `TrapForm`), links
//! making traps into sequences (`Links`), safeties (`Safety`) and a set
//! trap's state (`SetTrap`). The rules (PR 2): setting off (`Cause`,
//! `SetTrap::sets_off`), sequences firing (`firing`), safeties worked
//! (`Work`) and the sky's (`Sky::holds`), each device's effects (`Sprung`,
//! `harm`, `hold`), and the sums for setting, detecting and disarming
//! (`sums`). Where the generators place traps (PR 3): `place_traps`. In play
//! (PR 4): what going off leaves (`SetTrap::went_off`), asks (`TrapAsk`). What
//! a player knows of one (PR 5): `KnownTrap`. Characters' own traps (PR 6):
//! where one may be set, how many and for how long (`own.rs`), and the arrows
//! loaded into an arrow trap (`loaded.rs`). Shots, fire
//! and falls (PR 8): an arrow trap's volleys (`arrows.rs`), what going off
//! shows round a trap (`Burst`), a gas trap's spores (`spores.rs`). Making
//! traps and hunting with them (PR 10): which craft makes each piece
//! (`making.rs`), snares catching small game (`hunting.rs`). Puzzle safeties
//! of 2 or 3 parts (trap puzzles plan PR 1): `puzzle.rs`; placed across a
//! site's floors (PR 2): `place_puzzles`.

mod arrows;
mod ask;
mod burst;
mod carried;
mod denizen;
mod device;
mod device_traits;
mod firing;
mod form;
mod give;
mod given_back;
mod harm;
mod hold;
mod hunting;
mod known;
mod link;
mod loaded;
mod making;
mod mount;
mod own;
mod piece;
mod placing;
mod puzzle;
mod safety;
mod set;
mod setting_off;
mod sky_now;
mod spores;
mod sprung;
mod sums;
mod trigger;
mod went_off;
mod work;

pub use arrows::{
    ARROW_SPREAD, ARROW_TRAP_MJ, ARROW_VOLLEY, arrow_ahead, arrow_from, arrow_shot, volley,
};
pub use ask::{ByHand, TrapAsk};
pub use burst::{Burst, CLOUD_SECONDS, DUST_SECONDS, SPREAD_MS, TrapBurst, area_cells, in_area};
pub use carried::CarriedTrap;
pub use denizen::DenizenWay;
pub use device::{Device, Fuel, Reset};
pub use firing::{Firing, firing};
pub use form::TrapForm;
pub use give::{trap_choices, trap_to};
pub use given_back::Back;
pub use harm::{
    BLEED_BASE_PER_MILLE, BLEED_RATE, BLEED_SECONDS_PER_POINT, BURN_HARM, BURN_SECONDS,
    DODGE_MOST_PER_MILLE, Dodge, KNOCKDOWN_MS, alarm_noise, bleed_per_mille, harm_of, held, roll,
    slowed, trap_bleed,
};
pub use hold::{
    FREE_BOUNDS, FREE_PER_MILLE, HOLD_STEP_MS, JAWS_PER_MILLE, free_per_mille, gets_free,
};
pub use hunting::{
    CATCH_BASE_PER_MILLE, CATCH_LIVES_SECONDS, CATCH_MINUTES, CATCH_MOST_PER_MILLE,
    CATCH_PER_PERCENT, JAW_GAME_GRAMS, MOST_HOURS_AT_ONCE, SNARE_GAME_GRAMS, caught, game_grams,
    hunts,
};
pub use known::{KnownPart, KnownSafety, KnownTrap};
pub use link::{LINK_CELLS, LinkRefused, Links, MOST_IN_SEQUENCE, MOST_NEXT, STEP_MS, sequence};
pub use loaded::MOST_LOADED;
pub use making::{TrapCraft, craft_makes, craft_piece, is_trap_kind, pieces_made_by};
pub use mount::Mount;
pub use own::{
    DISARM_PRACTICE, MOST_OWN_TRAPS, OWN_TRAP_SECONDS, SET_PRACTICE, SetRefused, TrapLaid,
    link_after,
};
pub use piece::TrapPiece;
pub use placing::{
    CELLS_PER_TRAP, Denizen, KOBOLD_PUZZLE_PERCENT, LEVITATE_PART_PERCENT, MOST_TRAPS,
    ONE_RIGHT_PERCENT, PUZZLE_FROM_DEPTH, PUZZLE_MOST_PERCENT, PUZZLE_PERCENT,
    PUZZLE_PERCENT_PER_FLOOR, Placed, PuzzleFloor, THREE_PARTS_PERCENT, TRAPPED_PERCENT,
    TrapGround, TrapSite, base_traps, has_puzzles, place_puzzles, place_traps, puzzle_percent,
    trap_count,
};
pub use puzzle::{Flip, LEAST_PARTS, MOST_PARTS, PartAt, PartKind, PartState, Puzzle, PuzzlePart};
pub use safety::{HEAT_SECONDS, HOLD_SECONDS, Safe, SafeFor, Safety, SafetyKind, Sky};
pub use set::{SetTrap, Setter, TrapAt};
pub use setting_off::{Cause, Passer};
pub use spores::{breathe, spores_of};
pub use sprung::{Harm, Sprung, TrapHarm};
pub use sums::{
    DISARM_BASE, DISARM_BOUNDS, DISARM_PER_PERCENT, DISARMING, DODGING, Disarmed, Look,
    OBSERVATION, POISONED_HARDER, PUZZLE_DISARM_DIVISOR, SETTING, TRAPPING, disarm,
    disarm_per_mille, find_per_mille, finds_trap, set_quality, skill_quality, work_ms,
};
pub use trigger::{Trigger, TriggerItem};
pub use went_off::REARM_MS;
pub use work::{Work, WorkRefused};

#[cfg(test)]
mod denizen_tests;
#[cfg(test)]
mod effects_tests;
#[cfg(test)]
mod making_tests;
#[cfg(test)]
mod puzzle_tests;
#[cfg(test)]
mod tests;
