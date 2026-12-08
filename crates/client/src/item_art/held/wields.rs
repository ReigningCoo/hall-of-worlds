//! What a creature holds in each hand, for its swings (`common::Wield`): the
//! same hands `held_in_hands` puts things in, by kind of thing.

use shared::blade::Hands;
use shared::body::Side;
use shared::combat::WeaponType;

use super::super::Look;
use super::held_of;
use crate::common::wield::{Held, Wield};

/// Everything held in these looks, by hand: the first in the right hand (a lone
/// bow in the left), the second in the other, as `held_in_hands` places them.
pub(in crate::item_art) fn wields(worn: &[Look]) -> Vec<Wield> {
    let mut free = vec![Side::Right, Side::Left];
    let mut wields = Vec::new();
    let mut either = false;
    for look in worn {
        let Some(placed) = held_of(look) else {
            continue;
        };
        if free.is_empty() {
            break;
        }
        let wanted = if placed.left { Side::Left } else { Side::Right };
        let at = free.iter().position(|&side| side == wanted).unwrap_or(0);
        let side = free.remove(at);
        let held = match look {
            Look::Blade { blade, .. } => {
                either |= blade.form.hands == Hands::OneOrTwo;
                Held::Weapon {
                    weapon: WeaponType::Blade(blade.form.family),
                    two_handed: blade.form.hands == Hands::Two,
                }
            }
            Look::Blunt { blunt, .. } => Held::Weapon {
                weapon: WeaponType::Blunt(blunt.form.family),
                two_handed: blunt.form.two_handed(),
            },
            Look::Shield { .. } => Held::Shield,
            Look::Ranged { ranged, .. } => Held::Ranged(ranged.form.family()),
            _ => continue,
        };
        wields.push(Wield { side, held });
    }
    // A hand-and-a-half weapon held alone is held in both.
    if let [
        Wield {
            held: Held::Weapon { two_handed, .. },
            ..
        },
    ] = &mut wields[..]
    {
        *two_handed |= either;
    }
    wields
}

#[cfg(test)]
mod tests;
