//! What a mob starts with: its kind's chances and its own rolls.

use super::Seed;
use super::outlaw_gear::band_gear_of;
use crate::behaviour::Member;
use crate::creature::CreatureKind;
use crate::item::{Drop, ItemKind, Quality, roll_drop};

/// Where the rolls for a mob's gear start, clear of those for its place and looks.
const GEAR_ROLLS: i64 = 1000;

/// What a kind of creature may start with: for each chance, in 100, of having
/// something there, the kinds it could be and how much each weighs. First guesses.
/// Fruit and vegetables are what it foraged there (`shared::produce`, by the server).
pub(super) fn gear_of(kind: CreatureKind) -> &'static [(u64, &'static [(ItemKind, u64)])] {
    use ItemKind::{
        Axe, Belt, Boomerang, Boots, Cloak, Club, Dagger, Flail, Fruit, FullArmour, Gloves, Hammer,
        Hat, Knife, Longsword, Mace, Pouch, Sandals, Shirt, Shoes, ShortSword, Socks, Spear, Staff,
        Stone, Sword, ThrowingDart, Trousers, Vegetable,
    };
    match kind {
        CreatureKind::Beggar => &[
            (100, &[(Shirt, 1)]),
            (100, &[(Trousers, 1)]),
            (50, &[(Shoes, 2), (Sandals, 1), (Socks, 1), (Hat, 1)]),
            (40, &[(Fruit, 1), (Vegetable, 1), (Stone, 1)]),
            // A staff to lean on, sometimes.
            (15, &[(Staff, 1)]),
        ],
        CreatureKind::Giant => &[
            (100, &[(Trousers, 1)]),
            (60, &[(Belt, 1), (Boots, 2), (Cloak, 1)]),
            (20, &[(FullArmour, 1)]),
            (
                40,
                &[
                    (Sword, 2),
                    (Longsword, 1),
                    (Axe, 2),
                    (Spear, 1),
                    (Club, 3),
                    (Hammer, 1),
                ],
            ),
            (30, &[(Stone, 2), (Pouch, 1)]),
        ],
        CreatureKind::Kobold => &[
            (50, &[(Shirt, 1), (Trousers, 1)]),
            // On their toes, so no boots.
            (30, &[(Gloves, 1), (Hat, 1)]),
            (
                70,
                &[
                    (Knife, 1),
                    (Dagger, 2),
                    (ShortSword, 1),
                    (Boomerang, 2),
                    (Club, 1),
                ],
            ),
            (30, &[(Stone, 2), (Fruit, 1), (Vegetable, 1), (Pouch, 1)]),
        ],
        CreatureKind::Goblin => &[
            (50, &[(Shirt, 1), (Trousers, 1)]),
            (30, &[(Gloves, 1), (Boots, 1), (Hat, 1)]),
            (70, &[(Knife, 2), (Dagger, 2), (ShortSword, 1), (Club, 2)]),
            (30, &[(Stone, 2), (Fruit, 1), (Vegetable, 1), (Pouch, 1)]),
        ],
        CreatureKind::Orc => &[
            (100, &[(Trousers, 1)]),
            (60, &[(Belt, 1), (Boots, 2), (Cloak, 1)]),
            (
                70,
                &[(Axe, 2), (Sword, 2), (Spear, 1), (Mace, 2), (Flail, 1)],
            ),
            (30, &[(Stone, 1), (Pouch, 1)]),
        ],
        // Bestiary plan PR 2 (owner, 2026-12-13): a bow (`ranged_gear`) and a
        // spear for the herd's riders-without-horses.
        CreatureKind::Centaur => &[
            (60, &[(Spear, 1)]),
            (30, &[(Fruit, 1), (Vegetable, 1), (Pouch, 1)]),
        ],
        // Webs are later; a spear to keep prey off meanwhile.
        CreatureKind::Drider => &[(70, &[(Spear, 3), (Dagger, 1)])],
        // A spear and a round shield (`shield_gear`).
        CreatureKind::ScorpionMan => &[(80, &[(Spear, 1)]), (30, &[(Stone, 1), (Pouch, 1)])],
        // Made two-handed by the server (`hands`).
        CreatureKind::Minotaur => &[(90, &[(Axe, 3), (Hammer, 2)])],
        // A sling or darts (`ranged_gear`) and a few darts more; wing-hands
        // hold only one-handed things (`hands`).
        CreatureKind::Birdfolk => &[
            (50, &[(ThrowingDart, 1)]),
            (50, &[(ThrowingDart, 1)]),
            (40, &[(Stone, 2), (Fruit, 1), (Pouch, 1)]),
        ],
        _ => &[],
    }
}

/// Rolls a mob's gear, each place on its own so changing one moves no others.
/// A ranged weapon (`ranged_gear`) comes first, so it is held, and a shield
/// (`shield_gear`) after the rest, so it goes in the other hand; potions
/// (`potion_gear`) last. By kind alone (tests).
#[cfg(test)]
pub(super) fn roll_gear(
    roll: &impl Fn(i64) -> u64,
    kind: CreatureKind,
) -> Vec<(ItemKind, Option<Quality>)> {
    roll_gear_by(roll, kind, None)
}

/// A band member's gear: its placed band's own (`outlaw_gear`) where it has
/// any, else its kind's.
pub(super) fn roll_member_gear(
    roll: &impl Fn(i64) -> u64,
    member: Member,
) -> Vec<(ItemKind, Option<Quality>)> {
    roll_gear_by(roll, member.kind, member.placed_key())
}

fn roll_gear_by(
    roll: &impl Fn(i64) -> u64,
    kind: CreatureKind,
    band: Option<&str>,
) -> Vec<(ItemKind, Option<Quality>)> {
    let ranged = super::ranged_gear::roll_ranged_gear(roll, kind, band);
    let table = band.and_then(band_gear_of).unwrap_or_else(|| gear_of(kind));
    let places = table.iter().zip(GEAR_ROLLS..);
    let rest = places.filter_map(|(&(chance, kinds), place)| {
        let mut rng = Seed::new(roll(place)).rng();
        if rng.range_u64(0, 100) >= chance {
            return None;
        }
        let table: Vec<Drop> = Quality::ALL
            .iter()
            .flat_map(|&quality| {
                kinds.iter().map(move |&(kind, weight)| Drop {
                    quality,
                    kind,
                    weight,
                })
            })
            .collect();
        roll_drop(&mut rng, &table)
    });
    let shield = super::shield_gear::roll_shield_gear(roll, kind);
    let potions = super::potion_gear::roll_potion_gear(roll, kind);
    (ranged.into_iter().chain(rest).chain(shield).chain(potions)).collect()
}
