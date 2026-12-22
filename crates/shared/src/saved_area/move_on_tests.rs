use super::{SavedArea, SavedLevel};
use crate::cask::{CaskForm, CaskSize};
use crate::cask_rack::{CaskRack, RackCasks};
use crate::chest::{Chest, Storage, Stored};
use crate::id::Id;
use crate::item::{Item, ItemKind, Placed, Quality, Rotation};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::poi::PoiKind;
use crate::spot::Spot;
use crate::trap::{Device, SetTrap, TrapAt, TrapPiece};

const SAVED: u64 = 1_800_000_000;
const YEAR: u64 = 365 * 24 * 60 * 60;

/// A loaf put down 100 s before saving.
fn loaf(n: u128) -> Item {
    let mut loaf = Item::new(Id::for_test(n), ItemKind::Bread);
    loaf.lay_decay_down(SAVED - 100);
    loaf
}

/// A loaf on the ground by a bag with another inside, one in a chest, a cask
/// on a rack and a player's trap.
fn area() -> SavedArea {
    let mut level = SavedLevel::default();
    let things = &mut level.things;
    let mut bag = Item::new(Id::for_test(2), ItemKind::Bag);
    let placed = |item| Placed {
        item,
        x: 0,
        y: 0,
        rotation: Rotation::None,
    };
    bag.contents.push(placed(loaf(3)));
    let ground = vec![loaf(1), bag];
    things.ground.insert(Spot::middle_of((1, 1)), ground);
    let mut chest = Stored::new(Storage::Chest(Chest::Small));
    chest.items.push(placed(loaf(4)));
    things.stores.insert((2, 2), chest);
    let rack = CaskRack {
        size: CaskSize::Pin,
        length: 1,
    };
    let form = CaskForm::new(rack.size, Material::Oak);
    let mut cask = Item {
        form: Some(ItemForm::Cask(form)),
        ..Item::new(Id::for_test(5), ItemKind::Cask)
    };
    cask.lay_casks_down(SAVED - 100);
    let mut casks = RackCasks::new(rack);
    casks.put(cask).expect("fits");
    things.racks.insert((3, 3), casks);
    let piece = TrapPiece::Device(Device::Snare);
    let at = TrapAt::Cell { x: 4, y: 4 };
    let id = Id::for_test(6);
    let trap = SetTrap::own(id, piece, at, Quality::Common, id, SAVED);
    things.traps.push(trap);
    let mut area = SavedArea::new("test", PoiKind::Castle);
    area.levels.push(level);
    area
}

/// When each thing in `area` was put down, and when its trap goes.
fn times(area: &SavedArea) -> Vec<Option<u64>> {
    let things = &area.levels[0].things;
    let ground = &things.ground[&Spot::middle_of((1, 1))];
    let cask = things.racks[&(3, 3)].items().next().unwrap();
    vec![
        ground[0].decay.lying_since,
        ground[1].contents[0].item.decay.lying_since,
        things.stores[&(2, 2)].items[0].item.decay.lying_since,
        cask.cask().unwrap().time.lying_since,
        things.traps[0].expires,
    ]
}

#[test]
fn everything_lying_moves_on_by_the_time_since_saving() {
    let mut area = area();
    area.saved_at = Some(SAVED);
    let before = times(&area);
    assert!(before.iter().all(Option::is_some), "{before:?}");
    area.move_on_to(SAVED + YEAR);
    let later: Vec<_> = before.iter().map(|at| at.map(|at| at + YEAR)).collect();
    assert_eq!(times(&area), later);
    assert_eq!(area.saved_at, Some(SAVED + YEAR));
}

#[test]
fn nothing_moves_without_when_it_was_saved_or_before_then() {
    let mut unsaid = area();
    unsaid.move_on_to(SAVED + YEAR);
    assert_eq!(unsaid, area());
    let mut saved = area();
    saved.saved_at = Some(SAVED);
    let was = saved.clone();
    saved.move_on_to(SAVED - YEAR);
    assert_eq!(saved, was, "a clock put back");
}
