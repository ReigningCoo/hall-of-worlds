//! What a failed glassblowing or pottery run gives back: half of each thing
//! it uses, rounded down (`take::spent`).

use shared::glassblowing::{GlassJob, GlassblowingOrder, Glassworks};
use shared::id::{Id, stand_ins};
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::RollRequest;
use shared::material::Material;
use shared::pottery::{PotJob, Potshop, PotteryOrder, Tool};
use shared::protocol::Crafted;
use shared::stock::{Stock, StockForm, new_item};
use shared::vessel::VesselKind;

use super::take::spent;
use super::{glass_land, pottery_land};
use crate::connections::tests::TestClient;

/// A chance roll no run succeeds with.
const FAILS: (u32, u32) = (u32::MAX, 0);

const CLAY: u128 = 60;

fn give(test: &mut TestClient, item: Item) {
    let given = (test.client.inventory).give(item, StackLimits::NONE, &mut stand_ins());
    assert!(given.is_ok());
}

fn counted(kind: ItemKind, count: u32, id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.count = count;
    item
}

fn clay(grams: u32) -> Item {
    let form = StockForm {
        stock: Stock::Clay,
        material: Material::Earthenware,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(CLAY), None)
}

#[test]
fn a_failure_uses_what_is_left_once_half_rounded_down_is_given_back() {
    let given_back = |amount| amount - spent(amount, true);
    assert_eq!([0, 1, 2, 3, 7].map(given_back), [0, 0, 1, 1, 3]);
    assert_eq!(spent(7, false), 7);
}

#[test]
fn a_failed_melt_gives_back_half_of_each() {
    let mut test = TestClient::new();
    give(&mut test, counted(ItemKind::Sand, 4, 50));
    give(&mut test, counted(ItemKind::Soda, 4, 51));
    give(&mut test, counted(ItemKind::Lime, 4, 52));
    give(&mut test, counted(ItemKind::GlassPot, 1, 53));
    let order = GlassblowingOrder {
        job: GlassJob::Melt {
            sand: 4,
            lime: 4,
            flux: Some(Id::for_test(51)),
            cullet: Vec::new(),
            colourant: None,
        },
        bench: None,
        count: 1,
    };
    let works = Glassworks {
        bench: None,
        town: true,
        lit: false,
    };
    let checked = (test.client.inventory)
        .check_glassblowing(&order, &works, &test.client.sheet.skills)
        .expect("can be melted");
    let made = glass_land::land_checked(&mut test.client, &mut test.world, &checked, FAILS);
    assert!(matches!(made, Some(Crafted::Failed)));
    for kind in [ItemKind::Sand, ItemKind::Soda, ItemKind::Lime] {
        assert_eq!(test.client.inventory.count_of(kind), 2, "{kind:?}");
    }
}

#[test]
fn a_failed_throwing_gives_back_half_the_clay_as_the_piece_it_was() {
    let grams_after = |roll| {
        let mut test = TestClient::new();
        give(&mut test, clay(5000));
        let request = RollRequest {
            vessel: Some(VesselKind::Cup),
            ..RollRequest::NONE
        };
        let order = PotteryOrder {
            draft: shared::craft::Draft::new(ItemKind::Vessel, None, request),
            steps: vec![Tool::Wheel],
            job: PotJob::Form {
                clay: Id::for_test(CLAY),
                sand: 0,
                grog: 0,
            },
            bench: None,
            count: 1,
        };
        let shop = Potshop {
            bench: None,
            wheel: true,
            kiln: false,
            lit: true,
            town: true,
        };
        let checked = (test.client.inventory)
            .check_pottery(&order, &shop, &test.client.sheet.skills)
            .expect("can be thrown");
        let made = pottery_land::land_checked(&mut test.client, &mut test.world, &checked, roll);
        let failed = matches!(made, Some(Crafted::Failed));
        let left = test.client.inventory.find(Id::for_test(CLAY));
        (failed, left.unwrap().stock().unwrap().grams)
    };
    let (failed, made) = grams_after((0, 0));
    assert!(!failed);
    let (failed, kept) = grams_after(FAILS);
    assert!(failed);
    let used = 5000 - made;
    assert_eq!(kept, 5000 - used + used / 2);
}
