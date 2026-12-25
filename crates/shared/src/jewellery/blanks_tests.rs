//! Blanks made in one go or several: each keeps its own row's work, a ready
//! one is worked again only by a tool new to it, and none is finished into
//! more metal than it holds.

use super::rules_tests::{chain_and_pendant, ingot, top, work};
use super::*;
use crate::craft::{Draft, WorkHistory};
use crate::creature::Size;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{NecklaceLength, RollRequest, StrandKind, Thickness};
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
