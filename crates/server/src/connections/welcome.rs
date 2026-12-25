//! A new character's first sheet, clothes and kit, and welcoming a character into the world.

use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::herb::settle_herbs;
use shared::item::{Inventory, Item, ItemKind, MadeAt, Quality, StackLimits};
use shared::item_form::{ItemOrder, make_item};
use shared::protocol::ServerMessage;
use shared::role::Permission;
use shared::sheet::{Appearance, Build, Sheet};

use super::playtime::Activity;
use super::{Client, Phase};
use crate::sites::{self};
use crate::{ServerOptions, ServerWorld, world_map};

/// A new item of this kind, made for this size or the wearer's, and their fingers.
/// Kinds that don't come in sizes are `Medium`, whatever is asked for.
pub(crate) fn made_for(
    inventory: &Inventory,
    kind: ItemKind,
    size: Option<shared::creature::Size>,
    magical: bool,
    quality: Quality,
    made_at: MadeAt,
) -> Item {
    let order = ItemOrder {
        size,
        magical,
        ..ItemOrder::plain(kind, quality)
    };
    let id = crate::ids::new_id();
    let made_at = Some(made_at);
    make_item(
        &order,
        inventory.creature,
        id,
        id.seed(),
        made_at,
        &mut crate::ids::new_id,
    )
}

/// What a joining character is like: as saved (with attributes worked out for a
/// save from before there were nine); or as they asked when being made; or if they
/// didn't ask, plain for their kind.
pub(super) fn start_sheet(
    saved: Option<Sheet>,
    asked: Option<(CreatureKind, Gender, Appearance, Build)>,
    inventory: &mut Inventory,
) -> Sheet {
    if let Some(sheet) = saved {
        return sheet.settled(inventory.creature);
    }
    match asked {
        Some((kind, gender, appearance, build)) => {
            inventory.change_body(kind, StackLimits::NONE, &mut crate::ids::new_id);
            Sheet {
                appearance,
                ..Sheet::built(kind, gender, build)
            }
        }
        None => Sheet::new(inventory.creature),
    }
}

/// A new character's clothes.
pub(super) fn give_first_clothes(inventory: &mut Inventory, made_at: MadeAt) {
    if std::mem::replace(&mut inventory.outfitted, true) {
        return;
    }
    for kind in [
        ItemKind::Shirt,
        ItemKind::Braies,
        ItemKind::Trousers,
        ItemKind::Shoes,
    ] {
        // Straight on, as the inventory may be full. Only for bodies they fit: other
        // kinds of creature start with none.
        if inventory.creature == shared::creature::CreatureKind::Human {
            let item = made_for(inventory, kind, None, false, Quality::Common, made_at);
            inventory.worn.push(item);
        }
    }
}

