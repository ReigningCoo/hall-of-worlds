//! A town Inn's or Tavern's hireling board on its talk panel (companions
//! plan PR 10): who is on it today as the server told it, the one shown in
//! full, the share of coins chosen, and what was said last.

use shared::companion::board::SHARES;
use shared::companion::{Board, Hire};
use shared::protocol::QuestAsk;

use crate::dom::UiValue;

/// The panel's tabs: Quests first, Hirelings only with a board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Quests,
    Hirelings,
}

/// What a panel knows of its board.
#[derive(Default)]
pub(super) struct Hiring {
    /// Today's board, without those hired; none for a building without one.
    pub(super) board: Option<Board>,
    pub(super) tab: Tab,
    /// The one shown in full, by their slot on the board.
    pub(super) chosen: Option<u8>,
    /// The share of coins offered, as an index of `SHARES`.
    pub(super) share: usize,
    /// "Brin joins you", once hired.
    pub(super) said: Option<String>,
    /// Why hiring was refused.
    pub(super) refused: Option<String>,
}

impl Hiring {
    /// The share offered, in percent.
    pub(super) fn share(&self) -> u8 {
        SHARES.get(self.share).copied().unwrap_or(0)
    }

    /// The player on the tabs or the Hirelings page: what to ask the server,
    /// or `None` if it was something else. Hiring asks for the board again
    /// after, so the page shows who is left.
    pub(super) fn event(
        &mut self,
        name: &str,
        value: &UiValue,
        at: Option<usize>,
    ) -> Option<Vec<QuestAsk>> {
        match (name, value) {
            ("tabs", UiValue::Choice { index, .. }) => {
                self.tab = if *index == 1 {
                    Tab::Hirelings
                } else {
                    Tab::Quests
                };
            }
            ("h_share", UiValue::Choice { index, .. }) => self.share = *index,
            ("hireling", UiValue::Pressed) => {
                let board = self.board.as_ref()?;
                self.chosen = at.and_then(|at| board.hirelings.get(at)).map(|h| h.slot);
                self.said = None;
                self.refused = None;
            }
            ("h_back", UiValue::Pressed) => {
                self.chosen = None;
                self.refused = None;
            }
            ("hire", UiValue::Pressed) => {
                let (board, slot) = (self.board.as_ref()?, self.chosen?);
                self.refused = None;
                let hire = Hire {
                    town: board.town,
                    building: board.building,
                    day: board.day,
                    slot,
                    share: self.share(),
                };
                let again = QuestAsk::Talk {
                    town: board.town,
                    building: board.building,
                };
                return Some(vec![QuestAsk::Hire(hire), again]);
            }
            _ => return None,
        }
        Some(Vec::new())
    }

    /// A board told: kept, the one shown forgotten once they are gone (all
    /// of them on another day, when others have their slots). The
    /// first board shown at a door with no quests opens on Hirelings.
    pub(super) fn told(&mut self, board: Board, has_quests: bool) {
        if self.board.is_none() && !has_quests {
            self.tab = Tab::Hirelings;
        }
        let same_day = (self.board.as_ref()).is_none_or(|before| before.day == board.day);
        let here = |slot| same_day && board.hirelings.iter().any(|h| h.slot == slot);
        if self.chosen.is_some_and(|slot| !here(slot)) {
            self.chosen = None;
        }
        self.board = Some(board);
    }
}
