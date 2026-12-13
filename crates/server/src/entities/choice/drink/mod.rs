//! Mobs drinking potions (mob combat abilities plan PR 6): peoples start
//! with a bottle or two (`shared::mob`'s `potion_gear`), mostly Health, and
//! in a fight drink one when they need it and get the chance
//! (`Choice::Drink`, `turn`), as a player does, the empty bottle back in
//! their gear (`make`). Their potions fall with their body when they die,
//! with the rest of their gear.

mod carried;
mod make;
mod memory;
mod need;
mod turn;

pub(in crate::entities) use carried::potions_of;
pub(in crate::entities) use make::make_drinks;
pub(crate) use memory::DrinkMemory;
pub(in crate::entities) use turn::drink_turn;

#[cfg(test)]
mod tests;
