//! `Personality`: what one mob is like within its race, rolled from its id,
//! so nothing is saved; and its hidden cunning.

use shared::id::Id;

/// The most any trait (and cunning) reaches: whole thousandths.
pub(crate) const FULL: i16 = 1000;
/// An ordinary mob's cunning is at most this: it acts by its nature. Bosses
/// (later) will have more, up to `FULL`, and use what the brains learnt best.
pub(crate) const ORDINARY_CUNNING: i16 = 200;

/// Five traits, each 0 to `FULL`, the race's middle at half.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Personality {
    /// Stands and fights rather than gives way.
    pub boldness: i16,
    /// Waits for its chance rather than rushing in.
    pub patience: i16,
    /// Wants things: loot, potions, better gear.
    pub greed: i16,
    /// Keeps with its band or herd.
    pub sociability: i16,
    /// Goes after whoever hurt it, and the weak.
    pub spite: i16,
}

impl Personality {
    /// The personality of the mob `id`: each trait the mean of two rolls, so
    /// most are middling and few are extreme.
    pub(crate) fn of(id: Id) -> Self {
        let seed = id.seed().derive("personality");
        let roll = |trait_no: i64| {
            let two = [seed.at(&[trait_no, 0]), seed.at(&[trait_no, 1])];
            let sum: u64 = two.iter().map(|one| one % (FULL as u64 + 1)).sum();
            (sum / 2) as i16
        };
        Self {
            boldness: roll(0),
            patience: roll(1),
            greed: roll(2),
            sociability: roll(3),
            spite: roll(4),
        }
    }

    /// Every trait by name, for the debug view.
    pub(crate) fn named(self) -> [(&'static str, i16); 5] {
        [
            ("boldness", self.boldness),
            ("patience", self.patience),
            ("greed", self.greed),
            ("sociability", self.sociability),
            ("spite", self.spite),
        ]
    }
}

/// The hidden cunning of the mob `id`, 0 to `ORDINARY_CUNNING`: how far it
/// thinks rather than acting on instinct (less noise on its scores).
pub(crate) fn cunning(id: Id) -> i16 {
    let roll = id.seed().derive("cunning").value();
    (roll % (ORDINARY_CUNNING as u64 + 1)) as i16
}
