//! Traps (traps plan PR 1, `docs/context/traps.md`): the data only. Devices,
//! each set off by its own built-in trigger (`Device`, `Trigger`), the
//! separate trigger items (`TriggerItem`: tripwire, pressure plate), both as
//! items (`ItemKind::Trap`, `ItemKind::TrapTrigger` with `TrapForm`), links
//! making traps into sequences (`Links`), safeties (`Safety`) and a set
//! trap's state (`SetTrap`). Setting off, effects and the sums for setting,
//! detecting and disarming are the rules (PR 2); where traps are placed, the
//! generators (PR 3).

mod device;
mod device_traits;
mod form;
mod give;
mod link;
mod mount;
mod piece;
mod safety;
mod set;
mod trigger;

pub use device::{Device, Fuel, Reset};
pub use form::TrapForm;
pub use give::{trap_choices, trap_to};
pub use link::{LINK_CELLS, LinkRefused, Links, MOST_IN_SEQUENCE, MOST_NEXT, STEP_MS, sequence};
pub use mount::Mount;
pub use piece::TrapPiece;
pub use safety::{HEAT_SECONDS, HOLD_SECONDS, Safe, SafeFor, Safety, SafetyKind, Sky};
pub use set::{SetTrap, Setter, TrapAt};
pub use trigger::{Trigger, TriggerItem};

#[cfg(test)]
mod tests;
