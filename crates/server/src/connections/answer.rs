//! Answering a client's message: greeting, logging in, characters and moving about; items and dev tools go to `answer_items` and `answer_dev`.

mod use_ability;

use bevy::prelude::*;
use shared::protocol::{BenchAsk, ClientMessage, LoginMethod, PROTOCOL_VERSION, ServerMessage};
use shared::role::Permission;

use super::answer_dev::answer_dev;
use super::answer_items::answer_items;
use super::characters::{choose, delete_chosen, offer_characters};
use super::delete_character::delete_character;
use super::login::log_in;
use super::new_character::{create, join_or_make};
use super::other_protocol::other_protocol;
use super::{Action, Client, Phase};
use crate::accounts::Accounts;
use crate::oidc::Logins;
use crate::{ServerOptions, ServerWorld};

/// Answers one message; `false` if the client should be disconnected.
pub(crate) fn answer(
    client: &mut Client,
    message: ClientMessage,
    world: &mut ServerWorld,
    accounts: &mut Accounts,
    options: &ServerOptions,
    logins: Option<&Logins>,
) -> bool {
    let refuse = |client: &Client, reason: String| {
        client.link.send(&ServerMessage::Refused(reason));
        false
    };
    super::dev_audit::note_use(client, &message, accounts, options);
    match message {
        ClientMessage::Hello { protocol, .. } if protocol != PROTOCOL_VERSION => {
            refuse(client, other_protocol(protocol))
        }
        ClientMessage::Hello { .. } if client.phase != Phase::Greeting => {
            refuse(client, "hello again?".into())
        }
        // The embedded server's own player: logged in already.
        ClientMessage::Hello {
            makes_characters,
            difficulty,
            ..
        } if client.account.is_some() => {
            let owner = accounts.roles.owner();
            client.take_role(owner, &accounts.roles);
            client.makes_characters = makes_characters;
            client.difficulty = Some(difficulty.for_existing());
            offer_characters(client, accounts, world, options.difficulties)
        }
        // Needs no login (tests): `handle_messages`, seeing others, welcomes it.
        ClientMessage::Hello {
            makes_characters,
            difficulty,
            ..
        } if client.character_id.is_some() => {
            client.makes_characters = makes_characters;
            client.difficulty = Some(difficulty.for_existing());
            join_or_make(client, world, options.difficulties)
        }
        ClientMessage::Hello {
            makes_characters,
            difficulty,
            ..
        } => {
            client.makes_characters = makes_characters;
            client.difficulty = Some(difficulty.for_existing());
            client.phase = Phase::LoggingIn;
            let mut methods = logins.map(Logins::methods).unwrap_or_default();
            if options.guests {
                methods.insert(0, LoginMethod::Guest);
            }
            let address = logins.map(|logins| logins.address().to_owned());
            client
                .link
                .send(&ServerMessage::LoginOptions { methods, address })
        }
        ClientMessage::Login(_) if client.phase != Phase::LoggingIn => {
            refuse(client, "not the time to log in".into())
        }
        ClientMessage::Login(credentials) => {
            log_in(client, credentials, world, accounts, options, logins)
        }
        ClientMessage::LinkDiscord { back } => {
            super::login::link_discord(client, back, accounts, logins)
        }
        ClientMessage::FinishLogin(receipt) => {
            super::login::finish_login(client, receipt, accounts, world, options, logins)
        }
        // Only once Discord is linked, while the server requires it.
        ClientMessage::ChooseCharacter { .. } | ClientMessage::CreateCharacter(_)
            if client.discord.must_link =>
        {
            refuse(client, super::login::LINK_FIRST.into())
        }
        ClientMessage::ChooseCharacter { id } => choose(client, id, accounts),
        ClientMessage::DeleteCharacter { id } => {
            delete_chosen(client, id, accounts, world, options.difficulties)
        }
        ClientMessage::CreateCharacter(asked) => {
            match create(client, asked, accounts, options.difficulties) {
                Ok(()) => true,
                Err(not_made) => not_made.tell(client),
            }
        }
        // Choosing again after one was deleted (dev tools, Ironman): steps and
        // the like sent before may still be on their way.
        _ if client.phase == Phase::Choosing => true,
        _ if client.phase != Phase::Playing => refuse(client, "say hello first".into()),
        ClientMessage::Ping { sent } => client.link.send(&ServerMessage::Pong {
            sent,
            clock: world.server_clock.seconds(),
        }),
        // Meant for a map the player has since left.
        ClientMessage::Step { map, .. } | ClientMessage::Move { map, .. } if map != client.map => {
            true
        }
        ClientMessage::Step { number, step, .. } => {
            client.queue_move(Action::Step { number, step })
        }
        ClientMessage::Move { number, to, .. } => client.queue_move(Action::Move { number, to }),
        ClientMessage::Teleport { map, number, to } => client.queue_teleport(map, number, to),
        ClientMessage::Face(heading) => client.face(heading),
        ClientMessage::EnterSite { chunk } => client.queue(Action::EnterSite { chunk }),
        ClientMessage::EnterGate { entrance } => client.queue(Action::EnterGate { entrance }),
        ClientMessage::UseExit => client.queue(Action::UseExit),
        ClientMessage::Down => client.queue(Action::Down),
        ClientMessage::Up => client.queue(Action::Up),
        ClientMessage::Chat(ask) => super::chat::ask_chat(client, ask, world, accounts),
        ClientMessage::Group(ask) => client.ask_group(ask),
        ClientMessage::Companion(ask) => {
            crate::companions::ask(client, world, ask, options.group_size())
        }
        ClientMessage::Role(ask) => {
            let discord = logins.is_some_and(Logins::requires_member);
            super::role_ask::answer_role(client, ask, accounts, discord)
        }
        ClientMessage::OpenTrade { with } => client.queue(Action::OpenTrade { with }),
        ClientMessage::Trade(ask) => client.queue(Action::Trade(ask)),
        ClientMessage::SetTrading(setting) => super::trade::set_setting(client, setting),
        ClientMessage::Quest(ask) => {
            client.queue(Action::Quest(ask));
            true
        }
        ClientMessage::Mark(ask) => client.answer_mark(ask, world),
        ClientMessage::TutorialRead(note) => crate::quests::read_note(client, world, note),
        ClientMessage::Spellbook(ask) if super::scroll::is_scroll(&ask) => {
            client.queue(Action::Scroll(ask))
        }
        ClientMessage::Spellbook(ask) => super::spellbook::answer(client, world, ask),
        ClientMessage::Yeast(ask) => super::feed_yeast::answer(client, world, ask),
        ClientMessage::LookUpItems(ids) => {
            client.ask_after(ids);
            true
        }
        ClientMessage::SetOnline(settings) => super::set_online::set_online(client, settings),
        ClientMessage::SetLockdown(_)
            if !options.lockable || !client.may(Permission::ServerOptions) =>
        {
            client.log_refused("to change lockdown, which isn't possible here or for them");
            true
        }
        ClientMessage::SetLockdown(on) => {
            // For `lockdown::apply_lockdown`, which reaches everyone.
            client.asked_lockdown = Some(on);
            true
        }
        ClientMessage::SetDifficulty(to) => {
            let now = world.action_clock.ticks();
            client.change_difficulty(to, options.difficulties, now)
        }
        ClientMessage::SetDifficulties(allowed) => {
            // For `difficulty::apply_difficulties`, which reaches everyone.
            client.ask_difficulties(allowed);
            true
        }
        ClientMessage::SetPaused(_) if !options.pausable || !client.may(Permission::Pause) => {
            client.log_refused("to pause, which isn't allowed here or for them");
            true
        }
        ClientMessage::SetPaused(paused) => {
            // The server's clock, so every world stops.
            if paused {
                world.server_clock.pause();
            } else {
                world.server_clock.resume();
            }
            client.link.send(&ServerMessage::Paused {
                paused,
                clock: world.server_clock.seconds(),
            })
        }
        ClientMessage::ActionBar(change) => client.change_bar(change),
        ClientMessage::UseAbility { ability, target } => {
            use_ability::use_ability(client, ability, target)
        }
        ClientMessage::Alchemy(order) => super::alchemy::ask_alchemy(client, order),
        ClientMessage::Cook(order) => super::cook::ask_cook(client, order),
        ClientMessage::Woodwork(order) => super::woodwork::ask_woodwork(client, order),
        ClientMessage::Smith(order) => super::smith::ask_smith(client, order),
        ClientMessage::Leatherwork(order) => super::leatherwork::ask_leatherwork(client, order),
        ClientMessage::Tailor(order) => super::tailor::ask_tailor(client, order),
        ClientMessage::Jewellery(order) => super::jewellery::ask_jewellery(client, order),
        ClientMessage::Glassblow(order) => super::glass_pottery::ask_glass(client, order),
        ClientMessage::Pottery(order) => super::glass_pottery::ask_pottery(client, order),
        ClientMessage::Ferment(order) => super::ferment::ask_ferment(client, order),
        ClientMessage::CancelAbility => super::combat::cancel_ability(client, world),
        ClientMessage::WithdrawAbility => {
            client
                .waiting
                .retain(|action| !matches!(action, Action::UseAbility { .. }));
            true
        }
        ClientMessage::DropItem { .. }
        | ClientMessage::TakeFromGround { .. }
        | ClientMessage::WearFromGround { .. }
        | ClientMessage::BinFromGround { .. }
        | ClientMessage::MoveItem { .. }
        | ClientMessage::StackItem { .. }
        | ClientMessage::SortGrid { .. }
        | ClientMessage::LockItem { .. }
        | ClientMessage::FromStack { .. }
        | ClientMessage::PartOfStack { .. }
        | ClientMessage::StackFromGround { .. }
        | ClientMessage::GiveItem { .. }
        | ClientMessage::WearItem { .. }
        | ClientMessage::TieBag { .. }
        | ClientMessage::BinItem { .. } => answer_items(client, message, world),
        // Only for those allowed them; for anyone else a stray key or click is
        // ignored rather than ending the game.
        _ if let Some(tool) = message.dev_tool()
            && !client.may_debug(tool, options) =>
        {
            client.log_refused(&format!(
                "for the debug tool {tool:?}, which it may not use"
            ));
            true
        }
        ClientMessage::Door(ask) => client.queue(Action::Door(ask)),
        ClientMessage::Consume { item } => client.queue(Action::Consume { item }),
        ClientMessage::Trap(ask) => client.queue(Action::Trap(ask)),
        ClientMessage::Pour { from, into } => client.queue(Action::Pour { from, into }),
        ClientMessage::Coat { paste, target } => super::combat::coat(client, paste, target),
        ClientMessage::Salt { salt, target } => {
            super::answer_items::salt::salt(client, salt, target)
        }
        ClientMessage::FillLantern { lantern, bottle } => {
            client.queue(Action::FillLantern { lantern, bottle })
        }
        ClientMessage::Pick { x, y } => client.queue(Action::Pick { x, y }),
        ClientMessage::Butcher(ask) => client.queue(Action::Butcher { ask, now: false }),
        ClientMessage::Extinguish => client.queue(Action::Extinguish),
        ClientMessage::Relight => client.queue(Action::Relight),
        ClientMessage::Bench(BenchAsk::Dev(order)) => {
            crate::sites::create_bench(client, world, order)
        }
        ClientMessage::Bench(ask) => client.queue(Action::Bench(ask)),
        ClientMessage::Recipe(ask) => client.queue(Action::Recipe(ask)),
        ClientMessage::DevGoToPlace(ask) => super::go_to_place::asked(client, ask, options),
        ClientMessage::DevTeleport { .. }
        | ClientMessage::DevBackToStart
        | ClientMessage::DevToHall { .. }
        | ClientMessage::DevToInn
        | ClientMessage::DevLightning
        | ClientMessage::DevFog
        | ClientMessage::DevEnterSite { .. }
        | ClientMessage::DevGenerateSite { .. }
        | ClientMessage::DevGenerateArea(_)
        | ClientMessage::DevSavedArea(_)
        | ClientMessage::DevMobs(_)
        | ClientMessage::DevSetCell { .. }
        | ClientMessage::DevFurniture(_)
        | ClientMessage::DevTraps(_)
        | ClientMessage::DevGates(_)
        | ClientMessage::DevRevealPois
        | ClientMessage::DevRevealMap
        | ClientMessage::DevForgetMap
        | ClientMessage::DevForgetMapOnServer
        | ClientMessage::DevGiveItem(..)
        | ClientMessage::DevDetectMonsters(..)
        | ClientMessage::DevTruesight(..)
        | ClientMessage::DevGodMode(..)
        | ClientMessage::DevKillMob { .. }
        | ClientMessage::DevSetCreature { .. }
        | ClientMessage::DevSetWorldClock { .. }
        | ClientMessage::DevGoToWorld { .. }
        | ClientMessage::DevVitals(_)
        | ClientMessage::DevAlignment(_)
        | ClientMessage::DevHerbs(_)
        | ClientMessage::DevSkills { .. } => answer_dev(client, message, world),
        ClientMessage::DevDeleteCharacter => {
            delete_character(client, world, accounts, options.difficulties, "dev tools")
        }
    }
}
