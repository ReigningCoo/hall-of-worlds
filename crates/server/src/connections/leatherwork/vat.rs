//! Asking after a Vat (`BenchAsk::Vat`, leatherwork plan PR 5): what the
//! player sees soaking in it (`BenchNews::Vat`), and taking out what is
//! ready as pieces of leather stock (`Soaking::leather`; a spoilt hide
//! gives nothing).

use shared::leatherwork::VatAsk;
use shared::protocol::{BenchNews, ServerMessage};
use shared::tanning::{seen_in, take_ready};

use super::shop::vat_here;
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::give::give;
use crate::connections::stand::Stand;
use crate::ids::new_id;
use crate::sites::keep_bench;

/// `BenchAsk::Vat`: the Vat told, after taking out what is ready if asked.
/// `false` if the client has gone.
pub(in crate::connections) fn answer_vat(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: VatAsk,
) -> bool {
    let Ok((key, mut tools)) = vat_here(Stand::of(client), world, ask.bench) else {
        return client.link.send(&ServerMessage::Bench(BenchNews::Refused));
    };
    if ask.take {
        let made_at = world.made_now();
        let ready = take_ready(&mut tools.vat, client.entity_id(), made_at.minute);
        if !ready.is_empty() {
            keep_bench(world, key, tools);
            for soaking in ready {
                for piece in soaking.leather(Some(made_at), new_id) {
                    give(client, world, piece);
                }
            }
            client.unsaved = true;
            if !client.send_inventory() {
                return false;
            }
        }
    }
    tell_vat(client, world, ask.bench)
}

/// Tells the player what they see in the Vat at `bench` (the town's for
/// `None`). `false` if the client has gone.
pub(super) fn tell_vat(
    client: &mut Client,
    world: &mut ServerWorld,
    bench: Option<(i64, i64)>,
) -> bool {
    let Ok((_, tools)) = vat_here(Stand::of(client), world, bench) else {
        return true;
    };
    let news = BenchNews::Vat {
        bench,
        hides: seen_in(&tools.vat, client.entity_id()),
        now: world.made_now().minute,
    };
    client.link.send(&ServerMessage::Bench(news))
}
