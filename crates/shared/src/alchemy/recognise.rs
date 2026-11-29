//! What a character recognises of a made thing's effects (crafting panels
//! plan PR 5): a potion, ointment, tincture, paste or powder keeps only its
//! doses, not the herbs they came from, so an effect is recognised when the
//! character knows that effect on any herb or fungus: the same stat (the one
//! it was made from, for a transformation's), either way. The Alchemy panel's
//! preview, which knows the herbs, uses `preview` instead.

use super::{Known, Seen, made_from};
use crate::fungus::Fungi;
use crate::herb::Herbs;
use crate::potion::{Contents, Dose};

/// Each dose of `contents` as the character sees it on an item.
pub fn seen_on_item(contents: &Contents, known: Known, herbs: &Herbs, fungi: &Fungi) -> Vec<Seen> {
    let doses = contents.doses().iter();
    doses
        .map(|&dose| match recognises(dose, known, herbs, fungi) {
            true => Seen::Known(dose),
            false => Seen::Unknown,
        })
        .collect()
}

/// Whether the character knows an effect on this dose's stat (or the stat it
/// was made from) on some herb or fungus.
pub fn recognises(dose: Dose, known: Known, herbs: &Herbs, fungi: &Fungi) -> bool {
    let stat = made_from(dose.stat);
    let on = |effects: &[crate::herb::Effect]| -> Vec<usize> {
        let found = effects.iter().enumerate();
        found
            .filter(|(_, e)| e.stat == stat)
            .map(|(n, _)| n)
            .collect()
    };
    let herb = herbs.iter().any(|def| {
        let found = on(&def.effects);
        found.iter().any(|&n| known.herbs.knows_effect(&def.key, n))
    });
    herb || fungi.iter().any(|def| {
        let found = on(&def.herb);
        found.iter().any(|&n| known.fungi.knows_effect(&def.key, n))
    })
}
