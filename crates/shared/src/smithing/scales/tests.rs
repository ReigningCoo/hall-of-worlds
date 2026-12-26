use super::*;
use crate::armour::Construction;
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::creature::Size;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, ItemKind, StackLimits};
use crate::item_form::{Limits, RollRequest, give_commission};
use crate::skill::{SkillId, Skills};
use crate::smithing::{
    ForgeHeat, OrderRefused, SMITHING, SmithChecked, SmithInputs, SmithWork, SmithingOrder, Smithy,
    plain_ingot,
};
use crate::stock::{StockForm, new_item};

fn scales(grams: u32) -> Item {
    let form = StockForm {
        stock: Stock::DragonScales,
        material: Material::DragonScale,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Rare, Id::for_test(1), None)
}

fn hammer() -> Item {
    let mut item = Item::new(Id::for_test(40), ItemKind::CopperCoin);
    let made = give_commission(&mut item, "Hammer", Size::Medium, &Limits::NONE);
    assert!(made);
    item
}

/// Shaping `kind` of `construction` from 8 kg of dragon scales at a lit forge, with a
/// swage block and hammer of `tools` quality.
fn shape(
    (kind, construction): (ItemKind, Construction),
    steps: &[Step],
    tools: Quality,
) -> Result<SmithChecked, OrderRefused> {
    let mut carried = Inventory {
        size: (20, 20),
        ..Inventory::default()
    };
    let kinds = Step::ALL.iter().flat_map(|step| step.tools());
    let tools = (kinds.enumerate())
        .map(|(n, &kind)| new_tool(Id::for_test(50 + n as u128), kind, tools))
        .collect::<Vec<_>>();
    let tongs = new_tool(Id::for_test(41), ItemKind::Tongs, Quality::Common);
    for item in tools.into_iter().chain([hammer(), tongs, scales(8000)]) {
        let given = carried.give(item, StackLimits::default(), &mut stand_ins());
        assert!(given.is_ok());
    }
    let request = RollRequest {
        construction: Some(construction),
        ..RollRequest::NONE
    };
    let order = SmithingOrder {
        steps: steps.to_vec(),
        work: SmithWork::Shape {
            ingot: Id::for_test(1),
            draft: Draft::new(kind, None, request),
        },
        bench: None,
        count: 1,
    };
    let smithy = Smithy {
        heat: ForgeHeat {
            forge: true,
            lit: true,
            always_lit: false,
        },
        ..Smithy::default()
    };
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(SMITHING).unwrap(), 60);
    carried.check_smithing(&order, &smithy, &skills)
}

const SCALE_TORSO: (ItemKind, Construction) = (ItemKind::TorsoArmour, Construction::Scale);

#[test]
fn dragon_scales_are_swaged_into_scale_armour() {
    let made = shape(SCALE_TORSO, &[Step::Swage], Quality::Uncommon);
    let Ok(SmithChecked {
        inputs: SmithInputs::Shape { used, .. },
        ..
    }) = made
    else {
        panic!("{made:?}");
    };
    // One or two drakes' worth.
    assert!((1_000..=5_000).contains(&used.taken()), "{}", used.taken());
    let forged = shape(SCALE_TORSO, &[Step::Forge, Step::Swage], Quality::Uncommon);
    assert!(forged.is_ok(), "{forged:?}");
}

#[test]
fn dragon_scales_ask_better_tools_and_make_nothing_else() {
    let poor = shape(SCALE_TORSO, &[Step::Swage], Quality::Common);
    let too_poor = SmithRefused::ToolTooPoor(Step::Swage);
    assert_eq!(poor.unwrap_err(), too_poor.into());
    let plate = (ItemKind::TorsoArmour, Construction::Plate);
    let refused = shape(plate, &[Step::Swage], Quality::Uncommon);
    assert_eq!(refused.unwrap_err(), SmithRefused::OnlyScales.into());
}

#[test]
fn dragon_scales_are_no_ingot() {
    let scales = scales(1000);
    assert_eq!(ingot_of(&scales), None);
    assert_eq!(plain_ingot(&scales), Err(SmithRefused::NotIngot));
    assert_eq!(workable(&scales), Some((Material::DragonScale, 1000)));
}
