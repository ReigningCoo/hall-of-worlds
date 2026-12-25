use shared::creature::CreatureKind;
use shared::item::{ItemKind, Quality};
use shared::protocol::{ClientMessage, DevGive, SavedAreaAsk, SavedAreaNews, ServerMessage};
use shared::saved_area::SavedArea;
use shared::site::{DevArea, DevLayout, DevMobs};

use super::{capture, key_of, read, write};
use crate::connections::tests::TestClient;
use crate::quests::HeldClock;
use crate::storage::SiteId;
use crate::storage::tests::TestFolder;

/// In a Dev Area with three wolves and a dropped loaf, Saved Areas kept in
/// `folder`.
fn in_an_area(folder: &TestFolder) -> TestClient {
    let mut test = TestClient::new();
    test.world.saved_areas.use_folder(folder.0.clone());
    let wolves = DevMobs::Kind {
        kind: CreatureKind::Wolf,
        count: 3,
    };
    let area = DevArea {
        size: 32,
        layout: DevLayout::Moat,
        mobs: wolves,
        seed: 4,
    };
    test.send(&[ClientMessage::DevGenerateArea(area)]);
    test.send(&[give(ItemKind::Bread, 2)]);
    let loaf = test.client.inventory.items.iter();
    let loaf = loaf.map(|placed| placed.item.id).next().expect("bread");
    test.send(&[ClientMessage::DropItem { item: loaf }]);
    test
}

fn give(kind: ItemKind, count: u32) -> ClientMessage {
    ClientMessage::DevGiveItem(DevGive {
        kind,
        size: None,
        magical: false,
        quality: Quality::Common,
        set: false,
        favour: None,
        seed: Some(1),
        count,
        identical: true,
        request: shared::item_form::RollRequest::NONE,
        herb: None,
        to: None,
    })
}

fn save(test: &mut TestClient, name: &str, overwrite: bool) -> Vec<ServerMessage> {
    let name = name.to_owned();
    let size = 0;
    let ask = SavedAreaAsk::Save {
        name,
        size,
        overwrite,
    };
    test.send(&[ClientMessage::DevSavedArea(ask)])
}

fn enter(test: &mut TestClient, name: &str, mobs: DevMobs) -> Vec<ServerMessage> {
    let ask = SavedAreaAsk::Enter {
        name: name.to_owned(),
        mobs,
    };
    test.send(&[ClientMessage::DevSavedArea(ask)])
}

fn news(answers: &[ServerMessage]) -> Vec<SavedAreaNews> {
    (answers.iter())
        .filter_map(|answer| match answer {
            ServerMessage::SavedArea(news) => Some(news.clone()),
            _ => None,
        })
        .collect()
}

fn refused(answers: &[ServerMessage]) -> bool {
    (news(answers).iter()).any(|news| matches!(news, SavedAreaNews::Refused(_)))
}

#[test]
fn a_saved_area_loads_with_the_same_cells_things_and_mobs() {
    // The loaf ages by the second: held still, it is exactly as saved.
    let _clock = HeldClock::at(1_800_000_000);
    let folder = TestFolder::new();
    let mut test = in_an_area(&folder);
    let answers = save(&mut test, "moat", false);
    let told = news(&answers);
    assert!(
        matches!(&told[0], SavedAreaNews::Saved { mobs: 3, .. }),
        "{told:?}"
    );
    let saved = read(&folder.0, "moat").unwrap();
    assert_eq!(saved.levels[0].things.ground.len(), 1, "the loaf");
    enter(&mut test, "moat", DevMobs::Default);
    let visit = test.client.visit.as_ref().expect("in it");
    assert_eq!(visit.id, SiteId::Saved(key_of("moat")));
    let again = capture(&test.client, &mut test.world, "again", 0).unwrap();
    assert_eq!(again.levels, saved.levels);
}

