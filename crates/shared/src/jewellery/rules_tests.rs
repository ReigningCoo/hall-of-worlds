//! The rules of jewellery plan PR 2: cutting by hardness, the process's
//! checks, making and finishing, resetting gems, and the option table.

use super::*;
use crate::craft::Draft;
use crate::creature::{CreatureKind, Size};
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{
    Cut, ItemForm, ItemOrder, OrnamentKind, Pattern, Profile, RollRequest, Strand, StrandKind,
    TorcEnd, try_make_item,
};
use crate::material::Material;
use crate::rng::Seed;
use crate::skill::Skills;

fn made(kind: ItemKind, request: RollRequest, size: Option<Size>, id: u64) -> Item {
    let order = ItemOrder {
        size,
        request,
        ..ItemOrder::plain(kind, Quality::Common)
    };
    let seed = Seed::new(id);
    try_make_item(
        &order,
        CreatureKind::Human,
        Id::for_test(u128::from(id)),
        seed,
        None,
        &mut stand_ins(),
    )
    .unwrap()
}

pub(super) fn ingot(metal: Material, id: u64) -> Item {
    let request = RollRequest {
        material: Some(metal),
        ..RollRequest::NONE
    };
    made(ItemKind::Ingot, request, None, id)
}

pub(super) fn gem(material: Material, cut: Cut, size: Size, id: u64) -> Item {
    let request = RollRequest {
        gem_material: Some(material),
        gem_cut: Some(cut),
        ..RollRequest::NONE
    };
    made(ItemKind::Gem, request, Some(size), id)
}

pub(super) fn abrasive(material: Material) -> Item {
    let request = RollRequest {
        material: Some(material),
        ..RollRequest::NONE
    };
    made(ItemKind::Abrasive, request, None, 90)
}

const HOT: Heat = Heat {
    furnace: true,
    flame: true,
};

pub(super) fn work<'a>(steps: &'a [JewelStep], draft: Option<&'a Draft>) -> JewelWork<'a> {
    JewelWork {
        draft,
        steps,
        top: None,
        bottom: None,
        gems: &[],
        abrasive: None,
        cut: None,
        potion: None,
        heat: HOT,
        bench: true,
        lapidary: false,
        wearer: CreatureKind::Human,
    }
}

pub(super) fn top(tools: &[Tool]) -> Vec<JewelStep> {
    tools
        .iter()
        .map(|&tool| JewelStep::top(tool, None))
        .collect()
}

#[test]
fn an_abrasive_cuts_what_is_no_harder() {
    use Material::*;
    assert_eq!(cutting(Emery, Topaz), Some(Cutting::Normal));
    assert_eq!(cutting(Emery, Amethyst), Some(Cutting::Normal));
    assert_eq!(cutting(Emery, Ruby), Some(Cutting::Slow));
    assert_eq!(cutting(Emery, Sapphire), Some(Cutting::Slow));
    assert_eq!(cutting(Emery, Diamond), None);
    for stone in Material::GEMS {
        assert_eq!(
            cutting(DiamondDust, stone),
            Some(Cutting::Normal),
            "{stone:?}"
        );
    }
    assert_eq!(cutting(Gold, Topaz), None);
    assert!(abrasive_grams(Emery, Size::Medium) > abrasive_grams(DiamondDust, Size::Medium));
}

#[test]
fn faceting_drops_a_size_and_a_cabochon_keeps_it() {
    assert_eq!(cut_size(Size::Medium, Cut::Round), Size::Small);
    assert_eq!(cut_size(Size::Medium, Cut::Cabochon), Size::Medium);
    let mut rough = gem(Material::Topaz, Cut::Uncut, Size::Medium, 1);
    rough.quality = Some(Quality::Uncommon);
    let cut = cut_gem(&rough, Cut::Oval, Quality::Epic, Id::for_test(2)).unwrap();
    assert_eq!(cut.made.size, Size::Small);
    assert_eq!(cut.quality, Some(Quality::Uncommon), "the least of the two");
    assert!(is_cut(&cut));
    assert!(cut_gem(&rough, Cut::Uncut, Quality::Epic, Id::for_test(2)).is_none());
}

