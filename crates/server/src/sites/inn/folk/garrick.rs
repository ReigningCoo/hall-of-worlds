//! Garrick Tailor, The Way Inn's innkeeper (inn folk plan PR 4): a bearded
//! human man in plain clothes of Legendary quality, the same in every
//! instance and in every new character's room (owner, 2026-11-30). Each
//! instance has its own, wandering the ground floor (`keeper.rs`); a new
//! character is welcomed by one of their own (`welcome.rs`).

use shared::armour::Dye;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::item::{ItemKind, Quality};
use shared::mob::{MobTitle, Occupation};
use shared::rng::Seed;
use shared::sheet::Trait;
use shared::story::Person;

use super::InnRole;
use super::uniform::plain_made;
use crate::ServerWorld;
use crate::entities::{INN_NUMBERS, Mob, inn_mob_wearing};

/// His number among the inn's folk, past the staff's, and what his looks
/// are rolled from: always the same.
const NUMBER: u32 = INN_NUMBERS + (1 << 21);
const LOOKS: u64 = 0x6A_221C_0A4E;
/// His clothes' own pieces, after the jobs' uniforms.
const CLOTHES: i64 = 100;
/// A full beard, of a person's (`PEOPLE_BEARDS`).
const FULL_BEARD: u8 = 2;

/// What he wears: simple, but of the finest make.
const WEARS: [(ItemKind, Dye); 5] = [
    (ItemKind::Shirt, Dye::Natural),
    (ItemKind::Trousers, Dye::Brown),
    (ItemKind::Tunic, Dye::Green),
    (ItemKind::Belt, Dye::Brown),
    (ItemKind::Shoes, Dye::Brown),
];

/// Garrick at `at`.
pub(crate) fn garrick(world: &ServerWorld, at: (i64, i64)) -> Mob {
    let kind = CreatureKind::Human;
    let mut spawn = shared::mob::spawn_at(Seed::new(LOOKS), kind, NUMBER, at);
    spawn.gender = Gender::Male;
    spawn.appearance.0.insert(Trait::Beard, FULL_BEARD);
    spawn.appearance = spawn.appearance.fitted(kind, Gender::Male);
    spawn.gear = Vec::new();
    spawn.coins = 0;
    let clothes = plain_made(world, kind, &WEARS, Quality::Legendary, CLOTHES);
    let mut mob = inn_mob_wearing(world, &spawn, InnRole::Innkeeper, clothes);
    mob.title = Some(MobTitle {
        person: Person {
            kind,
            gender: Gender::Male,
            given: "Garrick".into(),
            family: Some("Tailor".into()),
        },
        occupation: Occupation::Innkeeper,
    });
    // The boss doesn't hurry as his staff do (owner, 2026-12-22).
    mob.stroll();
    mob
}
