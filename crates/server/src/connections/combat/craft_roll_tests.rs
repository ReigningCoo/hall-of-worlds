//! A craft's run that begins makes what it said it would: whatever the piece
//! of material and however little of it, the check before a run and the
//! making when it lands weigh the same thing. Each craft is tried with many
//! pieces of about the weight it needs.

use std::ops::RangeInclusive;

use shared::cask::Toast;
use shared::craft::Draft;
use shared::crafting_bench::{Craft, new_tool};
use shared::creature::Size;
use shared::energy::Energy;
use shared::glass::GlassColour;
use shared::glassblowing::{GlassJob, GlassblowingOrder, Tool as GlassTool, glass_piece};
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{OrnamentKind, RollRequest, StrandKind};
use shared::jewellery::{JewelleryOrder, Row, Tool as JewelTool};
use shared::leatherwork::{LeatherJob, LeatherworkOrder, Tool as LeatherTool};
use shared::material::Material;
use shared::pottery::{PotJob, PotteryOrder, Tool as PotTool};
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::smithing::{SmithWork, Step};
use shared::stock::{Stock, StockForm};
use shared::tailoring::{TailorJob, TailoringOrder, Tool as TailorTool};
use shared::vessel::VesselKind;
use shared::woodwork::{Blank, Tool as WoodTool, WoodCut, WoodworkOrder, Work, new_wood_piece};

use super::tests::{received, run};
use super::{
    fell_tree_tests, glass_pottery_tests, jewellery_tests, leatherwork_tests, smith_tests,
};
use super::{tailor_tests, woodwork_tests};
use crate::connections::tests::TestClient;

/// How many of a craft's tries were begun, and how many refused.
#[derive(Debug, Default)]
struct Tried {
    begun: u32,
    refused: u32,
    /// What the runs made.
    made: Vec<Item>,
}

/// Tries `ask` with 200 pieces weighing from one end of `grams` to the other,
/// each a new one: every run begun must make something, or fail by chance.
fn tries(
    test: &mut TestClient,
    grams: RangeInclusive<u32>,
    piece: impl Fn(u32, u128) -> Item,
    ask: impl Fn(Id) -> ClientMessage,
) -> Tried {
    let mut tried = Tried::default();
    let carried = test.client.inventory.clone();
    let (least, most) = grams.into_inner();
    for n in 0..200 {
        let grams = least + (most - least) * n / 199;
        let id = 1000 + u128::from(n);
        test.client.inventory = carried.clone();
        test.client.energy = Energy::default();
        glass_pottery_tests::give(test, piece(grams, id));
        test.send(&[ask(Id::for_test(id))]);
        received(test);
        let now = test.world.action_clock.ticks();
        let Some(pending) = test.client.fight.pending.as_mut() else {
            tried.refused += 1;
            continue;
        };
        tried.begun += 1;
        pending.lands_at = now + 1;
        run(test, 1, false);
        let landed = (received(test).into_iter())
            .find_map(|message| match message {
                ServerMessage::AbilityLanded { landed, .. } => Some(landed),
                _ => None,
            })
            .expect("the run lands");
        assert!(
            !matches!(landed, Landed::Fizzled),
            "begun with {grams} g (piece {n}), then nothing"
        );
        let made = test.client.inventory.items.iter();
        let made = made.filter(|placed| placed.item.id != Id::for_test(id));
        let made = made.filter(|placed| carried.find(placed.item.id).is_none());
        tried.made.extend(made.map(|placed| placed.item.clone()));
    }
    test.client.inventory = carried;
    tried
}

/// The same, asserting that some pieces were enough and some too little.
fn tries_near(
    test: &mut TestClient,
    grams: RangeInclusive<u32>,
    piece: impl Fn(u32, u128) -> Item,
    ask: impl Fn(Id) -> ClientMessage,
) {
    let tried = tries(test, grams, piece, ask);
    let (begun, refused) = (tried.begun, tried.refused);
    assert!(begun > 5 && refused > 5, "{begun} begun, {refused} refused");
}

fn common(id: u128, kind: ItemKind) -> Item {
    new_tool(Id::for_test(id), kind, Quality::Common)
}

fn any(kind: ItemKind) -> Draft {
    Draft::new(kind, None, RollRequest::NONE)
}

