use bevy::prelude::*;
use shared::ability::{Ability, BarThing};
use shared::id::Id;
use shared::protocol::{ClientMessage, SpellbookAsk};

use super::super::approach::Going;
use super::{Manual, ask_wanted};
use crate::common::{OwnAbility, OwnVitals, Target};
use crate::connection::ToServer;
use crate::inventory::Carried;

/// An app asking for what is wanted, with Attack wanted at a target, and the
/// player's ability as `own` says.
fn app(own: OwnAbility) -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<Carried>()
        .init_resource::<crate::inventory::GroundShown>()
        .init_resource::<crate::character::CharacterSheet>()
        .init_resource::<OwnVitals>()
        .init_resource::<crate::common::CurrentDungeon>()
        .init_resource::<super::super::peace::Peace>()
        .init_resource::<crate::common::ServerClock>()
        .init_resource::<crate::common::ServerTick>()
        .init_resource::<crate::common::WorldReturn>()
        .init_resource::<crate::common::DrawnGround>()
        .init_resource::<crate::common::PlayerSize>()
        .insert_resource(Target(Some(Id::for_test(1))))
        .insert_resource(own)
        .insert_resource(Manual {
            queued: [BarThing::from(Ability::Attack)].into(),
            ..default()
        })
        .add_message::<ToServer>()
        .add_message::<crate::common::FaceTowards>()
        .add_message::<crate::player::Approach>()
        .add_message::<crate::player::StopApproach>()
        .add_systems(Update, ask_wanted);
    app
}

fn sent(app: &mut App) -> Vec<ClientMessage> {
    let messages = app.world().resource::<Messages<ToServer>>();
    let mut reader = messages.get_cursor();
    reader.read(messages).map(|ToServer(m)| m.clone()).collect()
}

#[test]
fn is_asked_for_at_once_when_the_player_can_act() {
    let mut app = app(OwnAbility::default());
    app.update();
    let sent = sent(&mut app);
    assert!(matches!(sent[..], [ClientMessage::UseAbility { .. }]));
    let manual = app.world().resource::<Manual>();
    assert!(manual.queued.is_empty());
    assert_eq!(manual.sent, Some(Ability::Attack.into()));
    assert!(manual.holds(0.0), "automatic ones wait for it");
}

#[test]
fn waits_while_the_player_recovers_and_is_not_lost() {
    let mut app = app(OwnAbility {
        ready: 10.0,
        ..default()
    });
    app.update();
    assert!(sent(&mut app).is_empty());
    assert_eq!(
        app.world().resource::<Manual>().queued,
        [BarThing::from(Ability::Attack)]
    );
}

#[test]
fn takes_the_place_of_one_still_waiting_on_the_server() {
    // An automatic attack was asked for, early, and not yet begun.
    let mut app = app(OwnAbility {
        ready: 0.1,
        asked_until: 1.0,
        ..default()
    });
    app.update();
    let sent = sent(&mut app);
    assert!(matches!(
        sent[..],
        [
            ClientMessage::WithdrawAbility,
            ClientMessage::UseAbility { .. }
        ]
    ));
}

#[test]
fn holds_automatic_ones_until_it_lands() {
    let mut manual = Manual {
        sent: Some(Ability::Attack.into()),
        sent_until: 1.0,
        ..default()
    };
    manual.begun(Ability::Attack, 3.0);
    assert!(manual.holds(2.0));
    assert!(!manual.holds(3.0));
    manual.forget();
    assert_eq!((manual.queued.len(), manual.sent), (0, None));
}

#[test]
fn the_heal_spell_without_the_mana_is_not_asked_for() {
    let mut app = app(OwnAbility::default());
    app.world_mut().resource_mut::<Manual>().queued = [BarThing::heal()].into();
    app.update();
    assert!(sent(&mut app).is_empty());
}

