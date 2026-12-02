//! Woodwork's processing, blanks and seasoning (woodwork plan PR 2).

use super::*;
use crate::id::{Id, stand_ins};
use crate::item::{Item, MadeAt, Quality};
use crate::material::Material;
use crate::woodcutting::new_log;
use crate::world::WorldId;

fn felled_on(day: u64) -> Option<MadeAt> {
    Some(MadeAt {
        world: WorldId(uuid::Uuid::nil()),
        minute: day * DAY_MINUTES + 5,
    })
}

fn piece(blank: Blank, green_day: Option<u64>, grams: u32) -> Item {
    let cut = WoodCut { blank, green_day };
    new_wood_piece(
        Material::Ash,
        cut,
        grams,
        Quality::Common,
        Id::for_test(9),
        None,
    )
}

#[test]
fn wood_seasons_by_its_thickness() {
    assert_eq!(season_days(Blank::Board.thickness_mm()), 5);
    assert_eq!(season_days(Blank::Stave.thickness_mm()), 8);
    assert_eq!(season_days(LOG_MM), 60);
    let log = new_log(Material::Oak, Id::for_test(1), felled_on(10));
    assert!(log.is_green_wood(10) && log.is_green_wood(69));
    assert!(!log.is_green_wood(70), "seasoned after 60 days");
    let given = new_log(Material::Oak, Id::for_test(2), None);
    assert!(!given.is_green_wood(0), "no day: seasoned");
    let stave = piece(Blank::Stave, Some(3), 2000);
    assert!(stave.is_green_wood(10) && !stave.is_green_wood(11));
}

#[test]
fn cuts_are_named_and_shop_planks_are_seasoned_boards() {
    assert_eq!(piece(Blank::Stave, None, 2000).name(), "Ash Stave");
    assert_eq!(piece(Blank::Shaft, None, 500).name(), "Ash Shaft");
    assert_eq!(piece(Blank::Board, None, 3000).name(), "Ash Plank");
    let shop = crate::stock::dev_stock(crate::stock::Stock::Plank, Some(Material::Oak), {
        crate::rng::Seed::new(1)
    })
    .unwrap();
    assert_eq!(shop.wood, None);
    let plank = crate::stock::new_item(shop, Quality::Common, Id::for_test(3), None);
    assert_eq!(plank.wood_cut(), Some(WoodCut::default()));
    assert!(!plank.is_green_wood(0) && plank.wood_cut().unwrap().blank == Blank::Board);
}

#[test]
fn sawing_keeps_more_by_skill_and_the_rest_is_kindling() {
    let log = new_log(Material::Oak, Id::for_test(1), None);
    assert_eq!(
        processing(Tool::Saw, &log, Blank::Board),
        Ok(Processing::Saw)
    );
    let done = process(Processing::Saw, &log, 0, 0, None, &mut stand_ins()).unwrap();
    // 60% of 63 kg: twelve 3 kg boards and one of 1.8 kg.
    let grams: Vec<u32> = done
        .pieces
        .iter()
        .map(|p| p.stock().unwrap().grams)
        .collect();
    assert_eq!(grams.len(), 13);
    assert_eq!(grams.iter().sum::<u32>(), 37_800);
    assert!(done.pieces.iter().all(|p| p.name() == "Oak Plank"));
    assert_eq!(done.kindling.as_ref().map(|k| k.count), Some(25));
    let skilled = process(Processing::Saw, &log, 4, 0, None, &mut stand_ins()).unwrap();
    let kept: u32 = skilled.pieces.iter().map(|p| p.own_weight()).sum();
    assert_eq!(kept, 63_000 * 80 / 100);
}

#[test]
fn green_logs_rive_better_and_stay_green() {
    let green = new_log(Material::Oak, Id::for_test(1), felled_on(4));
    let seasoned = new_log(Material::Oak, Id::for_test(2), None);
    let rive = processing(Tool::Froe, &green, Blank::Billet).unwrap();
    assert_eq!(rive, Processing::Rive(Blank::Billet));
    let weigh = |done: &Processed| done.pieces.iter().map(|p| p.own_weight()).sum::<u32>();
    let a = process(rive, &green, 0, 4, None, &mut stand_ins()).unwrap();
    let b = process(rive, &seasoned, 0, 4, None, &mut stand_ins()).unwrap();
    assert_eq!(
        (weigh(&a), weigh(&b)),
        (63_000 * 65 / 100, 63_000 * 60 / 100)
    );
    let cut = a.pieces[0].wood_cut().unwrap();
    assert_eq!((cut.blank, cut.green_day), (Blank::Billet, Some(4)));
    assert_eq!(b.pieces[0].wood_cut().unwrap().green_day, None);
    // Riving asked for a Board makes Staves.
    let staves = processing(Tool::Froe, &green, Blank::Board).unwrap();
    assert_eq!(staves.makes(), Blank::Stave);
}

#[test]
fn only_staves_and_billets_shave_into_shafts() {
    let stave = piece(Blank::Stave, None, 2000);
    assert_eq!(
        processing(Tool::Drawknife, &stave, Blank::Board),
        Ok(Processing::Shave)
    );
    let board = piece(Blank::Board, None, 3000);
    let refused = Err(ProcessRefused::WrongInput);
    assert_eq!(processing(Tool::Drawknife, &board, Blank::Board), refused);
    assert_eq!(processing(Tool::Saw, &stave, Blank::Board), refused);
    let log = new_log(Material::Oak, Id::for_test(1), None);
    let none = Err(ProcessRefused::NotProcessing);
    assert_eq!(processing(Tool::Mallet, &log, Blank::Board), none);
    let done = process(Processing::Shave, &stave, 0, 0, None, &mut stand_ins()).unwrap();
    let grams: Vec<u32> = done.pieces.iter().map(|p| p.own_weight()).collect();
    assert_eq!(grams, vec![500, 500, 200]);
    assert_eq!(done.kindling, None, "800 g is no whole piece");
}

#[test]
fn pieces_are_cut_at_their_usual_weight() {
    assert_eq!(piece_grams(Blank::Stave, 4500), vec![2000, 2000, 500]);
    assert_eq!(piece_grams(Blank::Stave, 4050), vec![2000, 2000]);
    assert_eq!(kindling_pieces(2999), 2);
}