#[test]
fn a_blank_begun_is_shaped() {
    let mut test = smith_tests::at_a_forge();
    smith_tests::light(&mut test);
    smith_tests::give(&mut test, smith_tests::tool(63, ItemKind::SwageBlock));
    let ingot = |grams, id| smith_tests::ingot(Material::Iron, grams, id);
    tries_near(&mut test, 900..=2400, ingot, |ingot| {
        let draft = any(ItemKind::Longsword);
        let steps = [Step::Forge, Step::Swage];
        ClientMessage::Smith(smith_tests::order(
            &steps,
            SmithWork::Shape { ingot, draft },
        ))
    });
}

#[test]
fn clothes_begun_are_sewn() {
    let mut test = tailor_tests::in_a_workshop(None);
    let thread = tailor_tests::plain(Stock::Thread, Material::Linen, 200);
    for item in [
        common(90, ItemKind::Shears),
        common(91, ItemKind::Needle),
        tailor_tests::stock(thread, 93),
    ] {
        glass_pottery_tests::give(&mut test, item);
    }
    let cloth = |grams, id| {
        let form = StockForm {
            weave: Some(shared::clothing::Weave::Plain),
            ..tailor_tests::plain(Stock::Cloth, Material::Wool, grams)
        };
        tailor_tests::stock(form, id)
    };
    let ask = |kind, cloth| {
        ClientMessage::Tailor(TailoringOrder {
            steps: vec![TailorTool::Shears, TailorTool::Needle],
            job: TailorJob::Make {
                fur: None,
                gold: None,
                draft: any(kind),
                cloth: vec![cloth],
                thread: Some(Id::for_test(93)),
                dyes: Vec::new(),
                potion: None,
            },
            bench: None,
            count: 1,
        })
    };
    for kind in [
        ItemKind::Shirt,
        ItemKind::Trousers,
        ItemKind::Socks,
        ItemKind::Hose,
        ItemKind::Vest,
    ] {
        tries_near(&mut test, 50..=1700, cloth, |cloth| ask(kind, cloth));
    }
}

#[test]
fn a_club_begun_is_made() {
    let mut test = woodwork_tests::in_a_workshop(true);
    for item in [fell_tree_tests::axe(90), common(91, ItemKind::Chisel)] {
        glass_pottery_tests::give(&mut test, item);
    }
    let billet = |grams, id| {
        let cut = WoodCut {
            blank: Blank::Billet,
            green_day: None,
        };
        new_wood_piece(
            Material::Oak,
            cut,
            grams,
            Quality::Common,
            Id::for_test(id),
            None,
        )
    };
    tries_near(&mut test, 200..=2400, billet, |billet| {
        ClientMessage::Woodwork(WoodworkOrder {
            steps: vec![WoodTool::Axe, WoodTool::Chisel],
            work: Work::Make {
                draft: any(ItemKind::Club),
                parts: vec![billet],
                metal: Vec::new(),
                finish: None,
                toast: Toast::Untoasted,
            },
            bench: Some((6, 10)),
            count: 1,
        })
    });
}

#[test]
fn leather_clothes_begun_are_sewn() {
    let mut test = leatherwork_tests::in_a_workshop(false);
    for item in [
        common(90, ItemKind::RoundKnife),
        common(91, ItemKind::Awl),
        leatherwork_tests::stock(Stock::Thread, Material::Linen, 200, 93),
    ] {
        glass_pottery_tests::give(&mut test, item);
    }
    let leather =
        |grams, id| leatherwork_tests::stock(Stock::Leather, Material::Leather, grams, id);
    let ask = |kind, leather| {
        ClientMessage::Leatherwork(LeatherworkOrder {
            steps: vec![LeatherTool::RoundKnife, LeatherTool::Awl],
            job: LeatherJob::Make {
                draft: any(kind),
                leather: vec![leather],
                thread: Some(Id::for_test(93)),
                metal: Vec::new(),
                water: None,
                finish: None,
            },
            bench: None,
            count: 1,
        })
    };
    for kind in [ItemKind::Cap, ItemKind::Doublet, ItemKind::Trousers] {
        tries_near(&mut test, 50..=3000, leather, |leather| ask(kind, leather));
    }
}