#[test]
fn a_gem_is_cut_at_a_lapidary_wheel_with_an_abrasive() {
    let rough = gem(Material::Ruby, Cut::Uncut, Size::Medium, 1);
    let emery = abrasive(Material::Emery);
    let steps = top(&[Tool::Lap, Tool::Burnisher]);
    let mut cutting_work = work(&steps, None);
    cutting_work.top = Some(&rough);
    cutting_work.abrasive = Some(&emery);
    cutting_work.cut = Some(Cut::Cabochon);
    assert_eq!(cutting_work.check(), Err(JewelRefused::NeedsLapidary));
    cutting_work.lapidary = true;
    let job = cutting_work.check().unwrap();
    assert!(matches!(
        job,
        JewelJob::Cut {
            cutting: Cutting::Slow,
            cut: Cut::Cabochon,
            ..
        }
    ));
    let slow = plan_jewellery(&cutting_work, &job, &Skills::default());
    let diamond = gem(Material::Diamond, Cut::Uncut, Size::Medium, 3);
    cutting_work.top = Some(&diamond);
    assert_eq!(cutting_work.check(), Err(JewelRefused::TooHard));
    let topaz = gem(Material::Topaz, Cut::Uncut, Size::Medium, 4);
    cutting_work.top = Some(&topaz);
    let normal = cutting_work.check().unwrap();
    let quick = plan_jewellery(&cutting_work, &normal, &Skills::default());
    assert!(
        quick.chance > slow.chance,
        "a slow cut halves the chance once more"
    );
    cutting_work.cut = None;
    assert_eq!(cutting_work.check(), Err(JewelRefused::NoCut));
    let stone = cut_stone(&cutting_work, &normal, Quality::Common, Id::for_test(5)).unwrap();
    assert_eq!(stone.made.size, Size::Medium, "a cabochon keeps its size");
}

#[test]
fn a_ring_is_cast_and_finished_in_one_row() {
    let gold = ingot(Material::Gold, 1);
    let stone = gem(Material::Topaz, Cut::Round, Size::Small, 2);
    let gems = [&stone];
    let request = RollRequest {
        profile: Some(Profile::Knife),
        surface: Some(Pattern::Engraved),
        settings: Some(1),
        ..RollRequest::NONE
    };
    let draft = Draft::new(ItemKind::Ring, Some(Size::Medium), request);
    let tools = [
        Tool::Crucible,
        Tool::Hammer,
        Tool::Blowpipe,
        Tool::Burnisher,
    ];
    let steps = top(&tools);
    let mut ring = work(&steps, Some(&draft));
    ring.top = Some(&gold);
    ring.gems = &gems;
    let job = ring.check().unwrap();
    let JewelJob::Make {
        finishing,
        metal,
        top: lane,
        ..
    } = &job
    else {
        panic!("{job:?}");
    };
    assert!(finishing);
    assert_eq!(*metal, Material::Gold);
    assert_eq!(*lane, Lane::Cast(Blank::RingBlank));
    let piece = Id::for_test(10);
    let used = uses(&ring, &job, piece).unwrap();
    assert!(used.top.is_some_and(|used| used.taken() > used.grams));
    let planned = plan_jewellery(&ring, &job, &Skills::default());
    let mut ids = stand_ins();
    let mut new_id = || ids();
    let done = (&planned.history, Quality::Common);
    let item = made_item(
        &ring,
        &job,
        &used,
        done,
        CreatureKind::Human,
        piece,
        None,
        &mut new_id,
    )
    .unwrap();
    let Some(ItemForm::Ring(form)) = &item.form else {
        panic!("a ring");
    };
    assert_eq!(form.metal, Material::Gold);
    assert_eq!(form.profile, Profile::Knife, "the Hammer decides it");
    assert_eq!(form.settings.len(), 1);
    assert_eq!(form.settings[0].gem.as_ref().map(|g| g.id), Some(stone.id));
}

#[test]
fn heat_and_the_crucible_first() {
    let gold = ingot(Material::Gold, 1);
    let draft = Draft::new(ItemKind::Ring, None, RollRequest::NONE);
    let steps = top(&[Tool::Crucible, Tool::Hammer]);
    let mut ring = work(&steps, Some(&draft));
    ring.top = Some(&gold);
    ring.heat = Heat {
        furnace: false,
        flame: true,
    };
    assert_eq!(ring.check(), Err(JewelRefused::NoHeat(Tool::Crucible)));
    ring.heat = HOT;
    assert!(ring.check().is_ok());
    let steps = top(&[Tool::Hammer, Tool::Crucible]);
    ring.steps = &steps;
    assert_eq!(ring.check(), Err(JewelRefused::CrucibleFirst));
    let steps = top(&[Tool::Crucible]);
    ring.steps = &steps;
    assert_eq!(ring.check(), Err(JewelRefused::MissingTool(Tool::Hammer)));
    let only_flame = Heat {
        furnace: false,
        flame: true,
    };
    assert!(only_flame.serves(Tool::Blowpipe));
}

pub(super) fn chain_and_pendant() -> Draft {
    let request = RollRequest {
        strand: Some(StrandKind::Chain),
        ornament: Some(OrnamentKind::Pendant),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Necklace, Some(Size::Medium), request)
}

