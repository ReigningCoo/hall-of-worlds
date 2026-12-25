//! What a finished quest leaves for the next of its chain: its people as its
//! steps left them, not as its story first told of them.

use super::Beat;
use super::cast::{Carried, Role};
use super::facts::State;
use super::told::Story;

impl Story {
    /// `carry`, with what the quest did done: whoever it brought home is home
    /// (and what took them away is over). Never a boss, as a chain's boss is
    /// one the quest slew.
    pub fn carry_finished(&self, roles: &[Role], pet: bool) -> Carried {
        let mut carried = self.carry(roles, pet, false);
        let brought = |beat| self.beats().any(|told| told == beat);
        if brought(Beat::Bring) {
            for member in &mut carried.members {
                if member.role == Role::Relative
                    && let Some(home) = member.moved_to(State::Alive)
                {
                    *member = home;
                }
            }
            carried.errand = None;
        }
        if brought(Beat::BringPet)
            && let Some(pet) = &mut carried.pet
        {
            pet.state = State::Alive;
        }
        carried
    }
}

#[cfg(test)]
mod tests;
