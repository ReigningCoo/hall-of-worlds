//! Every hook key the game sends, for the players' and modders' page
//! (`docs/sound.md`): each group of keys with what it is for, built where it
//! can be from the same functions the hooks use. A test checks the page's
//! list against this, and checks every key written in a file that sends cues
//! is here, so the page can't fall behind the hooks.

use shared::ability::Ability;
use shared::combat::{DamageType, HarmKind, Struck, WeaponType};
use shared::door::{Side, Swing};
use shared::hit_location::PartKind;
use shared::noise::Loudness;
use shared::protocol::Busy;
use shared::ranged::Family;
use shared::sound::{SoundClass, WORK_KEY};
use shared::spell::{Effect, Part, Where};
use shared::trap::Device;

use super::busy::busy_key;
use super::combat_keys::{Met, family_key, hit_keys, weapon_key};
use super::doors::door_key;
use super::heard::heard_key;
use super::traps::device_key;

/// One group of keys: its first part, what it is for, and its keys.
pub(super) struct Group {
    pub root: &'static str,
    pub about: &'static str,
    pub keys: Vec<String>,
}

fn owned(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

/// Every group, in the page's order, each with its keys sorted.
pub(super) fn groups() -> Vec<Group> {
    let mut groups = vec![
        Group {
            root: "ui",
            about: "The interface: using a control (by kind), panels and dialogs opening and closing, notices.",
            keys: owned(&[
                "ui.press",
                "ui.switch",
                "ui.switch.details",
                "ui.slide",
                "ui.key",
                "ui.choice",
                "ui.choice.tab",
                "ui.choice.select",
                "ui.choice.toggle",
                "ui.choice.colour",
                "ui.panel.open",
                "ui.panel.close",
                "ui.notice",
            ]),
        },
        Group {
            root: "step",
            about: "Footsteps, yours and others', by the ground underfoot (snow where it lies).",
            keys: owned(&[
                "step.grass",
                "step.stone",
                "step.stone.rough",
                "step.wood",
                "step.gravel",
                "step.dirt",
                "step.water",
                "step.mud",
                "step.ice",
                "step.floor",
                "step.snow",
            ]),
        },
        Group {
            root: "door",
            about: "Doors opening, closing and breaking, and a locked or stuck one refusing you.",
            keys: door_keys(),
        },
        Group {
            root: "item",
            about: "Things you handle: picking up, dropping, wearing, taking off, moving, throwing away, pouring.",
            keys: owned(&[
                "item.pick_up",
                "item.drop",
                "item.wear",
                "item.take_off",
                "item.move",
                "item.bin",
                "item.pour",
            ]),
        },
        Group {
            root: "busy",
            about: "Loops while someone is busy: picking, butchering, eating, drinking, setting something down, working.",
            keys: busy_keys(),
        },
        Group {
            root: "tree",
            about: "Felling a tree: each chop, and its fall.",
            keys: owned(&["tree.chop", "tree.fall"]),
        },
        Group {
            root: "pick",
            about: "Picking a plant, by what was picked.",
            keys: owned(&["pick.herb", "pick.fruit", "pick.vegetable", "pick.fungus"]),
        },
        Group {
            root: "butcher",
            about: "A part taken from a body.",
            keys: owned(&["butcher.taken"]),
        },
        Group {
            root: "trade",
            about: "A trade completed: coins paid, or things exchanged.",
            keys: owned(&["trade.coins", "trade.exchange"]),
        },
        Group {
            root: "weather",
            about: "Thunder after lightning (near or far, late by its distance), and rain and wind as loops.",
            keys: owned(&[
                "weather.thunder",
                "weather.thunder.near",
                "weather.rain",
                "weather.wind",
            ]),
        },
        Group {
            root: "fire",
            about: "Lit campfires and hearths nearby, as loops.",
            keys: owned(&["fire.campfire", "fire.hearth"]),
        },
        Group {
            root: "combat",
            about: "Fights: swings by weapon, bows drawn and loosed, hits by the way they harm and what they meet, blocks, misses, criticals, shots landing.",
            keys: combat_keys(),
        },
        Group {
            root: "creature",
            about: "A creature dying.",
            keys: owned(&["creature.death"]),
        },
        Group {
            root: "spell",
            about: "Spells: casting, how a spell is sent, missiles flying and landing, and each effect landing.",
            keys: spell_keys(),
        },
        Group {
            root: "trap",
            about: "Traps going off (by device), their bursts, and disarming and setting them.",
            keys: trap_keys(),
        },
        Group {
            root: "heard",
            about: "Sounds heard but not seen, as the server tells them, by what made them.",
            keys: heard_keys(),
        },
    ];
    for group in &mut groups {
        group.keys.sort();
        group.keys.dedup();
    }
    groups
}

/// Every key in every group.
pub(super) fn all_keys() -> Vec<String> {
    groups().into_iter().flat_map(|group| group.keys).collect()
}

fn door_keys() -> Vec<String> {
    let open = Swing::Open(Side::North);
    let changes = [
        (Swing::Closed, open),
        (open, Swing::Closed),
        (open, Swing::Broken(Side::North)),
    ];
    let mut keys: Vec<String> = (changes.into_iter())
        .filter_map(|(was, now)| door_key(was, now))
        .map(str::to_owned)
        .collect();
    keys.extend(owned(&["door.locked", "door.stuck"]));
    keys
}

fn busy_keys() -> Vec<String> {
    let busy = [
        Busy::Pick,
        Busy::Butcher,
        Busy::Eat,
        Busy::Drink,
        Busy::SetDown,
        Busy::Relight,
        Busy::Work(Ability::Attack),
    ];
    busy.into_iter()
        .map(|busy| busy_key(busy).0.to_owned())
        .collect()
}

fn combat_keys() -> Vec<String> {
    let mut keys = owned(&[
        "combat.swing.unarmed",
        "combat.swing.kick",
        "combat.swing.trample",
        "combat.swing.bash",
        "combat.defend",
        "combat.draw",
        "combat.loose",
        "combat.block",
        "combat.miss",
        "combat.killed",
        "combat.shot.land",
        "combat.shot.land.shatter",
        "combat.shot.holds",
    ]);
    let weapons = (shared::blade::Family::ALL
        .into_iter()
        .map(WeaponType::Blade))
    .chain(
        shared::blunt::Family::ALL
            .into_iter()
            .map(WeaponType::Blunt),
    );
    keys.extend(weapons.map(|weapon| format!("combat.swing.{}", weapon_key(weapon))));
    for family in Family::ALL {
        keys.push(format!("combat.draw.{}", family_key(family)));
        keys.push(format!("combat.loose.{}", family_key(family)));
    }
    for damage in DamageType::ALL {
        let struck = Some(Struck {
            part: PartKind::Head,
            side: None,
            damage,
        });
        for met in [Met::Unknown, Met::Flesh, Met::Soft, Met::Hard] {
            for nothing in [false, true] {
                keys.extend(hit_keys(nothing, struck, false, HarmKind::Blow, met));
            }
        }
    }
    for kind in [HarmKind::Blow, HarmKind::Poison, HarmKind::Bleed] {
        keys.extend(hit_keys(false, None, true, kind, Met::Unknown));
    }
    keys
}

fn spell_keys() -> Vec<String> {
    let mut keys = owned(&["spell.cast", "spell.missile", "spell.missile.land"]);
    keys.extend(Where::ALL.map(|place| format!("spell.where.{}", place.key())));
    for effect in Effect::ALL {
        for part in [Part::plain(effect), Part::reversed(effect)] {
            keys.push(format!("spell.{}", part.key()));
            keys.push(format!("spell.missile.{}", part.key()));
        }
    }
    keys
}

fn trap_keys() -> Vec<String> {
    let mut keys = owned(&[
        "trap.spring",
        "trap.burst.fire",
        "trap.burst.spores",
        "trap.burst.dust",
        "trap.disarm.done",
        "trap.disarm.failed",
        "trap.set",
    ]);
    let shows = Device::ALL
        .into_iter()
        .filter(|device| *device != Device::Caltrops);
    keys.extend(shows.map(|device| format!("trap.spring.{}", device_key(device))));
    keys
}

fn heard_keys() -> Vec<String> {
    let loudness = [
        Loudness::Silent,
        Loudness::Quiet,
        Loudness::Ordinary,
        Loudness::Loud,
    ];
    let classes = [
        SoundClass::Footsteps,
        SoundClass::Spell,
        SoundClass::Door,
        SoundClass::DoorKicked,
        SoundClass::Call,
        SoundClass::Shot,
        SoundClass::Impact,
        SoundClass::Trap,
        SoundClass::Key(WORK_KEY.to_owned()),
    ];
    (classes.into_iter().chain(loudness.map(SoundClass::Blow)))
        .map(|class| heard_key(&class))
        .collect()
}