#[test]
fn the_heal_spell_by_hand_is_cast_on_the_player() {
    use crate::common::ToldVitals;
    use shared::vitals::{Points, VitalNow};
    let mut app = app(OwnAbility::default());
    let full = VitalNow {
        value: Points::whole(20),
        most: 20,
        refills_in: 0,
        refill: shared::vitals::REFILL_TICKS as u32,
        ..Default::default()
    };
    app.insert_resource(OwnVitals(Some(ToldVitals {
        health: full,
        mana: full,
        at: 0.0,
    })));
    app.world_mut().resource_mut::<Manual>().queued = [BarThing::heal()].into();
    app.update();
    let heal = shared::spell::SpellKey::of(&shared::spell::heal_spell());
    assert!(matches!(
        sent(&mut app)[..],
        [ClientMessage::Spellbook(shared::protocol::SpellbookAsk::Cast {
            spell,
            target: None
        })] if spell == heal
    ));
}

#[test]
fn presses_queue_in_order_and_a_second_press_takes_one_out() {
    let mut manual = Manual::default();
    manual.press(BarThing::heal());
    manual.press(Ability::Attack);
    assert_eq!(manual.queued, [BarThing::heal(), Ability::Attack.into()]);
    manual.press(BarThing::heal());
    assert_eq!(manual.queued, [BarThing::from(Ability::Attack)]);
    assert!(
        manual.holds(0.0),
        "automatic ones wait while any are queued"
    );
}

#[test]
fn one_that_cant_be_done_is_passed_over_for_the_next() {
    let mut app = app(OwnAbility::default());
    // Heal without the Mana, then Attack.
    app.world_mut().resource_mut::<Manual>().queued =
        [BarThing::heal(), Ability::Attack.into()].into();
    app.update();
    assert!(matches!(
        sent(&mut app)[..],
        [ClientMessage::UseAbility {
            ability: Ability::Attack,
            ..
        }]
    ));
}

#[test]
fn the_next_waits_for_the_last_asked_for_and_is_not_swapped_for_it() {
    // An ability chosen by hand was asked for and is still waiting on the
    // server: the next in the queue must not take it back.
    let mut app = app(OwnAbility {
        asked_until: 1.0,
        ..default()
    });
    {
        let mut manual = app.world_mut().resource_mut::<Manual>();
        manual.sent = Some(BarThing::heal());
        manual.sent_until = 1.0;
    }
    app.update();
    assert!(sent(&mut app).is_empty());
    assert_eq!(
        app.world().resource::<Manual>().queued,
        [BarThing::from(Ability::Attack)]
    );
}

/// Attack chosen on someone ten cells off, and the walk up to them asked for.
fn walking_up() -> App {
    use crate::common::{Other, SpotPosition};
    use crate::player::{Approached, Player};
    use shared::spot::Spot;
    let mut app = app(OwnAbility::default());
    app.add_message::<Approached>().add_systems(
        Update,
        super::super::approach::take_approached.before(ask_wanted),
    );
    app.world_mut()
        .spawn((Player, SpotPosition(Spot::new(0, 0))));
    let other = Other {
        id: Id::for_test(1),
        kind: shared::creature::CreatureKind::Human,
        feeling: shared::sheet::Feeling::Unfriendly,
        player: false,
        never_trades: false,
        size: shared::creature::Size::Medium,
    };
    app.world_mut()
        .spawn((other, SpotPosition(Spot::new(2400, 0))));
    app.update();
    app
}

/// Every approach asked for since the last two frames.
fn approaches(app: &App) -> Vec<crate::player::Approach> {
    let approaches = app.world().resource::<Messages<crate::player::Approach>>();
    approaches.get_cursor().read(approaches).copied().collect()
}

#[test]
fn a_target_out_of_reach_is_walked_up_to_first() {
    use crate::player::{Approach, Approached};
    let mut app = walking_up();
    assert!(sent(&mut app).is_empty(), "nothing is asked for yet");
    let asked = approaches(&app);
    assert!(matches!(asked[..], [Approach { target, .. }] if target == Id::for_test(1)));
    let manual = app.world().resource::<Manual>();
    assert_eq!(manual.queued, [BarThing::from(Ability::Attack)]);
    let going = manual.approaching.expect("walking up");
    assert_eq!(going, Going::of(Ability::Attack.into(), &asked[0]));
    // Given up: the attack goes with it.
    app.world_mut().write_message(Approached {
        target: Id::for_test(1),
        number: asked[0].number,
        reached: false,
    });
    app.update();
    let manual = app.world().resource::<Manual>();
    assert!(manual.queued.is_empty() && manual.approaching.is_none());
}

