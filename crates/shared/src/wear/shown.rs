//! What can be seen of what a creature wears: the pieces a character's picture is
//! drawn with, which others are told of.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use super::coverage;
use crate::clothing::ClothingForm;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::item_form::ItemForm;

/// One worn thing as others see it: its form, how well made it looks, and the
/// fingers it is made for. Nothing secret: no id, magic or curses. `sheathed`:
/// a weapon in the holder hung at the belt just before it in the list
/// (leatherwork plan PR 2), drawn there rather than in a hand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WornLook {
    pub form: ItemForm,
    pub quality: Option<Quality>,
    pub fingers: Option<u8>,
    #[serde(default)]
    pub sheathed: bool,
}

impl ItemForm {
    /// Whether a character's picture draws it: armour, footwear, underclothes,
    /// necklaces and clothes, built in place on the body, and a beast's tack
    /// (`shared::tack`). Rings aren't drawn yet.
    pub fn drawn_worn(&self) -> bool {
        matches!(
            self,
            Self::Hands(_)
                | Self::Shoulders(_)
                | Self::Torso(_)
                | Self::Head(_)
                | Self::Arms(_)
                | Self::Legs(_)
                | Self::Waist(_)
                | Self::Feet(_)
                | Self::Neck(_)
                | Self::Footwear(_)
                | Self::Under(_)
                | Self::Necklace(_)
                | Self::Clothing(_)
                | Self::Set(_)
                | Self::Tack(_)
        )
    }
}

impl ItemForm {
    /// Whether a creature's model draws it in a hand when it is held: blades,
    /// ranged weapons (ranged weapons plan PR 3), blunt weapons (blunt
    /// weapons plan PR 5) and shields (shields plan PR 2).
    pub fn drawn_held(&self) -> bool {
        matches!(
            self,
            Self::Blade(_) | Self::Blunt(_) | Self::Ranged(_) | Self::Shield(_)
        )
    }

    /// It as others may see it: a blunt weapon's hidden part left out, so it
    /// never reaches another player's client.
    pub fn as_seen(&self) -> Self {
        match self {
            Self::Blunt(form) => Self::Blunt(Box::new(crate::blunt::BluntForm {
                hidden: crate::blunt::Hidden::None,
                ..**form
            })),
            other => other.clone(),
        }
    }
}

/// Its form, if a picture or model draws it: worn, or held in a hand. A cloak
/// has none, so it is shown as every cloak looks.
fn drawn(item: &Item) -> Option<Cow<'_, ItemForm>> {
    if item.kind == ItemKind::Cloak {
        return Some(Cow::Owned(ItemForm::Clothing(ClothingForm::CLOAK)));
    }
    item.form
        .as_ref()
        .filter(|form| form.drawn_worn() || form.drawn_held())
        .map(Cow::Borrowed)
}

impl Inventory {
    /// What a picture of this creature shows of what it wears, innermost first:
    /// everything drawn, except what something else drawn covers at every place it
    /// is (a gambeson under a harness), and the blades and ranged weapons it holds,
    /// in the order taken up, then the sheaths hung from the belt, each with
    /// the weapon in it (`WornLook::sheathed`). A surcoat
    /// isn't drawn yet, so what it covers still shows.
    pub fn shown(&self) -> Vec<WornLook> {
        let mut shown: Vec<&Item> = self
            .worn
            .iter()
            .filter(|item| drawn(item).is_some())
            .filter(|item| {
                let places = coverage(item);
                !places.iter().all(|&(location, layer)| {
                    self.worn.iter().any(|other| {
                        other.id != item.id
                            && drawn(other).is_some()
                            && coverage(other).iter().any(|&(theirs, their_layer)| {
                                theirs == location && their_layer > layer
                            })
                    })
                })
            })
            .collect();
        shown.sort_by_key(|item| item.kind.def().wear.map(|wear| wear.layer));
        let worn = shown.into_iter().filter_map(|item| {
            Some(WornLook {
                form: drawn(item)?.as_seen(),
                quality: item.quality,
                fingers: item.made.fingers,
                sheathed: false,
            })
        });
        // Sheaths hung from the belt last, in their places' order (left hip,
        // then right: `shared::sheath`), each followed by the weapon in it.
        let hung = self.tied_in(true).flat_map(|item| {
            let form = item
                .form
                .clone()
                .filter(|form| matches!(form, ItemForm::Sheath(_)));
            let holder = form.map(|form| WornLook {
                form,
                quality: item.quality,
                fingers: None,
                sheathed: false,
            });
            let weapon = self.sheathed_in(item.id).filter(|_| holder.is_some());
            let weapon = weapon.and_then(|weapon| {
                Some(WornLook {
                    form: drawn(weapon)?.as_seen(),
                    quality: weapon.quality,
                    fingers: None,
                    sheathed: true,
                })
            });
            holder.into_iter().chain(weapon)
        });
        worn.chain(hung).collect()
    }
}
