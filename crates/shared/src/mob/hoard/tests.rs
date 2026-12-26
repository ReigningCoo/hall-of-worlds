use super::*;
use crate::combat::Body;
use crate::ground::in_reach;

fn worth(heaps: &[Heap]) -> u64 {
    let coins = heaps.iter().flat_map(|heap| &heap.coins);
    coins
        .map(|&(kind, count)| kind.coin_value().unwrap() * u64::from(count))
        .sum()
}

#[test]
fn a_hoard_is_the_same_every_time_and_bigger_for_a_bigger_dragon() {
    let total = |size| {
        (0..50)
            .map(|n| worth(&hoard(Seed::new(n), size)))
            .sum::<u64>()
    };
    assert_eq!(
        hoard(Seed::new(4), Size::Giant),
        hoard(Seed::new(4), Size::Giant)
    );
    assert!(total(Size::Giant) > total(Size::Huge));
    assert!(total(Size::Huge) > total(Size::Large));
}

#[test]
fn a_giants_hoard_is_coins_in_every_heap_and_a_few_good_things() {
    for n in 0..100 {
        let heaps = hoard(Seed::new(n), Size::Giant);
        assert!(heaps.iter().all(|heap| !heap.coins.is_empty()));
        assert!(
            (90_000..=245_000).contains(&worth(&heaps)),
            "{}",
            worth(&heaps)
        );
        let things: usize = heaps.iter().map(|heap| heap.things.len()).sum();
        assert!((2..=3).contains(&things));
    }
}

#[test]
fn someone_beside_a_sleeping_giant_can_reach_a_heap_but_not_all() {
    let middle = Spot::middle_of((5, 5));
    let heaps = heap_spots(middle);
    let apart = Size::Giant.radius() + Size::Medium.radius();
    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        let thief = middle.offset(dx * (apart + 20), dy * (apart + 20));
        let reached = heaps
            .iter()
            .filter(|&&heap| in_reach(Size::Medium, thief, heap));
        assert!((1..heaps.len()).contains(&reached.count()));
        // Beside it, not under it.
        let (me, them) = (
            Body::on(None, thief, Size::Medium),
            Body::on(None, middle, Size::Giant),
        );
        assert!(crate::combat::distance(&me, &them) > apart as u64);
    }
}

#[test]
fn void_dragons_and_bosses_have_no_hoard() {
    let dragon = crate::mob::spawn_at(Seed::new(3), CreatureKind::Dragon, 1, (4, 4));
    assert!(dragon.has_hoard());
    let void = Spawn {
        void: true,
        ..dragon.clone()
    };
    assert!(!void.has_hoard());
    let drake = Spawn {
        kind: CreatureKind::Drake,
        ..dragon
    };
    assert!(!drake.has_hoard());
}
