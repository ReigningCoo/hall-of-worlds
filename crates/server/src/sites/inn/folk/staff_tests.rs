use shared::inn::{GROUND, RoomKind, rooms, spots};
use shared::item::{Item, ItemKind};
use shared::item_form::ItemForm;
use std::collections::{BTreeMap, BTreeSet};

use super::staff::{BARKEEPS, CLEANERS, COOKS, WAITERS};
use super::tests::{in_the_inn, population, tick};
use super::{Folk, InnRole, Job, SECOND};
use crate::connections::tests::TestClient;
use crate::entities::Mob;
use crate::storage::SiteId;

pub(super) fn folk(test: &TestClient, place: (SiteId, u32)) -> &Folk {
    &test.world.populations.3.0[&place]
}

fn staff(test: &TestClient, place: (SiteId, u32), job: Job) -> Vec<&Mob> {
    let mobs = population(test, place).mobs.iter();
    mobs.filter(|mob| mob.inn == Some(InnRole::Staff(job)))
        .collect()
}

/// Everything a uniform may have.
const CLOTHES: [ItemKind; 8] = [
    ItemKind::Shirt,
    ItemKind::Trousers,
    ItemKind::Skirt,
    ItemKind::Tunic,
    ItemKind::Vest,
    ItemKind::Headcloth,
    ItemKind::Doublet,
    ItemKind::Shoes,
];

fn dye(item: &Item) -> Option<shared::armour::Dye> {
    match &item.form {
        Some(ItemForm::Clothing(clothing)) => Some(clothing.dye),
        Some(ItemForm::Under(under)) => Some(under.dye),
        _ => None,
    }
}

#[test]
fn the_staff_are_there_named_and_in_their_uniforms() {
    let (test, place) = in_the_inn();
    for (job, count) in [
        (Job::Cook, COOKS),
        (Job::Barkeep, BARKEEPS),
        (Job::Waiter, WAITERS),
        (Job::Cleaner, CLEANERS),
    ] {
        let staff = staff(&test, place, job);
        assert_eq!(staff.len(), count, "{job:?}");
        let mut uniforms = BTreeSet::new();
        for mob in &staff {
            let title = mob.title.as_ref().expect("named");
            assert_eq!(title.occupation, job.occupation());
            assert!(!title.person.given.is_empty());
            assert!(mob.peaceful());
            // Clothing only: the same pieces in the same colours on everyone
            // (waiters' skirts or trousers, and shoes some feet can't wear,
            // aside).
            let worn: Vec<_> = (mob.wearing().iter())
                .map(|item| (item.kind, dye(item)))
                .filter(|&(kind, _)| {
                    ![ItemKind::Skirt, ItemKind::Trousers, ItemKind::Shoes].contains(&kind)
                })
                .collect();
            assert!(worn.len() >= 2, "{job:?} wears {worn:?}");
            assert!(worn.iter().any(|&(kind, _)| kind == ItemKind::Shirt));
            assert!(
                worn.iter().all(|(kind, _)| CLOTHES.contains(kind)),
                "{worn:?}"
            );
            uniforms.insert(format!("{worn:?}"));
        }
        assert!(uniforms.len() <= 1, "{job:?}: {uniforms:?}");
    }
}

/// Where each of the staff stands, every second for `seconds`.
fn watch(
    test: &mut TestClient,
    place: (SiteId, u32),
    seconds: u64,
) -> BTreeMap<shared::id::Id, Vec<(i64, i64)>> {
    let mut seen: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for _ in 0..seconds {
        for _ in 0..SECOND {
            tick(test);
        }
        for mob in &population(test, place).mobs {
            if matches!(mob.inn, Some(InnRole::Staff(_))) {
                seen.entry(mob.id).or_default().push(mob.position);
            }
        }
    }
    seen
}

#[test]
fn cooks_and_bar_staff_keep_to_their_places_and_come_back_to_them() {
    let (mut test, place) = in_the_inn();
    let kitchen = (rooms(GROUND).into_iter())
        .find(|room| room.kind == RoomKind::Kitchen)
        .expect("a kitchen");
    let seen = watch(&mut test, place, 240);
    for worker in &folk(&test, place).staff {
        let cells = &seen[&worker.id];
        let home = cells.iter().filter(|&&at| at == worker.post.at).count();
        if matches!(worker.job, Job::Cook | Job::Barkeep) {
            assert!(
                home * 2 >= cells.len(),
                "{:?} home {home} of {}",
                worker.job,
                cells.len()
            );
        }
        match worker.job {
            Job::Cook => assert!(cells.iter().all(|&(x, y)| kitchen.contains(x, y))),
            Job::Barkeep => {
                assert!(cells.iter().all(|&(x, y)| spots::BAR_GAP.contains(x, y)));
                assert!(cells.iter().any(|&at| at != worker.post.at), "never moved");
            }
            Job::Waiter | Job::Cleaner => {}
        }
    }
}

#[test]
fn waiters_serve_one_table_after_another() {
    let (mut test, place) = in_the_inn();
    let seen = watch(&mut test, place, 300);
    let folk = folk(&test, place);
    let served = folk.served.iter().filter(|at| at.is_some()).count();
    assert!(served >= WAITERS * 2, "{served} tables served");
    let kitchen: Vec<_> = folk.posts.kitchen.iter().map(|post| post.at).collect();
    let bar_end: Vec<_> = folk.posts.bar_end.iter().map(|post| post.at).collect();
    for worker in folk.staff.iter().filter(|w| w.job == Job::Waiter) {
        let cells = &seen[&worker.id];
        assert!(
            cells.iter().any(|at| kitchen.contains(at)),
            "never in the kitchen"
        );
        assert!(
            cells.iter().any(|at| bar_end.contains(at)),
            "never at the bar"
        );
    }
}
