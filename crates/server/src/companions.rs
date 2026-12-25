//! Companions on the server (companions plan PR 2): each character's pets,
//! hirelings and escortees (`shared::companion`), saved with the character
//! (`storage::CompanionSave`) and made as mobs (`entities::companion`) on
//! whatever level their owner is on. Every tick (`keep`) they are brought
//! along when their owner changes level, held while their owner is on the
//! world map or in the Hall (not seen there yet), told their owner's side and
//! stance, and taken away once their owner has left the world. The client's
//! asks (`ask`) change their stance, name, script and toggles or let them go;
//! pets bought in towns become theirs (`bought`), hirelings hired from
//! town boards too (`hire`);
//! it is told of them all on joining and when one changes (`tell`). Those
//! not with their owner are kept at The Way Inn, a bed or basket each
//! (`inn`), seen in their room while their owner is upstairs there (`room`).
//! Pets are trained in tricks (`training`) and do them (`tricks`).
//! Hirelings are paid each day (`wages`), owed a share of coins picked up,
//! and their morale moves with fights, gifts and deeds (`morale`); at 0 they
//! leave (`leave`). Having a hireling along practises Leading (`leading`).
//! Gear given through the trade window is changed into (`gear`), and taken
//! back only from a hireling knocked out (`loot`). Someone escorted joins
//! as a quest hireling while its quest says so (`escort`), never saved.
//! Their Character panels are told while open (`sheet`), and their things
//! changed from them in their owner's room at the inn (`gear_move`).
//! Hirelings at the inn mend their own things on their owner's playtime
//! (`mending`). What they carry decays as its owner's pack does (`ageing`).

mod ageing;
mod ask;
mod bought;
mod chest_pay;
mod dismiss;
mod escort;
mod gear;
mod gear_move;
mod give;
mod given;
mod hire;
mod inn;
mod keep;
mod leading;
mod leave;
mod look;
mod loot;
mod mending;
mod morale;
mod room;
mod sheet;
mod shown;
mod tell;
mod training;
mod tricks;
mod wages;
mod waiting;
mod work;

#[cfg(feature = "debug-api")]
pub(crate) mod debug_api;

use shared::companion::{CompanionKind, ShownCompanion};
use shared::id::Id;
use shared::mob::EntityLook;
use shared::vitals::VitalNow;

use crate::entities::Mob;
use crate::entities::companion::CompanionState;
use crate::storage::CompanionSave;

pub(crate) use ageing::age_gear;
pub(crate) use ask::ask;
pub(crate) use bought::{pets_fit, take_pets};
pub(crate) use escort::{
    Joining, escort_morale, escort_morale_fall, escort_room, has_escort, join_escort, part_escort,
    went_home,
};
pub(crate) use gear::{copper_worth, give_gear, hireling_takes, may_trade, take_asked, traded};
pub(crate) use give::{Rolled, give};
pub(crate) use hire::hire;
pub(crate) use inn::{hirelings_with, keeps_someone, kept_fit};
pub(crate) use keep::keep;
pub(crate) use loot::{at_own, gear_taken, loot_here};
pub(crate) use morale::{deed, own_carrier, own_follower, own_pet, picked_up};
pub(crate) use shown::tell_shown;
pub(crate) use tricks::all_coins_back;

/// A client's companions: each as saved, and the mob itself while its
/// owner is off any level (`Kept::held`).
#[derive(Default)]
pub(crate) struct Companions {
    pub(crate) kept: Vec<Kept>,
    /// Whether the client has been told of them all since joining.
    told: bool,
    /// The companions down the left as the client was last told them
    /// (`shown`).
    shown: Vec<ShownCompanion>,
    /// A pet being trained, if any (`training`).
    training: Option<training::Session>,
    /// The last whole second its pets sniffed about (`tricks`).
    sniffed_to: u64,
    /// Where its hirelings' time was last counted to (`wages`).
    wage_clock: wages::WageClock,
    /// The tick since which a hireling has been along without Leading
    /// practised (`leading`).
    led_since: Option<u64>,
    /// The companions whose Character panels are open (`sheet`).
    looking: Vec<sheet::Looking>,
    /// The tick its hirelings' repairs at the inn were last counted to
    /// (`mending`).
    mend_clock: Option<u64>,
}

/// One companion of a client's.
pub(crate) struct Kept {
    pub(crate) save: CompanionSave,
    /// The mob while its owner is on the world map or in the Hall: put on
    /// the next level they go to as it was (its Health too).
    held: Option<Mob>,
    /// Its look down the left, made once (`shown`).
    look: Option<EntityLook>,
    /// Its Health, Mana and effects this tick, while it is anywhere.
    state: Option<CompanionState>,
    /// Its Health and Mana as last told, and the tick then.
    told: Option<(VitalNow, VitalNow, u64)>,
    /// They are to be told again this tick.
    fresh: bool,
    /// The tick since which it has been left at low Health (`morale`).
    low_since: Option<u64>,
    /// The ticks of its owner's playtime worked on its next repair at the
    /// inn (`mending`).
    mending: u64,
    /// Work its owner asked of it, under way (`work`), never saved.
    work: Option<work::Job>,
}

impl Companions {
    /// A character's companions as saved.
    pub(crate) fn loaded(saved: Vec<CompanionSave>) -> Self {
        Self {
            kept: (saved.into_iter()).map(Kept::new).collect(),
            told: false,
            shown: Vec::new(),
            training: None,
            sniffed_to: 0,
            wage_clock: None,
            led_since: None,
            looking: Vec::new(),
            mend_clock: None,
        }
    }

    /// What is saved of them: not those escorted, made again from their
    /// quests (PR 14).
    pub(crate) fn to_save(&self) -> Vec<CompanionSave> {
        (self.kept.iter())
            .filter(|kept| kept.save.companion.kind != CompanionKind::Escort)
            .map(|kept| kept.save.clone())
            .collect()
    }

    /// Their ids.
    pub(crate) fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.kept.iter().map(|kept| kept.save.companion.id)
    }
}

impl Kept {
    /// A companion as saved, not yet anywhere.
    pub(crate) fn new(save: CompanionSave) -> Self {
        Self {
            save,
            held: None,
            look: None,
            state: None,
            told: None,
            fresh: false,
            low_since: None,
            mending: 0,
            work: None,
        }
    }
}

#[cfg(test)]
mod ageing_tests;
#[cfg(test)]
mod gear_tests;
#[cfg(test)]
mod given_tests;
#[cfg(test)]
mod inn_tests;
#[cfg(test)]
mod leading_tests;
#[cfg(test)]
mod sheet_tests;
#[cfg(test)]
mod shown_tests;
#[cfg(test)]
mod skills_tests;
#[cfg(test)]
mod spellbook_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tricks_tests;
#[cfg(test)]
mod wages_tests;
#[cfg(test)]
mod waiting_tests;