/// Loads the character (or starts a new one), and tells the client the
/// world and where they are; back into the site level they were on, if any.
pub(super) fn welcome(
    client: &mut Client,
    world: &mut ServerWorld,
    options: &ServerOptions,
) -> bool {
    let id = &client.character_id.expect("decided before joining");
    let loaded = world
        .storage
        .load_character(id, world.seed.id())
        .and_then(|character| {
            let inventory = world.storage.load_inventory(id)?;
            let gates = world.storage.load_gates(id)?;
            let played = world.storage.load_playtime(id)?;
            let left = world.storage.load_saved_at(id)?;
            let bar = world.storage.load_action_bar(id)?;
            let difficulty = world.storage.load_difficulty(id)?;
            let shown = world.storage.load_shown_as(id)?;
            let room = (
                world.storage.load_inn_room(id)?,
                world.storage.load_trading(id)?,
                world.storage.load_tutorial(id)?,
                world.storage.load_companions(id)?,
                world.storage.load_inn_tiers(id)?,
                world.storage.load_endgame(id)?,
            );
            Ok((
                character,
                inventory,
                world.storage.load_sheet(id)?,
                gates,
                ((played, left), bar, difficulty, shown, room),
            ))
        });
    // Not `Playing` yet, so nothing blank can be saved over the real character.
    let new;
    match loaded {
        Ok((
            character,
            inventory,
            sheet,
            gates,
            ((played, left), bar, difficulty, shown, room),
        )) => {
            client.action_bar = bar;
            (client.inn.room, client.trade) = (room.0, super::trade::Trading::loaded(room.1));
            client.inn.tutorial = crate::quests::TutorialState::loaded(room.2);
            client.companions = crate::companions::Companions::loaded(room.3);
            client.inn.tiers = room.4;
            client.endgame = crate::dark_gates::Endgame::loaded(room.5);
            client.show_saved(shown);
            client.decide_difficulty(difficulty, options.difficulties);
            (client.character, client.other_worlds) = character;
            client.activity = Activity::joined(played, world.action_clock.ticks());
            client.gates = gates;
            // Never saved in this world (or forgotten): new here, so they
            // arrive through one of its World Gates.
            if client.character.forgotten_to == 0 {
                client.character.world_position = crate::world_map::arrival(world, id);
            }
            client.inventory = inventory;
            // Herbs from before their quality was their rarity, put right and joined.
            let settled = settle_herbs(&mut client.inventory, &world.herbs, world.stacks);
            if settled > 0 {
                bevy::log::info!(
                    "Settled {settled} herb items' quality for character {}",
                    id.0
                );
                client.unsaved = true;
            }
            // Made just now (not a plain one the server made for a client that makes none).
            new = client.starting_as.is_some();
            client.sheet = start_sheet(sheet, client.starting_as.take(), &mut client.inventory);
            // Skills from before rust count as used now.
            client.sheet.skills.settle(played);
            if !client.inventory.outfitted {
                // New characters only: those made before it never get it.
                super::starting_kit::give_starting_kit(
                    &mut client.inventory,
                    world.made_now(),
                    world.stacks,
                );
            }
            give_first_clothes(&mut client.inventory, world.made_now());
            client.speed = client.sheet.speed(&client.inventory);
            client.start_wearing(left, world.action_clock.ticks());
            client.held_on_joining(world.action_clock.ticks());
            super::strength_room::size_on_joining(client, world.stacks);
            client.unsaved = true;
        }
        Err(error) => return client.refuse_for_saves(&error),
    }
    client.phase = Phase::Playing;
    if !send_welcome(client, world, options) {
        return false;
    }
    match (client.character.visit.take(), client.character.hall) {
        (Some(visit), _) => {
            let back = sites::resume(client, world, visit);
            if !back {
                // Never in the game, so not saved: their save keeps their place.
                client.phase = Phase::Joining;
            }
            back
        }
        (None, Some(at)) => crate::hall::enter(client, world, at),
        // New characters start in The Way Inn (`move_inn` takes them in).
        (None, None) if new => sites::inn::start_in_inn(client, world),
        (None, None) => world_map::look_around(client, world),
    }
}

/// Tells the client the world they are in and where on its world map, then
/// what they are like, their action bar, the gates they have gone through,
/// what they carry and their difficulty.
/// `false` if the client has gone.
pub(super) fn send_welcome(
    client: &mut Client,
    world: &mut ServerWorld,
    options: &ServerOptions,
) -> bool {
    let (x, y) = client.world_position();
    // Before any world map chunk is sent.
    if options.all_pois_known {
        client.reveal_pois = true;
    }
    // A client forgets its tutorial on every welcome (another world through
    // a gate too), so it is told the book and markers again next tick.
    client.inn.tutorial.told = false;
    client.inn.tutorial.markers.clear();
    let welcome = ServerMessage::Welcome {
        name: client.name.clone(),
        character: client.character_id,
        world: world.info(),
        time: world.time(),
        server_clock: world.server_clock.seconds(),
        x,
        y,
        debug_tools: client.debug_tools(options),
        can_pause: options.pausable && client.may(Permission::Pause),
        stacks: world.stacks,
        role: client.badge(),
        powers: client.powers(),
        shown: client.shown(),
    };
    client.link.send(&welcome)
        && client
            .link
            .send(&ServerMessage::Herbs((*world.herbs).clone()))
        && client.send_sheet(world.action_clock.ticks())
        && client.tell_attributes()
        && client.send_vitals(world.action_clock.ticks())
        && client.send_action_bar()
        && client.send_visited_gates()
        && client.send_endgame()
        && client.send_inventory()
        && super::trade::told_on_joining(client)
        && client.send_difficulty(options.difficulties)
        && client.send_lockdown(options)
        && {
            // Piles emptied while they were away take their marks with them.
            client.drop_gone_piles(world);
            client.send_marks()
        }
}
