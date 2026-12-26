//! Dark gates on the server (endgame): which gates are broken now (`GateStore`,
//! outside any planet's save, as it is read from the Hall too), who may go
//! through one, the runes crossing teaches, and telling clients of the broken
//! gates near them. The rules are `shared::dark_gate`'s and `shared::rune`'s.

mod astrolabe;
mod beyond;
mod choosing;
mod crossing;
mod dev;
mod guards;
mod secret;
mod seen;
mod state;
mod store;
mod tell;

pub(crate) use choosing::choose_on_astrolabe;
pub(crate) use dev::dev_gates;
#[cfg_attr(test, allow(unused_imports))]
pub(crate) use secret::random_seed;
pub(crate) use state::Endgame;
pub(crate) use store::GateStore;
pub(crate) use tell::tell_of_gates;

#[cfg(test)]
mod astrolabe_tests;
#[cfg(test)]
mod beyond_tests;
#[cfg(test)]
mod choosing_tests;
#[cfg(test)]
mod learning_tests;
#[cfg(test)]
mod seen_tests;
#[cfg(test)]
mod tests;
