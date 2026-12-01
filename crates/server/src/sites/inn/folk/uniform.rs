//! The staff's uniforms: one per job, the same on everyone doing it (owner,
//! 2026-11-30). Clothing only, never armour; each piece made from a fixed
//! seed and given its job's colour, plain, so only the fit to each wearer's
//! body differs. Waiters and cleaners who are women wear a skirt instead of
//! trousers.

use shared::armour::Dye;
use shared::clothing::{Pattern, Weave};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{ItemForm, ItemOrder, make_item};
use shared::rng::Seed;
use shared::underclothes::Decoration;

use super::Job;
use crate::ServerWorld;

/// What every uniform's pieces are made from.
const UNIFORM_SEED: u64 = 0x1A_F01C_5EED;

/// A job's pieces and their colours.
fn pieces(job: Job, gender: Gender) -> Vec<(ItemKind, Dye)> {
    match job {
        Job::Cook => vec![
            (ItemKind::Shirt, Dye::White),
            (ItemKind::Trousers, Dye::Brown),
            (ItemKind::Tunic, Dye::White),
            (ItemKind::Vest, Dye::White),
            (ItemKind::Headcloth, Dye::White),
            (ItemKind::Shoes, Dye::Brown),
        ],
        Job::Barkeep => vec![
            (ItemKind::Shirt, Dye::White),
            (ItemKind::Vest, Dye::Green),
            (ItemKind::Trousers, Dye::Black),
            (ItemKind::Shoes, Dye::Brown),
        ],
        Job::Waiter => vec![
            (ItemKind::Shirt, Dye::White),
            (ItemKind::Doublet, Dye::Red),
            match gender {
                Gender::Female => (ItemKind::Skirt, Dye::Black),
                _ => (ItemKind::Trousers, Dye::Black),
            },
            (ItemKind::Shoes, Dye::Brown),
        ],
        Job::Cleaner => vec![
            (ItemKind::Shirt, Dye::Natural),
            (ItemKind::Tunic, Dye::Blue),
            match gender {
                Gender::Female => (ItemKind::Skirt, Dye::Brown),
                _ => (ItemKind::Trousers, Dye::Brown),
            },
            (ItemKind::Headcloth, Dye::Blue),
            (ItemKind::Shoes, Dye::Brown),
        ],
    }
}

/// A job's uniform, made to fit a `wearer`.
pub(super) fn uniform(
    world: &ServerWorld,
    job: Job,
    wearer: CreatureKind,
    gender: Gender,
) -> Vec<Item> {
    let pieces = pieces(job, gender);
    plain_made(world, wearer, &pieces, Quality::Common, job as i64)
}

/// `pieces` made to fit a `wearer` at `quality`, each plain and all in its
/// dye, from the fixed seed for `which` (a job, or the innkeeper's).
pub(super) fn plain_made(
    world: &ServerWorld,
    wearer: CreatureKind,
    pieces: &[(ItemKind, Dye)],
    quality: Quality,
    which: i64,
) -> Vec<Item> {
    let seed = Seed::new(UNIFORM_SEED).derive("inn uniform");
    let made_at = Some(world.made_now());
    (pieces.iter().copied().enumerate())
        .map(|(index, (kind, dye))| {
            let order = ItemOrder::plain(kind, quality);
            let own = Seed::new(seed.at(&[which, index as i64]));
            let id = crate::ids::new_id();
            let mut item = make_item(&order, wearer, id, own, made_at, &mut crate::ids::new_id);
            dyed(&mut item, dye);
            item
        })
        .collect()
}

/// Its cloth plain and all in `dye`.
fn dyed(item: &mut Item, dye: Dye) {
    match &mut item.form {
        Some(ItemForm::Clothing(clothing)) => {
            clothing.dye = dye;
            clothing.contrast = None;
            clothing.pattern = Pattern::Plain;
            clothing.weave = Weave::Plain;
        }
        Some(ItemForm::Under(under)) => {
            under.dye = dye;
            under.contrast = None;
            under.decoration = Decoration::Plain;
        }
        _ => {}
    }
}