#[test]
fn taking_it_back_on_the_way_stops_the_walk() {
    use crate::player::StopApproach;
    let mut app = walking_up();
    app.world_mut()
        .resource_mut::<Manual>()
        .press(Ability::Attack);
    app.update();
    assert!(app.world().resource::<Manual>().approaching.is_none());
    let stops = app.world().resource::<Messages<StopApproach>>();
    assert_eq!(stops.len(), 1);
}

#[test]
fn another_chosen_on_the_way_is_kept_when_the_first_walk_ends() {
    use crate::player::{Approach, Approached};
    let mut app = walking_up();
    let old = approaches(&app)[0];
    // As Ranged Attack picked in the menu, out of range (`fab::take_chosen`).
    let shot = BarThing::from(Ability::RangedAttack);
    let new = Approach::new(old.target, 1200);
    let mut manual = app.world_mut().resource_mut::<Manual>();
    manual.queued.push_front(shot);
    manual.approaching = Some(Going::of(shot, &new));
    app.world_mut().write_message(Approached {
        target: old.target,
        number: old.number,
        reached: false,
    });
    app.update();
    let manual = app.world().resource::<Manual>();
    assert_eq!(manual.queued, [shot, Ability::Attack.into()]);
    assert_eq!(manual.approaching, Some(Going::of(shot, &new)));
}

/// Full Health and Mana, told now.
fn full_vitals(app: &mut App) {
    use crate::common::ToldVitals;
    use shared::vitals::{Points, VitalNow};
    let full = VitalNow {
        value: Points::whole(20),
        most: 20,
        refills_in: 0,
        refill: shared::vitals::REFILL_TICKS as u32,
        ..Default::default()
    };
    app.insert_resource(OwnVitals(Some(ToldVitals {
        health: full,
        mana: full,
        at: 0.0,
    })));
}

#[test]
fn a_design_cast_from_the_panel_is_sent_whole_unless_in_the_book() {
    use shared::protocol::SpellbookAsk;
    use shared::spell::{SpellKey, heal_spell};
    let mut app = app(OwnAbility::default());
    full_vitals(&mut app);
    let design = heal_spell();
    let key = SpellKey::of(&design);
    (app.world_mut()
        .resource_mut::<crate::character::CharacterSheet>()
        .0)
        .spellbook
        .remove(&design)
        .unwrap();
    let mut manual = app.world_mut().resource_mut::<Manual>();
    manual.design = Some(design.clone());
    manual.queued = [BarThing::Spell(key)].into();
    app.update();
    assert!(matches!(
        &sent(&mut app)[..],
        [ClientMessage::Spellbook(SpellbookAsk::CastDesign { spell, target: None })]
            if *spell == design
    ));
}

#[test]
fn a_design_cast_from_the_panel_that_is_in_the_book_is_cast_by_its_key() {
    use shared::protocol::SpellbookAsk;
    use shared::spell::{SpellKey, heal_spell};
    let mut app = app(OwnAbility::default());
    full_vitals(&mut app);
    let key = SpellKey::of(&heal_spell());
    let mut manual = app.world_mut().resource_mut::<Manual>();
    manual.design = Some(heal_spell());
    manual.queued = [BarThing::Spell(key)].into();
    app.update();
    assert!(matches!(
        sent(&mut app)[..],
        [ClientMessage::Spellbook(SpellbookAsk::Cast { spell, target: None })] if spell == key
    ));
}

