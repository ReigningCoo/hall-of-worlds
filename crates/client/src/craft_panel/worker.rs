//! The Worker dropdown each craft panel may show (companions' home plan
//! PR 11, `craft_worker!`): the player, or one of their hirelings, who then
//! does the work asked (`CompanionAsk::Work`). Every hireling is listed; the
//! server says when one can't work where it is.
//! What each panel's form has chosen is kept here.

use std::collections::BTreeMap;

use bevy::prelude::*;
use shared::companion::{CompanionAsk, Task, Work};
use shared::id::Id;
use shared::protocol::ClientMessage;

use crate::common::companions::OwnCompanions;
use crate::dom::{Dom, UiEvent, UiValue};

/// Who works for each panel's form, and who its dropdown lists.
#[derive(Resource, Default)]
pub struct Workers {
    chosen: BTreeMap<&'static str, Id>,
    listed: BTreeMap<&'static str, Vec<Option<Id>>>,
}

impl Workers {
    /// The hireling chosen to work on `form`'s panel, if not the player.
    pub fn of(&self, form: &str) -> Option<Id> {
        self.chosen.get(form).copied()
    }

    /// Fills `form`'s dropdown from the hirelings owned now, keeping the one
    /// chosen while it is still listed.
    pub fn show(&mut self, dom: &mut Dom, form: &'static str, owned: &OwnCompanions) {
        let hirelings = (owned.owned.iter()).filter(|one| one.companion.kind.is_hireling());
        let mut listed = vec![None];
        let mut options = vec![("you".to_owned(), "You".to_owned())];
        for one in hirelings {
            listed.push(Some(one.companion.id));
            let at = listed.len() - 1;
            options.push((at.to_string(), one.companion.name.clone()));
        }
        let chosen = self.of(form).filter(|id| listed.contains(&Some(*id)));
        match chosen {
            Some(id) => self.chosen.insert(form, id),
            None => self.chosen.remove(form),
        };
        let at = listed.iter().position(|one| *one == chosen).unwrap_or(0);
        let value = options[at].0.clone();
        let id = format!("{form}/worker");
        dom.set_options(&id, options);
        dom.set(&id, "value", &value);
        self.listed.insert(form, listed);
    }

    /// The most runs `form`'s count goes to: the player's `own`, or as many
    /// as a hireling may be asked (its own pack is the server's to check).
    pub fn most(&self, form: &str, own: u32) -> u32 {
        match self.of(form) {
            Some(_) => shared::cooking::MOST_REPEATS,
            None => own,
        }
    }

    /// Whether Start can be pressed on `form`: `own` for the player,
    /// `theirs` (the order can be written) for a hireling.
    pub fn ready(&self, form: &str, own: bool, theirs: bool) -> bool {
        match self.of(form) {
            Some(_) => theirs,
            None => own,
        }
    }

    /// A choice on `form`'s dropdown taken in: whether `event` was one.
    pub fn press(&mut self, event: &UiEvent, form: &'static str) -> bool {
        let ((at, "worker"), UiValue::Choice { index, .. }) = (event.id.parts(), &event.value)
        else {
            return false;
        };
        if at != form {
            return false;
        }
        let listed = self.listed.get(form).and_then(|listed| listed.get(*index));
        match listed.copied().flatten() {
            Some(id) => self.chosen.insert(form, id),
            None => self.chosen.remove(form),
        };
        true
    }
}

/// Asks hireling `who` to do `task`, at the cell `at` (a hearth or bench on
/// the player's level) or where it stands.
pub fn work_ask(who: Id, at: Option<(i64, i64)>, task: Task) -> ClientMessage {
    let work = Box::new(Work { at, task });
    ClientMessage::Companion(CompanionAsk::Work { who, work })
}
