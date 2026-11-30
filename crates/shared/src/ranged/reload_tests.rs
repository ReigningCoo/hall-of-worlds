//! Reloading (ranged weapons plan PR 2): the belt quicker than the pack, and
//! spanning tools only ever quicker than the hands.

use super::*;
use crate::creature::Size;
use crate::item::ItemKind;
use crate::rng::Seed;

fn crossbow(design: Design) -> RangedForm {
    let mut rng = Seed::new(2).rng();
    roll_design(&mut rng, design, Size::Medium, None).expect("one")
}

#[test]
fn the_pack_is_much_slower_than_the_belt() {
    for family in [
        Family::Bow,
        Family::Sling,
        Family::Blowgun,
        Family::SpearThrower,
    ] {
        let belt = fetch_ms(family, AmmoFrom::Belt);
        assert!(belt > 0, "{family:?}");
        assert_eq!(fetch_ms(family, AmmoFrom::Pack), belt * PACK_TIMES);
    }
    assert_eq!(fetch_ms(Family::Dart, AmmoFrom::Belt), 0, "thrown itself");
}

#[test]
fn tools_only_shorten_spanning_and_none_is_needed() {
    let every: Vec<ItemKind> = SPANNING_TOOLS.iter().map(|&(kind, _, _)| kind).collect();
    for draw in [10, 35, 70, 160, 340, 560, 2000, u16::MAX] {
        let hand = span_ms(Some(Spanning::Windlass), draw, &[]);
        assert!(hand > 0 && hand < u32::MAX, "spanned by hand at {draw}");
        for tools in [&every[..1], &every[2..3], &every[..]] {
            assert!(span_ms(Some(Spanning::Windlass), draw, tools) <= hand);
        }
    }
    // A light one: the windlass is slower than the hands, so not used.
    assert_eq!(
        span_ms(Some(Spanning::Hand), 40, &[ItemKind::Windlass]),
        span_ms(Some(Spanning::Hand), 40, &[])
    );
    assert_eq!(span_ms(None, 40, &every), 0);
}

#[test]
fn an_arbalest_by_hand_is_very_slow_and_quick_enough_with_a_windlass() {
    let arbalest = crossbow(Design::Arbalest);
    let tools = [ItemKind::Windlass];
    let by_hand = reload_ms(&arbalest, Size::Medium, AmmoFrom::Belt, &[]);
    let wound = reload_ms(&arbalest, Size::Medium, AmmoFrom::Belt, &tools);
    assert!(by_hand > 25_000, "{by_hand}");
    assert!(
        (15_000..40_000).contains(&wound) && wound < by_hand,
        "{wound}"
    );
    let repeating = crossbow(Design::RepeatingCrossbow);
    assert!(reload_ms(&repeating, Size::Medium, AmmoFrom::Belt, &[]) < 5_000);
}

#[test]
fn every_tool_is_a_belt_tool_of_its_class() {
    for (kind, class, _) in SPANNING_TOOLS {
        assert!(kind.def().belt_tool && kind.is_spanning_tool(), "{kind:?}");
        assert_eq!(class.tool(), Some(kind));
        assert_eq!(Spanning::of_tool(kind), Some(class));
    }
}
