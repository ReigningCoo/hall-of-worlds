//! Blood on the ground (combat feedback plan PR 4): every sharp blow that
//! harms (cut or stab) leaves a spot under whoever took it, lasting a minute
//! a point of harm up to `MOST_LASTS`, its size by the harm. Spots merge only
//! when very close (`MERGE_UNITS`): the time left adds up to the cap, and the
//! size grows by area. The server keeps them per level in memory and sends
//! them whole when they change (`ServerMessage::Blood`); the client draws
//! them fading as their time runs out. See `docs/context/shared/blood.md`.

mod pool;
mod spot;

pub use pool::{Blood, MOST_SPOTS};
pub use spot::{BloodSpot, MERGE_UNITS, MOST_LASTS, MOST_RADIUS, TICKS_PER_POINT, bleeds};

#[cfg(test)]
mod tests;
