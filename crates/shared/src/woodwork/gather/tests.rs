use crate::cask::{CaskSize, Toast};
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::creature::Size;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::RollRequest;
use crate::material::{Material, WOODS};
use crate::skill::Skills;
use crate::woodwork::*;

/// Pieces as riven or sawn from a seasoned log, ids from `first`.
fn pieces(blank: Blank, count: u128, first: u128) -> Vec<Item> {
    pieces_of(Material::Oak, blank, count, first)
}

/// The same of any wood.
fn pieces_of(wood: Material, blank: Blank, count: u128, first: u128) -> Vec<Item> {
    let cut = WoodCut {
        blank,
        green_day: None,
    };
    let piece = |n| {
        let id = Id::for_test(first + n);
        let grams = blank.usual_grams();
        new_wood_piece(wood, cut, grams, Quality::Common, id, None)
    };
    (0..count).map(piece).collect()
}

fn with_tools(tools: &[ItemKind]) -> Inventory {
    let mut inventory = Inventory::default();
    for (n, &kind) in tools.iter().enumerate() {
        let tool = new_tool(Id::for_test(900 + n as u128), kind, Quality::Common);
        (inventory.give(tool, StackLimits::default(), &mut stand_ins())).unwrap();
    }
    inventory
}

fn make(kind: ItemKind, request: RollRequest, parts: &[&Item]) -> WoodworkOrder {
    let product = Product::of(kind).unwrap();
    WoodworkOrder {
        steps: product.tools.to_vec(),
        work: Work::Make {
            draft: Draft::new(kind, None, request),
            parts: parts.iter().map(|part| part.id).collect(),
            metal: Vec::new(),
            finish: None,
            toast: Toast::Untoasted,
        },
        bench: None,
        count: 1,
    }
}

fn check(order: &WoodworkOrder, lying: &[Item]) -> Result<Box<MakeChecked>, WoodRefused> {
    let shop = Workshop {
        town: true,
        fire: true,
        lying,
        ..Workshop::default()
    };
    match with_tools(&[]).check_woodwork(order, &shop, &Skills::default())? {
        WoodChecked::Make(made) => Ok(made),
        WoodChecked::Process(_) => panic!("a making"),
    }
}

#[test]
fn every_cask_can_be_made_from_riven_staves() {
    for size in CaskSize::ALL {
        let request = RollRequest {
            cask_size: Some(size),
            ..RollRequest::NONE
        };
        let needed = size.oak_grams() * (100 + WASTE_PERCENT) / 100;
        let count = needed.div_ceil(Blank::Stave.usual_grams()) + 2;
        let staves = pieces(Blank::Stave, u128::from(count), 1);
        let order = make(ItemKind::Cask, request, &[&staves[0], &staves[1]]);
        let made = check(&order, &staves).unwrap_or_else(|why| panic!("{size:?}: {why:?}"));
        // Each box takes just what it needs, and no stave gives more than it
        // holds, however the boxes share it.
        let uses = made.with_making(|making| part_uses(making, made.product, made.rolls));
        let uses = uses.unwrap();
        let taking = taking_from(&made.gathered, &uses);
        let grams: u32 = taking.iter().map(|(_, grams)| grams).sum();
        let wanted: u32 = uses.iter().map(|used| used.taken()).sum();
        assert_eq!(grams, wanted, "{size:?}");
        let most = Blank::Stave.usual_grams();
        assert!(taking.iter().all(|&(_, grams)| grams <= most), "{size:?}");
        let mut used: Vec<Id> = taking.iter().map(|(piece, _)| piece.id).collect();
        let all = used.len();
        used.sort();
        used.dedup();
        assert_eq!(used.len(), all, "{size:?}");
        // Too few are refused.
        let few = &staves[..staves.len() / 2];
        let why = check(&order, few).map(|_| ());
        assert!(matches!(
            why,
            Err(WoodRefused::Make(MakeRefused::TooLittle(_)))
        ));
    }
}