#[test]
fn a_chain_and_pendant_join_into_a_necklace() {
    let draft = chain_and_pendant();
    let parts = Parts::of(&draft).unwrap();
    assert_eq!(parts.main, Main::Blank(Blank::Chain));
    assert_eq!(parts.extra, Some(Blank::Mount));
    let (a, b) = (ingot(Material::Silver, 1), ingot(Material::Silver, 2));
    let stone = gem(Material::Garnet, Cut::Cabochon, Size::Medium, 3);
    let gems = [&stone];
    let steps = vec![
        JewelStep::top(Tool::Crucible, None),
        JewelStep::top(Tool::DrawPlate, None),
        JewelStep::top(Tool::Pliers, None),
        JewelStep::bottom(Tool::Crucible, None),
        JewelStep::join(Tool::Blowpipe, None),
        JewelStep::top(Tool::Burnisher, None),
    ];
    let mut necklace = work(&steps, Some(&draft));
    necklace.top = Some(&a);
    necklace.bottom = Some(&b);
    necklace.gems = &gems;
    let job = necklace.check().unwrap();
    let piece = Id::for_test(10);
    let used = uses(&necklace, &job, piece).unwrap();
    assert!(used.top.is_some() && used.bottom.is_some());
    let mut ids = stand_ins();
    let mut new_id = || ids();
    let done = (&crate::craft::WorkHistory::default(), Quality::Common);
    let item = made_item(
        &necklace,
        &job,
        &used,
        done,
        CreatureKind::Human,
        piece,
        None,
        &mut new_id,
    )
    .unwrap();
    let Some(ItemForm::Necklace(form)) = &item.form else {
        panic!("a necklace");
    };
    assert!(matches!(form.strand, Strand::Chain { .. }));
    assert_eq!(form.settings[0].gem.as_ref().map(|g| g.id), Some(stone.id));
    // The rows' metals must match, and a join needs both.
    let gold = ingot(Material::Gold, 4);
    necklace.bottom = Some(&gold);
    assert_eq!(necklace.check(), Err(JewelRefused::MixedMetals));
    necklace.bottom = None;
    assert_eq!(necklace.check(), Err(JewelRefused::Bottom));
}

#[test]
fn a_blank_cast_alone_is_finished_later() {
    let draft = chain_and_pendant();
    let silver = ingot(Material::Silver, 1);
    let steps = top(&[Tool::Crucible, Tool::DrawPlate, Tool::Pliers]);
    let mut chain = work(&steps, Some(&draft));
    chain.top = Some(&silver);
    let job = chain.check().unwrap();
    assert!(matches!(
        job,
        JewelJob::Make {
            finishing: false,
            ..
        }
    ));
    let used = uses(&chain, &job, Id::for_test(10)).unwrap();
    let planned = plan_jewellery(&chain, &job, &Skills::default());
    let mut ids = stand_ins();
    let made = made_blanks(
        &chain,
        &job,
        &used,
        (&row_histories(&chain, &Skills::default()), Quality::Rare),
        Id::for_test(10),
        None,
        &mut || ids(),
    );
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].quality, Some(Quality::Rare));
    let blank = made[0].work().unwrap();
    assert_eq!(blank.materials, Quality::Common, "the ingot's");
    assert_eq!(blank.history, planned.history);
    assert_eq!(blank.rolls, Some(Id::for_test(10)), "as it was weighed");
    assert_eq!(blank.jewel, Some(Blank::Chain));
    assert_eq!(blank.name(), "Silver Chain");
    // A mount is cast alone, the top row empty.
    let silver_too = ingot(Material::Silver, 2);
    let steps = vec![JewelStep::bottom(Tool::Crucible, None)];
    let mut mount = work(&steps, Some(&draft));
    mount.bottom = Some(&silver_too);
    let job = mount.check().unwrap();
    assert!(matches!(
        job,
        JewelJob::Make {
            top: Lane::Empty,
            bottom: Lane::Cast(Blank::Mount),
            ..
        }
    ));
    // A blank put back in may not be cast again.
    let steps = top(&[Tool::Crucible]);
    chain.steps = &steps;
    chain.top = Some(&made[0]);
    assert_eq!(chain.check(), Err(JewelRefused::NotHere(Tool::Crucible)));
}

