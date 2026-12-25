use shared::companion::CompanionSheet;
use shared::durability::{Condition, FULL, RepairAt, RepairRefused, Repairable};
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, StackLimits};

use super::colours::{colour_rows, fill_slots, row_colour};
use super::details::worker_details;
use super::panel::Tab;
use super::rows::{condition_words, on_tab, percent};

#[test]
fn percentages_read_to_a_tenth() {
    assert_eq!(percent(8_745), "87.4%");
    assert_eq!(percent(5_000), "50%");
    assert_eq!(
        condition_words(Condition::new(4_000, 9_000)),
        "40% (repairs to 90%)"
    );
    assert_eq!(condition_words(Condition::new(0, FULL)), "Broken");
}

#[test]
fn each_tab_lists_its_own() {
    let item = Item::new(Id::for_test(1), ItemKind::Sword);
    let found = |at, worn| Repairable {
        item: &item,
        at,
        worn,
    };
    assert!(on_tab(Tab::Wearing, &found(RepairAt::Carried, true)));
    assert!(!on_tab(Tab::Carrying, &found(RepairAt::Carried, true)));
    assert!(on_tab(Tab::Carrying, &found(RepairAt::Carried, false)));
    assert!(on_tab(Tab::Nearby, &found(RepairAt::Bench, false)));
    assert!(on_tab(Tab::Nearby, &found(RepairAt::Lying, false)));
    assert!(on_tab(Tab::Everything, &found(RepairAt::Lying, false)));
    assert!(!on_tab(Tab::Wearing, &found(RepairAt::Lying, false)));
}

#[test]
fn rows_go_by_effectiveness_not_condition() {
    // Half its condition works at 75%: nearer green than half-way.
    let half = Condition::new(5_000, FULL);
    assert_eq!(row_colour(half.effectiveness()), row_colour(7_500));
    assert_ne!(row_colour(half.effectiveness()), row_colour(5_000));
}

#[test]
fn a_hirelings_own_tools_and_skills_are_shown() {
    let id = Id::for_test;
    let mut sword = Item::new(id(1), ItemKind::Sword);
    sword.condition = Condition::new(4_000, FULL);
    let with = |item: Item| {
        let mut inventory = Inventory {
            size: (12, 12),
            ..Inventory::default()
        };
        (inventory.give(item, StackLimits::NONE, &mut shared::id::stand_ins())).expect("room");
        inventory
    };
    let carried = with(sword);
    let sheet = |gear| CompanionSheet {
        who: id(9),
        creature: shared::creature::CreatureKind::Human,
        gender: shared::gender::Gender::Neutral,
        quality: shared::item::Quality::Common,
        attributes: None,
        vitals: None,
        gear: Some(gear),
        skills: None,
        spellbook: None,
        editable: false,
    };
    let equipped = sheet(with(Item::new(id(2), ItemKind::Whetstone)));
    let can = worker_details(("Tom", &equipped), &carried, false, id(1)).expect("the sword");
    assert_eq!((can.refused, can.worker.as_deref()), (None, Some("Tom")));
    let bare = sheet(Inventory::default());
    let cant = worker_details(("Tom", &bare), &carried, false, id(1)).expect("the sword");
    assert_eq!(cant.refused, Some(RepairRefused::NoTool));
}

#[test]
fn a_repair_under_way_is_over_with_a_welcome_or_the_players_life() {
    use bevy::prelude::*;
    use shared::protocol::ServerMessage;

    use super::answer::follow_repair;
    use super::panel::RepairPanel;
    use crate::connection::{FromServer, welcome_for_test};

    for message in [
        welcome_for_test(),
        ServerMessage::Killed { permanent: false },
    ] {
        let mut app = App::new();
        app.insert_resource(RepairPanel {
            busy: true,
            asked_until: 5.0,
            ..default()
        })
        .add_message::<FromServer>()
        .add_systems(Update, follow_repair);
        app.world_mut().write_message(FromServer(message));
        app.update();
        let panel = app.world().resource::<RepairPanel>();
        assert!(!panel.busy && !panel.waiting(0.0));
    }
}

/// Bevy refuses a system that could change what it is reading only when it is
/// first run.
#[test]
fn the_systems_can_run() {
    use bevy::prelude::*;
    let world = &mut World::new();
    IntoSystem::into_system(fill_slots).initialize(world);
    IntoSystem::into_system(colour_rows).initialize(world);
    IntoSystem::into_system(super::rows::show_rows).initialize(world);
    IntoSystem::into_system(super::show::show_details).initialize(world);
}