#[test]
fn just_enough_wood_is_enough_shared_between_the_boxes() {
    let request = RollRequest {
        cask_size: Some(CaskSize::Pin),
        ..RollRequest::NONE
    };
    let needed = CaskSize::Pin.oak_grams() * (100 + WASTE_PERCENT) / 100;
    let count = needed.div_ceil(Blank::Stave.usual_grams());
    assert_eq!(count, 5, "an odd number, so that one is shared");
    let staves = pieces(Blank::Stave, u128::from(count), 1);
    let order = make(ItemKind::Cask, request, &[&staves[0], &staves[1]]);
    let made = check(&order, &staves).expect("enough");
    let uses = made.with_making(|making| part_uses(making, made.product, made.rolls));
    let taking = taking_from(&made.gathered, &uses.unwrap());
    // Every stave whole, each once.
    assert_eq!(taking.len(), 5);
    assert!(taking.iter().all(|&(_, grams)| grams == 2000));
    // One fewer isn't.
    assert!(check(&order, &staves[..4]).is_err());
}

#[test]
fn everything_built_of_pieces_can_be_made_from_usual_ones() {
    for product in PRODUCTS.iter().filter(|one| one.built_of_pieces()) {
        let mut lying = Vec::new();
        let mut named = Vec::new();
        for (at, &blank) in product.parts.iter().enumerate() {
            named.push(lying.len());
            lying.extend(pieces(blank, 150, 1000 * (at as u128 + 1)));
        }
        let parts: Vec<&Item> = named.iter().map(|&at| &lying[at]).collect();
        let order = make(product.kind, RollRequest::NONE, &parts);
        if let Err(why) = check(&order, &lying) {
            panic!("{:?}: {why:?}", product.kind);
        }
    }
}

#[test]
fn no_wood_as_it_is_cut_is_too_small_for_anything() {
    for product in &PRODUCTS {
        for size in Size::ALL {
            let mut made = 0;
            for wood in WOODS.iter().map(|wood| wood.material) {
                let mut lying = Vec::new();
                let mut named = Vec::new();
                for (at, &blank) in product.parts.iter().enumerate() {
                    named.push(lying.len());
                    lying.extend(pieces_of(wood, blank, 150, 1000 * (at as u128 + 1)));
                }
                let parts: Vec<&Item> = named.iter().map(|&at| &lying[at]).collect();
                let mut order = make(product.kind, RollRequest::NONE, &parts);
                if let Work::Make { draft, .. } = &mut order.work {
                    draft.size = Some(size);
                }
                match check(&order, &lying) {
                    Ok(_) => made += 1,
                    // Not every wood suits everything.
                    Err(WoodRefused::Make(MakeRefused::NotMade)) => {}
                    Err(why) => panic!("{:?} {size:?} {wood:?}: {why:?}", product.kind),
                }
            }
            // Some come wooden only for the usual size (flails).
            assert!(made > 0 || size != Size::Medium, "{:?}", product.kind);
        }
    }
}

#[test]
fn only_wood_like_the_piece_named_is_used_with_it_and_the_named_last() {
    let mut staves = pieces(Blank::Stave, 4, 1);
    staves[1].quality = Some(Quality::Poor);
    staves[2].quality = Some(Quality::Rare);
    let green = WoodCut {
        blank: Blank::Stave,
        green_day: Some(0),
    };
    let id = Id::for_test(20);
    let cut = new_wood_piece(Material::Oak, green, 2000, Quality::Common, id, None);
    let mut lying = staves.clone();
    lying.push(cut);
    lying.extend(pieces(Blank::Billet, 3, 30));
    let shop = Workshop {
        lying: &lying,
        ..Workshop::default()
    };
    let named = &staves[..1];
    let gathered = with_tools(&[]).gather_wood(named, &shop);
    let taken: Vec<Id> = (gathered[0].taking(u32::MAX).iter())
        .map(|(piece, _)| piece.id)
        .collect();
    // The Common one before the Rare; not the Poor, the green or the billets.
    assert_eq!(taken, [4, 3, 1].map(Id::for_test));
}

#[test]
fn a_bow_takes_more_staves_only_when_one_is_too_small() {
    let staves = pieces(Blank::Stave, 5, 10);
    let used = |named: &Item| {
        let mut lying = staves.clone();
        lying.insert(0, named.clone());
        let order = make(ItemKind::Bow, RollRequest::NONE, &[named]);
        check(&order, &lying).unwrap().gathered[0].clone()
    };
    let whole = pieces(Blank::Stave, 1, 1).remove(0);
    assert_eq!(used(&whole).taking(u32::MAX), [(&whole, 2000)]);
    let mut small = whole;
    if let Some(crate::item_form::ItemForm::Stock(form)) = &mut small.form {
        form.grams = 100;
    }
    assert!(used(&small).taking(u32::MAX).len() > 1);
}
