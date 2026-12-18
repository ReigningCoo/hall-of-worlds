//! A creature drawn at a size of its own instead of its kind's (Bestiary plan
//! PR 15: a half of a split ooze or slime, `EntityLook::size`).

use shared::creature::{CreatureKind, Size};
use shared::sheet::HEIGHT_WHOLE;

use super::Look;

/// `look` of a `kind`, made `size` instead of its kind's: a body's layout
/// scaled by the sizes' `quarters` (Small is ¾ of Medium, Tiny ⅓ of Small),
/// a character's height the same. Anything else is left as it is.
pub fn at_own_size(look: Look, kind: CreatureKind, size: Size) -> Look {
    let usual = kind.def().size.quarters() as i32;
    let share = size.quarters() as i32 * HEIGHT_WHOLE / usual.max(1);
    match look {
        Look::Body {
            layout,
            colours,
            hair,
            tack,
            ..
        } => {
            let layout = layout.scaled(share);
            Look::Body {
                height: layout.spine.base[1],
                layout: Box::new(layout),
                colours,
                hair,
                tack,
            }
        }
        Look::Character {
            kind,
            worn,
            colours,
            hair,
            height,
        } => Look::Character {
            kind,
            worn,
            colours,
            hair,
            height: height * share / HEIGHT_WHOLE,
        },
        look => look,
    }
}
