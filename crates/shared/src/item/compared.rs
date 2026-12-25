//! What two items are compared by to decide whether they stack
//! (`Item::looks_like`): as a client would see one, without what differs
//! between any two items.

use crate::id::Id;
use crate::item::{Item, Known};
use crate::item_form::ItemForm;

impl Item {
    /// What is compared to decide whether two look the same: as a client would see
    /// it, without what differs between any two items.
    pub(crate) fn as_compared(&self) -> Item {
        let mut copy = self.clone();
        copy.hide_secrets();
        // What is known shows already, and knowing there is nothing shows nothing.
        copy.known = Known::default();
        copy.id = Id::NOBODY;
        copy.made_at = None;
        copy.above.clear();
        copy.count = 1;
        if copy.is_counted() {
            // A counted stack joins at the average (durability plan).
            copy.condition = Default::default();
        }
        // Clocks run on whatever they are stacked with; salted stays apart.
        copy.decay = crate::durability::Decay {
            salted: copy.decay.salted,
            ..Default::default()
        };
        if let Some(ItemForm::Herb(herb)) = &mut copy.form {
            // Each one looks a little different: a stack keys on herb and quality.
            herb.look = 0;
        }
        if let Some(ItemForm::Fruit(fruit)) = &mut copy.form {
            // Each one looks a little different: a stack keys on fruit and serving.
            fruit.look = 0;
        }
        if let Some(ItemForm::Fungus(fungus)) = &mut copy.form {
            // As fruit: a stack keys on fungus and serving.
            fungus.look = 0;
        }
        if let Some(ItemForm::Vegetable(vegetable)) = &mut copy.form {
            // As fruit: a stack keys on vegetable and serving.
            vegetable.look = 0;
        }
        if let Some(ItemForm::Bottle(bottle)) = &mut copy.form {
            // Shapes differ in a stack: it keys on the liquid, and a potion's
            // on quality too (owner, 2026-11-17).
            bottle.look = 0;
            // Time in the glass isn't shown (its quality is): a counted stack
            // keeps its bottom's, open as long as the longest open
            // (`Item::keep_older_glass`).
            bottle.glass = Default::default();
            if !bottle.is_potion() {
                copy.quality = None;
            }
        }
        if let Some(ItemForm::Stock(stock)) = &mut copy.form {
            // Pieces keep their own grams: they join, keyed on the rest,
            // at the average condition by grams.
            stock.grams = 0;
            copy.condition = Default::default();
        }
        if let Some(ItemForm::Butchered(part)) = &mut copy.form {
            // Each keeps its own weight, coat and clock (owner, 2026-12-15):
            // a stack keys on the animal, the piece, its name and quality,
            // and its cells (`looks_like`), oldest on top (`put_on`).
            part.grams = 0;
            part.coat = None;
            copy.condition = Default::default();
        }
        if let Some(ItemForm::Vessel(vessel)) = &mut copy.form {
            vessel.glass = Default::default();
        }
        if let Some(ItemForm::Yeast(yeast)) = &mut copy.form {
            // Each keeps its own clock and progress (owner, 2026-11-18): a
            // stack keys on quality, and whether it is a starter still
            // developing, and its strain.
            *yeast = crate::yeast::YeastForm {
                developing: u32::from(yeast.developing > 0),
                strain: yeast.strain,
                ..Default::default()
            };
        }
        if let Some(ItemForm::Ring(ring)) = &mut copy.form {
            for gem in ring
                .settings
                .iter_mut()
                .filter_map(|setting| setting.gem.as_mut())
            {
                *gem = gem.as_compared();
            }
        }
        copy
    }
}
