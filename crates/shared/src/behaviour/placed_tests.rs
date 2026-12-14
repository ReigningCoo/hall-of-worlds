//! Placed bands (Bestiary plan PR 3): bandits, hedge mages and outlaws only
//! where placed, with their own temper, magic and leaning.

use super::{Band, Behaviours, Member, Relation, Temper};
use crate::creature::CreatureKind;
use crate::grimoire::{Grimoire, MagicStyle, MobMagic};
use crate::id::Id;
use crate::rng::Seed;
use crate::sheet::Feeling;

fn placed(kind: CreatureKind, key: &str, n: u64) -> Member {
    let band = Band::placed(Seed::new(n), key);
    Member { kind, band }
}

#[test]
fn a_placed_band_has_its_variant_and_chance_never_rolls_one() {
    for n in 0..200 {
        for (kind, key) in [
            (CreatureKind::Human, "bandits"),
            (CreatureKind::Human, "hedge_mages"),
            (CreatureKind::Elf, "outlaws"),
        ] {
            assert_eq!(placed(kind, key, n).placed_key(), Some(key));
        }
        let site = Band::of_site(Seed::new(n), CreatureKind::Human);
        let folk = Member {
            kind: CreatureKind::Human,
            band: site,
        };
        assert_eq!(folk.placed_key(), None);
        assert_eq!(folk.variant().unwrap().key, "folk");
        assert_eq!(folk.temper(), Temper::Neutral);
    }
}

#[test]
fn bandits_are_hostile_even_to_humans_and_lean_evil() {
    let bandit = placed(CreatureKind::Human, "bandits", 1);
    assert_eq!(bandit.temper(), Temper::Hostile);
    let feeling = CreatureKind::Human.band_feeling_about(bandit.band, CreatureKind::Human);
    assert_eq!(feeling, Feeling::Unfriendly);
    assert!(bandit.alignment_leaning().unwrap() < 0);
    // Peaceful humans keep their kind's feelings.
    let folk = Band::of_site(Seed::new(1), CreatureKind::Human);
    let feeling = CreatureKind::Human.band_feeling_about(folk, CreatureKind::Human);
    assert_eq!(feeling, Feeling::Friendly);
    let feeling = CreatureKind::Human.band_feeling_about(folk, CreatureKind::Elf);
    assert_eq!(feeling, Feeling::Neutral);
}

#[test]
fn bandits_hedge_mages_and_outlaws_stand_together() {
    let behaviours = Behaviours::built_in();
    let bandit = placed(CreatureKind::Human, "bandits", 1);
    let mage = placed(CreatureKind::Human, "hedge_mages", 1);
    let outlaw = placed(CreatureKind::Elf, "outlaws", 1);
    assert_ne!(bandit.band, mage.band);
    for (one, other) in [
        (bandit, mage),
        (mage, bandit),
        (bandit, outlaw),
        (outlaw, mage),
    ] {
        assert_eq!(behaviours.relation(one, other), Relation::Ally);
    }
}

#[test]
fn every_hedge_mage_casts_as_a_generalist() {
    let grimoire = Grimoire::built_in();
    for n in 0..50 {
        let mage = placed(CreatureKind::Human, "hedge_mages", n);
        let id = Id::for_test(u128::from(n) + 1);
        let magic = MobMagic::of_member(mage, id, &grimoire).expect("a hedge mage casts");
        assert_eq!(magic.style, MagicStyle::Generalist);
        // A peaceful human, and a bandit, only by their kind's chance (none).
        let bandit = placed(CreatureKind::Human, "bandits", n);
        assert!(MobMagic::of_member(bandit, id, &grimoire).is_none());
    }
}

#[test]
fn a_race_with_only_placed_variants_is_refused() {
    let text = r#"[(
        kind: Human,
        temper: Neutral,
        drives: (aggression: 1, courage: 1, curiosity: 1, wander: 1, cohesion: 1, guarding: 1, desire: 1),
        bands: [(key: "bandits", placed: true)],
    )]"#;
    assert!(Behaviours::read(text).is_err());
}