#[test]
fn a_cord_necklace_takes_the_cords_leather() {
    let request = RollRequest {
        strand: Some(StrandKind::Cord),
        ornament: Some(OrnamentKind::Charm),
        ..RollRequest::NONE
    };
    let draft = Draft::new(ItemKind::Necklace, Some(Size::Medium), request);
    let cord_ask = RollRequest {
        material: Some(Material::Suede),
        ..RollRequest::NONE
    };
    let cord = made(ItemKind::LeatherCord, cord_ask, None, 1);
    let copper = ingot(Material::Copper, 2);
    let steps = vec![
        JewelStep::bottom(Tool::Crucible, None),
        JewelStep::bottom(Tool::Graver, None),
        JewelStep::join(Tool::Pliers, None),
        JewelStep::top(Tool::Burnisher, None),
    ];
    let mut necklace = work(&steps, Some(&draft));
    necklace.top = Some(&cord);
    necklace.bottom = Some(&copper);
    let job = necklace.check().unwrap();
    let piece = Id::for_test(10);
    let used = uses(&necklace, &job, piece).unwrap();
    let mut ids = stand_ins();
    let done = (&crate::craft::WorkHistory::default(), Quality::Common);
    let item = made_item(
        &necklace,
        &job,
        &used,
        done,
        CreatureKind::Human,
        piece,
        None,
        &mut || ids(),
    )
    .unwrap();
    let Some(ItemForm::Necklace(form)) = &item.form else {
        panic!("a necklace");
    };
    assert!(matches!(
        form.strand,
        Strand::Cord {
            leather: Material::Suede,
            ..
        }
    ));
    assert_eq!(form.metal, Material::Copper);
}

#[test]
fn the_burnisher_alone_resets_gems() {
    let request = RollRequest {
        settings: Some(2),
        gem_material: Some(Material::Garnet),
        ..RollRequest::NONE
    };
    let ring = made(ItemKind::Ring, request, Some(Size::Medium), 1);
    let had = settings_of(&ring)
        .unwrap()
        .iter()
        .filter(|s| s.gem.is_some())
        .count();
    let stone = gem(Material::Topaz, Cut::Round, Size::Tiny, 2);
    let gems = [&stone];
    let steps = top(&[Tool::Burnisher]);
    let mut reset_work = work(&steps, None);
    reset_work.top = Some(&ring);
    reset_work.gems = &gems;
    assert_eq!(reset_work.check(), Ok(JewelJob::Reset));
    let (ring, old) = reset(&ring, &gems).unwrap();
    assert_eq!(old.len(), had);
    let set: Vec<_> = settings_of(&ring)
        .unwrap()
        .iter()
        .filter_map(|s| s.gem.as_ref())
        .collect();
    assert_eq!(set.len(), 1);
    assert_eq!(set[0].id, stone.id);
    let rough = gem(Material::Topaz, Cut::Uncut, Size::Tiny, 3);
    let rough_gems = [&rough];
    reset_work.gems = &rough_gems;
    assert_eq!(reset_work.check(), Err(JewelRefused::NotCut(0)));
}

#[test]
fn options_are_kept_only_by_their_tools() {
    let request = RollRequest {
        profile: Some(Profile::Square),
        surface: Some(Pattern::Twisted),
        ..RollRequest::NONE
    };
    let ring = Draft::new(ItemKind::Ring, None, request);
    let parts = Parts::of(&ring).unwrap();
    let kept = request_for(&ring, &parts, &[Tool::Crucible, Tool::Pliers], 0);
    assert_eq!(kept.profile, None, "no Hammer");
    assert_eq!(kept.surface, Some(Pattern::Twisted));
    assert_eq!(kept.settings, Some(0), "no Blowpipe, no settings");
    let kept = request_for(&ring, &parts, &[Tool::Hammer, Tool::Blowpipe], 2);
    assert_eq!(kept.profile, Some(Profile::Square));
    assert_eq!(kept.surface, None, "twisted by the Pliers");
    assert_eq!(kept.settings, Some(2), "one for each gem");
    let torc = RollRequest {
        strand: Some(StrandKind::Torc),
        torc_ends: Some(TorcEnd::Beast),
        ..RollRequest::NONE
    };
    let torc = Draft::new(ItemKind::Necklace, None, torc);
    let parts = Parts::of(&torc).unwrap();
    assert_eq!(
        request_for(&torc, &parts, &[Tool::Hammer], 0).torc_ends,
        None
    );
    let both = [Tool::Hammer, Tool::Graver];
    assert_eq!(
        request_for(&torc, &parts, &both, 0).torc_ends,
        Some(TorcEnd::Beast)
    );
}

#[test]
fn steps_take_less_with_skill_and_a_chain_longer() {
    let steps = top(&[Tool::Crucible, Tool::Pliers]);
    let skills = Skills::default();
    let plain = run_seconds(&steps, false, None, &skills);
    assert!(run_seconds(&steps, true, None, &skills) > plain);
    assert_eq!(waste_percent(&[Tool::Crucible, Tool::Graver]), 4);
}