#[test]
fn nothing_ages_in_its_file() {
    const MONTH: i64 = 30 * 24 * 60 * 60;
    let clock = HeldClock::at(1_800_000_000);
    let folder = TestFolder::new();
    let mut test = in_an_area(&folder);
    // A loaf is rotten in five days: a while on the ground, then a month in
    // the file.
    clock.pass(1000);
    save(&mut test, "moat", false);
    clock.pass(MONTH);
    enter(&mut test, "moat", DevMobs::Default);
    let again = capture(&test.client, &mut test.world, "again", 0).unwrap();
    let bags = again.levels[0].things.ground.values();
    let loaf = bags.flatten().next().expect("the loaf");
    assert_eq!(loaf.kind, ItemKind::Bread, "not rotten");
    assert!(loaf.condition.now > 9_900, "{:?}", loaf.condition);
    assert!(loaf.decay.part > 0 || loaf.condition.now < 10_000, "aged");
}

#[test]
fn playing_in_one_and_leaving_leaves_its_file_as_it_was() {
    let folder = TestFolder::new();
    let mut test = in_an_area(&folder);
    save(&mut test, "moat", false);
    let path = folder.0.join("moat.ron");
    let before = std::fs::read_to_string(&path).unwrap();
    enter(&mut test, "moat", DevMobs::Default);
    test.send(&[give(ItemKind::Bread, 1)]);
    let loaf = test.client.inventory.items.first().unwrap().item.id;
    test.send(&[ClientMessage::DropItem { item: loaf }]);
    test.send(&[ClientMessage::UseExit]);
    test.world.save_sites();
    assert!(test.client.visit.is_none(), "back on the world map");
    let id = SiteId::Saved(key_of("moat"));
    assert!(!test.world.sites.contains_key(&id), "forgotten");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn a_file_is_saved_over_only_when_asked() {
    let folder = TestFolder::new();
    let mut test = in_an_area(&folder);
    assert!(!refused(&save(&mut test, "moat", false)));
    assert!(refused(&save(&mut test, "moat", false)));
    assert!(!refused(&save(&mut test, "moat", true)));
}

#[test]
fn a_file_edited_by_hand_is_read_again_on_entering() {
    let folder = TestFolder::new();
    let mut test = in_an_area(&folder);
    save(&mut test, "moat", false);
    enter(&mut test, "moat", DevMobs::Default);
    let place = test.client.visit.as_ref().unwrap().population();
    assert_eq!(test.world.populations.0[&place].mobs.len(), 3);
    let mut area: SavedArea = read(&folder.0, "moat").unwrap();
    area.levels[0].mobs.truncate(1);
    write(&folder.0, &area, true).unwrap();
    enter(&mut test, "moat", DevMobs::Default);
    let place = test.client.visit.as_ref().unwrap().population();
    assert_eq!(test.world.populations.0[&place].mobs.len(), 1);
}

#[test]
fn bad_names_and_missing_files_are_refused() {
    let folder = TestFolder::new();
    let mut test = in_an_area(&folder);
    assert!(refused(&save(&mut test, "../up", false)));
    assert!(refused(&enter(&mut test, "nothing", DevMobs::Default)));
    assert!(test.client.visit.is_some(), "still where they were");
}

/// Dev Area's panel asks for the list wherever it opens, so asking alone is
/// never refused; saving and entering are only for the game's own player.
#[test]
fn others_see_none_and_can_neither_save_nor_enter() {
    let folder = TestFolder::new();
    let mut test = in_an_area(&folder);
    assert!(!refused(&save(&mut test, "moat", false)));
    let list = [ClientMessage::DevSavedArea(SavedAreaAsk::List)];
    let own = news(&test.send(&list));
    assert!(matches!(&own[..], [SavedAreaNews::List(areas)] if areas.len() == 1));
    test.client.host = false;
    let others = news(&test.send(&list));
    assert!(matches!(&others[..], [SavedAreaNews::List(areas)] if areas.is_empty()));
    assert!(refused(&save(&mut test, "other", false)));
    assert!(refused(&enter(&mut test, "moat", DevMobs::Default)));
}