#[test]
fn jewellery_begun_is_cast() {
    let tools = [ItemKind::SmithsCrucible, ItemKind::JewellersHammer];
    let mut test = jewellery_tests::at_a_bench(Craft::JewellersBench, &tools);
    glass_pottery_tests::light(&mut test);
    let gold = |grams, id| smith_tests::ingot(Material::Gold, grams, id);
    let ask = |kind, gold| {
        let request = RollRequest {
            strand: (kind == ItemKind::Necklace).then_some(StrandKind::Torc),
            ornament: (kind == ItemKind::Necklace).then_some(OrnamentKind::None),
            ..RollRequest::NONE
        };
        let draft = Draft::new(kind, Some(Size::Medium), request);
        ClientMessage::Jewellery(JewelleryOrder {
            steps: vec![
                (JewelTool::Crucible, Row::Top),
                (JewelTool::Hammer, Row::Top),
            ],
            draft: Some(draft),
            top: Some(gold),
            bottom: None,
            gems: Vec::new(),
            abrasive: None,
            cut: None,
            potion: None,
            bench: Some((7, 10)),
            count: 1,
        })
    };
    tries_near(&mut test, 1..=40, gold, |gold| ask(ItemKind::Ring, gold));
    tries_near(&mut test, 1..=400, gold, |gold| {
        ask(ItemKind::Necklace, gold)
    });
}

fn at_a_lit_furnace() -> TestClient {
    let mut test = glass_pottery_tests::at_a_bench(Craft::GlassFurnace);
    glass_pottery_tests::light(&mut test);
    for (id, kind) in [(90, ItemKind::BlowingIron), (91, ItemKind::Jacks)] {
        glass_pottery_tests::give(&mut test, common(id, kind));
    }
    test
}

fn glass(grams: u32, id: u128) -> Item {
    let (colour, quality) = (GlassColour::Green, Quality::Common);
    glass_piece(colour, grams, quality, Id::for_test(id), None)
}

fn blown(kind: ItemKind, glass: Id) -> ClientMessage {
    ClientMessage::Glassblow(GlassblowingOrder {
        job: GlassJob::Blow {
            draft: any(kind),
            steps: vec![GlassTool::BlowingIron, GlassTool::Jacks, GlassTool::Lehr],
            glass,
            mould: false,
        },
        bench: Some((7, 10)),
        count: 1,
    })
}

#[test]
fn any_vessel_begun_is_blown() {
    let ask = |glass| blown(ItemKind::Vessel, glass);
    tries(&mut at_a_lit_furnace(), 40..=1200, glass, ask);
}

#[test]
fn any_vessel_is_blown_from_enough_glass() {
    let ask = |glass| blown(ItemKind::Vessel, glass);
    let tried = tries(&mut at_a_lit_furnace(), 4000..=5000, glass, ask);
    assert_eq!(tried.refused, 0);
    let vessels = tried.made.iter().filter_map(|item| item.vessel());
    let vessels: Vec<VesselKind> = vessels.map(|form| form.vessel).collect();
    assert!(vessels.len() > 100);
    // Glass's own, and none its row has no tool for: no Pontil here.
    use VesselKind::{Cup, Flask, WineBottle};
    let made = [Cup, Flask, WineBottle].map(|kind| vessels.contains(&kind));
    assert_eq!(made, [true; 3], "any of them");
    let wrong = (vessels.iter()).find(|kind| ![Cup, Flask, WineBottle].contains(kind));
    assert_eq!(wrong, None);
}

fn thrown(clay: Id) -> ClientMessage {
    ClientMessage::Pottery(PotteryOrder {
        draft: any(ItemKind::Vessel),
        steps: vec![PotTool::Wheel],
        job: PotJob::Form {
            clay,
            sand: 0,
            grog: 0,
        },
        bench: Some((7, 10)),
        count: 1,
    })
}

#[test]
fn any_vessel_begun_is_thrown() {
    let mut test = glass_pottery_tests::at_a_bench(Craft::PottersWheel);
    tries(&mut test, 40..=1600, glass_pottery_tests::clay, thrown);
}

#[test]
fn any_vessel_is_thrown_from_enough_clay() {
    let mut test = glass_pottery_tests::at_a_bench(Craft::PottersWheel);
    let tried = tries(&mut test, 5000..=6000, glass_pottery_tests::clay, thrown);
    assert_eq!(tried.refused, 0);
}
