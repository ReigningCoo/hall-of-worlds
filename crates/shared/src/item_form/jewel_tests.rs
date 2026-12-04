//! Rings' and necklaces' own options asked for (jewellery plan PR 2): kept
//! to on every seed, offered only where they can be made, and rolls with
//! nothing asked unchanged.

use super::*;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::rng::Seed;

fn asked(kind: ItemKind, seed: u64, request: &RollRequest) -> Result<Item, Refused> {
    let mut item = Item::new(Id::for_test(1), kind);
    item.quality = Some(Quality::Common);
    let mut next = 1 << 64;
    let mut new_id = || {
        next += 1;
        Id::for_test(next)
    };
    give_form_to(&mut item, None, Seed::new(seed), request, &mut new_id).map(|()| item)
}

#[test]
fn a_ring_keeps_its_asked_band() {
    let request = RollRequest {
        profile: Some(Profile::Knife),
        band_width: Some(BandWidth::Wide),
        surface: Some(Pattern::Twisted),
        ..RollRequest::NONE
    };
    for seed in 0..16 {
        let ring = asked(ItemKind::Ring, seed, &request).unwrap();
        let Some(ItemForm::Ring(form)) = &ring.form else {
            panic!("a ring");
        };
        assert_eq!(
            (form.profile, form.width, form.pattern),
            (Profile::Knife, BandWidth::Wide, Pattern::Twisted)
        );
    }
}

#[test]
fn a_necklace_keeps_its_asked_strand_and_ornament() {
    let chain = RollRequest {
        thickness: Some(Thickness::Heavy),
        chain_link: Some(Link::Box),
        ornament: Some(OrnamentKind::Stations),
        length: Some(NecklaceLength::Long),
        ..RollRequest::NONE
    };
    let torc = RollRequest {
        strand: Some(StrandKind::Torc),
        torc_ends: Some(TorcEnd::Beast),
        ..RollRequest::NONE
    };
    for seed in 0..16 {
        let necklace = asked(ItemKind::Necklace, seed, &chain).unwrap();
        let Some(ItemForm::Necklace(form)) = &necklace.form else {
            panic!("a necklace");
        };
        let heavy_box = Strand::Chain {
            thickness: Thickness::Heavy,
            link: Link::Box,
        };
        assert_eq!(form.strand, heavy_box);
        assert_eq!(form.ornament, Ornament::Stations);
        assert_eq!(form.length, NecklaceLength::Long);
        let necklace = asked(ItemKind::Necklace, seed, &torc).unwrap();
        let Some(ItemForm::Necklace(form)) = &necklace.form else {
            panic!("a necklace");
        };
        assert_eq!(
            form.strand,
            Strand::Torc {
                ends: TorcEnd::Beast
            }
        );
    }
}

#[test]
fn what_cant_be_together_is_refused_and_not_offered() {
    let torc_on_chain = RollRequest {
        strand: Some(StrandKind::Torc),
        thickness: Some(Thickness::Fine),
        ..RollRequest::NONE
    };
    assert!(asked(ItemKind::Necklace, 0, &torc_on_chain).is_err());
    let hung = RollRequest {
        ornament: Some(OrnamentKind::Pendant),
        ..RollRequest::NONE
    };
    let offered = choices(ItemKind::Necklace, Quality::Common, &hung);
    assert!(
        !offered.strands.contains(&StrandKind::Torc),
        "torcs hang nothing"
    );
    assert!(offered.strands.contains(&StrandKind::Cord));
    assert_eq!(offered.torc_ends, Vec::<TorcEnd>::new());
    let ring = choices(ItemKind::Ring, Quality::Common, &RollRequest::NONE);
    assert_eq!(ring.profiles, Profile::ALL.to_vec());
    assert!(ring.strands.is_empty());
    let band = RollRequest {
        profile: Some(Profile::Flat),
        ..RollRequest::NONE
    };
    assert!(
        asked(ItemKind::Necklace, 0, &band).is_err(),
        "a ring's option"
    );
}
