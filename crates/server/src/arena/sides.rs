//! Setting a bout out: a new server, its bots joined and kitted on a farm's
//! open field, the level cleared and the scene's mobs put on it in bands.

use shared::behaviour::{Band, Family, Member};
use shared::grimoire::{Grimoire, MobMagic};
use shared::id::Id;
use shared::livestock::{Stage, stage_of};
use shared::mob::{InHive, hoards};
use shared::poi::PoiKind;
use shared::protocol::{CharacterId, ClientMessage};
use shared::rng::Seed;
use shared::spot::Spot;

use super::bot::{Bot, Style};
use super::field::{ENOUGH, Field};
use super::kit::kit;
use super::nest::{bot_cells, mob_cells};
use super::scenario::Scenario;
use super::server::Server;
use crate::entities::arena_view::{ArenaMob, Brains, add_arena_mob, clear_mobs, use_brains};
use crate::storage::SiteId;

/// The farm levels tried, in order, for a field big enough.
const FARMS: std::ops::Range<u64> = 1..40;
/// Tries at an id that does or doesn't cast, as a scene asks.
const ID_TRIES: u64 = 20_000;

/// A bout set out and ready to run.
pub(super) struct SetOut {
    pub server: Server,
    pub bots: Vec<Bot>,
    pub place: (SiteId, u32),
    pub field: Field,
    /// The mobs whose brain is being tested.
    pub tested: Vec<Id>,
}

/// `scenario` set out from `seed`, its mobs thinking with `brains`.
pub(super) fn set_out(scenario: &Scenario, seed: Seed, brains: Brains) -> Result<SetOut, String> {
    let mut server = Server::new(seed.derive("world").value());
    let ids: Vec<Id> = (0..scenario.bots.len())
        .map(|n| Id::for_test(0xa4e_0000 + n as u128 + 1))
        .collect();
    for &id in &ids {
        server.join(id);
    }
    server.tick();
    let (place, field) = find_field(&mut server)?;
    let mut bots = Vec::new();
    for (n, &style) in scenario.bots.iter().enumerate() {
        let (cell, walk_to) = bot_cells(scenario, field, n, scenario.bots.len());
        let Spot { x, y } = Spot::middle_of(cell);
        server.say(n, &ClientMessage::DevTeleport { x, y });
        let kit = kit(
            style,
            seed.derive("kit").derive(&n.to_string()),
            scenario.skill,
        );
        let client = &mut server.clients_mut()[n];
        client.arm(kit.items, &kit.held, &kit.skills);
        client.god_mode = style == Style::Watcher;
        let mut bot = Bot::new(style, kit.spell);
        bot.walk_to = walk_to;
        bots.push(bot);
    }
    server.tick();
    let world = server.world_mut();
    clear_mobs(world, place);
    use_brains(world, Some(brains));
    let grimoire = world.populations.5.clone();
    let against: Vec<CharacterId> = ids.iter().copied().map(CharacterId).collect();
    let cells = mob_cells(scenario, field);
    let family = Family(seed.derive("hive").value());
    let (mut n, mut tested) = (0, Vec::new());
    for (g, group) in scenario.mobs.iter().enumerate() {
        let band_seed = seed.derive("band").derive(&format!("{:?}", group.kind));
        let band = match group.band {
            Some(key) => Band::placed(band_seed, key),
            None => Band(band_seed.value()),
        };
        let member = Member {
            kind: group.kind,
            band,
        };
        for k in 0..group.count {
            let seed = seed.derive(&format!("mob {g} {k}"));
            let id = mob_id(seed, group, member, &grimoire)?;
            let new = ArenaMob {
                kind: group.kind,
                cell: cells[n],
                id,
                band,
                against: against.clone(),
                hive: group.hive.map(|hive| InHive {
                    family,
                    caste: hive.caste,
                    breed: hive.breed,
                    sting: false,
                }),
                // The first of those tested leads the rest.
                boss: scenario.boss.filter(|_| group.tested && tested.is_empty()),
            };
            if !add_arena_mob(world, place, new) {
                return Err(format!(
                    "no room for a {:?} in {}",
                    group.kind, scenario.name
                ));
            }
            if group.tested {
                tested.push(id);
            }
            n += 1;
        }
    }
    Ok(SetOut {
        server,
        bots,
        place,
        field,
        tested,
    })
}

/// Takes every bot to the first farm with a field big enough (the first
/// bot looks), and returns its level and field.
fn find_field(server: &mut Server) -> Result<((SiteId, u32), Field), String> {
    for seed in FARMS {
        let enter = ClientMessage::DevEnterSite {
            kind: PoiKind::Farm,
            seed,
            level: 0,
            ruin: 0,
        };
        for bot in 0..server.clients().len() {
            server.say(bot, &enter);
        }
        server.tick();
        let Some(visit) = server.clients()[0].visit.as_ref() else {
            continue;
        };
        if let Some(field) = Field::largest(visit.cells()).filter(|field| field.side >= ENOUGH) {
            return Ok((visit.population(), field));
        }
    }
    Err("no farm has an open field big enough".into())
}

/// An id for one of `group`, rolled from `seed`: one that knows spells or
/// doesn't, if the scene asks.
fn mob_id(
    seed: Seed,
    group: &super::scenario::Group,
    member: Member,
    grimoire: &Grimoire,
) -> Result<Id, String> {
    (0..ID_TRIES)
        .map(|n| Id::for_test(u128::from(seed.derive(&n.to_string()).value()) << 32 | 1))
        .find(|&id| {
            let casts = MobMagic::of_member(member, id, grimoire).is_some();
            // One that keeps a hoard in the world is always grown.
            let grown = !hoards(group.kind) || stage_of(group.kind, id, 0) == Stage::Adult;
            grown && group.casts.is_none_or(|want| want == casts)
        })
        .ok_or_else(|| format!("no {:?} id that casts: {:?}", group.kind, group.casts))
}
