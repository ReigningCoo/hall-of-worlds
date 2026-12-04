//! Learning by carrying (`Client::send_inventory`): a first empty bottle
//! teaches Collect Water (`Learned::learn_from`), a first apparatus its
//! Alchemy sub-skill, a first woodworking tool its Woodwork one, a step's
//! smithing tools its general Smithing ones, a leatherworking tool its
//! Leatherwork one, a tailoring tool its Tailoring one, a jewellery tool its
//! Jewellery one, a glassblowing or pottery tool its own (the lehr's, the
//! wheel's and the kiln's are learned by practice at their benches).

use super::Client;

impl Client {
    /// Learns what is carried teaches: whether anything was new.
    pub(super) fn learn_by_carrying(&mut self) -> bool {
        let learned = self.sheet.abilities.learn_from(&self.inventory);
        let (carried, skills) = (&self.inventory, &mut self.sheet.skills);
        let alchemy = shared::alchemy::learn_sub_skills(carried, skills);
        let wood = shared::woodwork::learn_sub_skills(carried, skills);
        let smith = shared::smithing::learn_sub_skills(carried, skills);
        let leather = shared::leatherwork::learn_sub_skills(carried, skills);
        let tailor = shared::tailoring::learn_sub_skills(carried, skills);
        let jewel = shared::jewellery::learn_sub_skills(carried, skills);
        let glass = shared::glassblowing::learn_sub_skills(carried, skills);
        let pottery = shared::pottery::learn_sub_skills(carried, skills);
        learned || alchemy || wood || smith || leather || tailor || jewel || glass || pottery
    }
}
