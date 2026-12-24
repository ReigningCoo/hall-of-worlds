//! What a run's open options are rolled from: what goes into it. The panel
//! showing a run, the check before it and the making when it lands all have
//! the same pieces, so all weigh and make the same item.

use crate::id::Id;
use crate::item::Item;
use crate::rng::Seed;

/// The id a run working `parts` rolls what it makes from, as a work piece's
/// (`finish_seed`): by each piece's id and how much of it there is, so the
/// next run from the same piece rolls anew. Never the id of anything made.
pub fn roll_id<'a>(parts: impl IntoIterator<Item = &'a Item>) -> Id {
    let start = Seed::new(0).derive("craft run");
    let rolled = parts.into_iter().fold(start, |seed, part| {
        let amount = match part.stock() {
            Some(stock) => stock.grams,
            None => part.count(),
        };
        let id = part.id.seed().value() as i64;
        Seed::new(seed.at(&[id, i64::from(amount)]))
    });
    Id::stand_in(rolled.value())
}