/// Carrying a longbow held and a sheaf of arrows, knowing Ranged Attack.
fn archer(app: &mut App) {
    use shared::creature::{CreatureKind, Size};
    use shared::item::{Inventory, Item, ItemKind, StackLimits};
    use shared::item_form::ItemForm;
    use shared::ranged::{AmmoMake, Design, Head, roll_ammo, roll_design};
    use shared::rng::Seed;
    let mut rng = Seed::new(3).rng();
    let form = roll_design(&mut rng, Design::Longbow, Size::Medium, None).expect("a bow");
    let mut bow = Item::new(Id::for_test(2), form.family().kind());
    bow.form = Some(ItemForm::Ranged(form));
    let make = AmmoMake {
        ammo: shared::ranged::Ammo::Arrow,
        head: Some(Head::Bodkin),
        damaged: false,
    };
    let ammo = roll_ammo(&mut rng, ItemKind::Arrow, Some(make), None).expect("arrows");
    let mut arrows = Item::new(Id::for_test(3), ItemKind::Arrow);
    arrows.form = Some(ItemForm::Ammo(ammo));
    arrows.count = 24;
    let mut carried = Inventory {
        creature: CreatureKind::Human,
        size: (20, 20),
        ..Inventory::default()
    };
    for item in [bow, arrows] {
        (carried.give(item, StackLimits::NONE, &mut shared::id::stand_ins())).expect("room");
    }
    carried.wear(Id::for_test(2)).expect("held");
    let mut sheet = app
        .world_mut()
        .resource_mut::<crate::character::CharacterSheet>();
    sheet.0.abilities.learn_from(&carried);
    app.insert_resource(Carried(carried));
}

#[test]
fn ranged_attack_with_no_target_turns_to_the_spot_chosen_and_shoots_that_way() {
    use crate::common::{Facing, SpotPosition};
    use shared::facing::Heading;
    use shared::spot::Spot;
    let mut app = app(OwnAbility::default());
    archer(&mut app);
    app.insert_resource(Target(None));
    app.world_mut().spawn((
        crate::player::Player,
        SpotPosition(Spot::new(0, 0)),
        Facing(Heading(16384)),
    ));
    app.insert_resource(Manual {
        queued: [BarThing::from(Ability::RangedAttack)].into(),
        aimed: Some(Spot::new(2400, 0)),
        ..default()
    });
    app.update();
    let sent = sent(&mut app);
    assert!(
        matches!(
            sent[..],
            [
                ClientMessage::Face(Heading(0)),
                ClientMessage::UseAbility {
                    ability: Ability::RangedAttack,
                    target: None
                }
            ]
        ),
        "{sent:?}"
    );
    assert_eq!(app.world().resource::<Manual>().aimed, None);
}

#[test]
fn ranged_attack_with_no_target_and_no_spot_is_passed_over() {
    let mut app = app(OwnAbility::default());
    archer(&mut app);
    app.insert_resource(Target(None));
    app.insert_resource(Manual {
        queued: [BarThing::from(Ability::RangedAttack)].into(),
        ..default()
    });
    app.update();
    assert!(sent(&mut app).is_empty());
}

#[test]
fn a_spell_waits_for_the_one_still_going_but_nothing_else_does() {
    let mut app = app(OwnAbility {
        casting: true,
        ..default()
    });
    app.world_mut().resource_mut::<Manual>().queued =
        [BarThing::heal(), Ability::Attack.into()].into();
    app.update();
    assert!(matches!(
        sent(&mut app)[..],
        [ClientMessage::UseAbility { .. }]
    ));
    let manual = app.world().resource::<Manual>();
    assert_eq!(manual.queued, [BarThing::heal()], "kept until it can go");
}

#[test]
fn a_toggle_needs_no_target() {
    assert_eq!(super::aim(Ability::Search, None), Some(None));
}

#[test]
fn a_spell_at_an_item_waits_for_the_one_still_going() {
    let mut app = app(OwnAbility {
        casting: true,
        ..default()
    });
    let item = Id::for_test(8);
    let BarThing::Spell(key) = BarThing::heal() else {
        panic!("Heal is a spell");
    };
    app.insert_resource(Manual {
        at_item: Some((key, item)),
        ..default()
    })
    .add_systems(Update, super::super::fab::ask_at_item);
    app.update();
    assert!(sent(&mut app).is_empty());
    assert!(app.world().resource::<Manual>().holds(0.0));
    app.world_mut().resource_mut::<OwnAbility>().casting = false;
    app.update();
    let asked = SpellbookAsk::CastAtItem { spell: key, item };
    assert_eq!(sent(&mut app), [ClientMessage::Spellbook(asked)]);
    let manual = app.world().resource::<Manual>();
    assert_eq!(manual.at_item, None);
    assert_eq!(manual.sent, Some(BarThing::Spell(key)));
}
