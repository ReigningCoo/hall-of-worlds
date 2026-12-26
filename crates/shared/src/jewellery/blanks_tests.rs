//! Blanks made in one go or several: each keeps its own row's work, a ready
//! one is worked again only by a tool new to it, and none is finished into
//! more metal than it holds.

use super::rules_tests::{chain_and_pendant, gem, ingot, top, work};
use super::*;
use crate::craft::{Draft, WorkHistory};
use crate::creature::{CreatureKind, Size};
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Cut, NecklaceLength, OrnamentKind, RollRequest, StrandKind, Thickness};
use crate::material::Material;
use crate::skill::Skills;

const CHAIN_TOOLS: [Tool; 3] = [Tool::Crucible, Tool::DrawPlate, Tool::Pliers];

/// What a making that stops short gives.
fn blanks(work: &JewelWork) -> Vec<Item> {
    let job = work.check().unwrap();
    let rolls = Id::for_test(10);
    let used = uses(work, &job, rolls).unwrap();
    let done = (&row_histories(work, &Skills::default()), Quality::Legendary);
    let mut ids = stand_ins();
    made_blanks(work, &job, &used, done, rolls, None, &mut || ids())
}

fn history(piece: &Item) -> &WorkHistory {
    &piece.work().unwrap().history
}

fn chain(thickness: Thickness, length: NecklaceLength) -> Draft {
    let request = RollRequest {
        strand: Some(StrandKind::Chain),
        thickness: Some(thickness),
        length: Some(length),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Necklace, Some(Size::Medium), request)
}

#[test]
fn blanks_cast_together_keep_only_their_own_rows_work() {
    let draft = chain_and_pendant();
    let (a, b) = (ingot(Material::Silver, 1), ingot(Material::Silver, 2));
    let mut steps = top(&CHAIN_TOOLS);
    steps.push(JewelStep::bottom(Tool::Crucible, None));
    let mut both = work(&steps, Some(&draft));
    (both.top, both.bottom) = (Some(&a), Some(&b));
    let together = blanks(&both);
    let steps = top(&CHAIN_TOOLS);
    let mut alone = work(&steps, Some(&draft));
    alone.top = Some(&a);
    let steps = [JewelStep::bottom(Tool::Crucible, None)];
    let mut mount = work(&steps, Some(&draft));
    mount.bottom = Some(&b);
    assert_eq!(history(&together[0]), history(&blanks(&alone)[0]));
    assert_eq!(history(&together[1]), history(&blanks(&mount)[0]));
    assert_eq!(together[1].work().unwrap().materials, Quality::Common);
}

#[test]
fn a_ready_blank_is_worked_again_only_by_a_tool_new_to_it() {
    let draft = Draft::new(ItemKind::Ring, Some(Size::Medium), RollRequest::NONE);
    let gold = ingot(Material::Gold, 1);
    let steps = top(&[Tool::Crucible, Tool::Hammer]);
    let mut ring = work(&steps, Some(&draft));
    ring.top = Some(&gold);
    let blank = blanks(&ring).remove(0);
    let again = |blank: &Item, tools: &[Tool]| {
        let steps = top(tools);
        let mut ring = work(&steps, Some(&draft));
        ring.top = Some(blank);
        ring.check().map(|_| blanks(&ring).remove(0))
    };
    let refused = |tool| Err(JewelRefused::Reworked(tool));
    assert_eq!(again(&blank, &[Tool::Hammer]), refused(Tool::Hammer));
    let twice = [Tool::Graver, Tool::Graver];
    assert_eq!(again(&blank, &twice), refused(Tool::Graver));
    let engraved = again(&blank, &[Tool::Graver]).unwrap();
    assert_eq!(history(&engraved).steps, 3);
    assert_eq!(again(&engraved, &[Tool::Graver]), refused(Tool::Graver));
    // Finishing it may use a tool again.
    let steps = top(&[Tool::Graver, Tool::Burnisher]);
    let mut finished = work(&steps, Some(&draft));
    finished.top = Some(&engraved);
    assert!(finished.check().is_ok());
}

#[test]
fn a_chain_is_finished_only_into_what_it_has_the_metal_for() {
    let fine = chain(Thickness::Fine, NecklaceLength::Choker);
    let gold = ingot(Material::Gold, 1);
    let steps = top(&CHAIN_TOOLS);
    let mut cast = work(&steps, Some(&fine));
    cast.top = Some(&gold);
    let blank = blanks(&cast).remove(0);
    let steps = top(&[Tool::Burnisher]);
    let finish = |draft: &Draft| {
        let mut chain = work(&steps, Some(draft));
        chain.top = Some(&blank);
        let job = chain.check().unwrap();
        uses(&chain, &job, blank.rolls_from()).map(|_| ())
    };
    assert_eq!(finish(&fine), Ok(()));
    let heavy = chain(Thickness::Heavy, NecklaceLength::Long);
    assert_eq!(finish(&heavy), Err(JewelRefused::TooLittleMetal));
}

/// A fine choker with stations, this many if asked.
fn stations(settings: Option<u8>) -> Draft {
    let mut draft = chain(Thickness::Fine, NecklaceLength::Choker);
    draft.request.ornament = Some(OrnamentKind::Stations);
    draft.request.settings = settings;
    draft
}

#[test]
fn a_chain_is_cast_with_its_stations_settings() {
    let draft = stations(Some(3));
    let gold = ingot(Material::Gold, 1);
    let mut tools = CHAIN_TOOLS.to_vec();
    tools.extend([Tool::Blowpipe, Tool::Burnisher]);
    let steps = top(&tools);
    let mut necklace = work(&steps, Some(&draft));
    necklace.top = Some(&gold);
    let job = necklace.check().unwrap();
    let rolls = Id::for_test(10);
    let used = uses(&necklace, &job, rolls).unwrap();
    let done = (&WorkHistory::default(), Quality::Common);
    let human = CreatureKind::Human;
    let ids = &mut stand_ins();
    let made = made_item(&necklace, &job, &used, done, human, rolls, None, ids).unwrap();
    assert_eq!(settings_of(&made).unwrap().len(), 3);
    assert_eq!(used.top.unwrap().grams, made.own_weight());
}

#[test]
fn a_chain_cast_for_stations_has_metal_for_any_number_of_them() {
    let gold = ingot(Material::Gold, 1);
    let steps = top(&CHAIN_TOOLS);
    let cast = |draft: &Draft| {
        let mut cast = work(&steps, Some(draft));
        cast.top = Some(&gold);
        blanks(&cast).remove(0)
    };
    let stones: Vec<Item> = (20..27)
        .map(|id| gem(Material::Garnet, Cut::Cabochon, Size::Tiny, id))
        .collect();
    let steps = top(&[Tool::Blowpipe, Tool::Burnisher]);
    let finish = |blank: &Item, count: usize| {
        let draft = stations(None);
        let gems: Vec<&Item> = stones[..count].iter().collect();
        let mut necklace = work(&steps, Some(&draft));
        (necklace.top, necklace.gems) = (Some(blank), &gems);
        let job = necklace.check().unwrap();
        uses(&necklace, &job, blank.rolls_from()).map(|_| ())
    };
    let ready = cast(&stations(None));
    for count in [0, 3, 5, 7] {
        assert_eq!(finish(&ready, count), Ok(()), "{count} gems");
    }
    // One cast plain hasn't the metal for settings.
    let plain = cast(&chain(Thickness::Fine, NecklaceLength::Choker));
    assert_eq!(finish(&plain, 3), Err(JewelRefused::TooLittleMetal));
}
