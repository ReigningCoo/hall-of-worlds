use shared::item::ItemKind;
use shared::item_form::{Field, RollRequest};
use shared::material::Material;
use shared::recipe::Craft;

use super::*;

fn writer(kind: ItemKind, request: RollRequest) -> DraftWriter {
    DraftWriter {
        kind: Some(kind),
        size: Some(Size::Large),
        request,
        ..DraftWriter::default()
    }
}

#[test]
fn a_draft_keeps_only_what_its_kind_takes() {
    let request = RollRequest {
        material: Some(Material::Iron),
        settings: Some(3),
        ..RollRequest::default()
    };
    let draft = writer(ItemKind::Longsword, request).draft().unwrap();
    assert_eq!(draft.asked(), vec![Field::Material]);
    assert_eq!(draft.size, Some(Size::Large), "blades come in sizes");
    let plank = writer(ItemKind::Plank, RollRequest::default())
        .draft()
        .unwrap();
    assert_eq!(plank.size, None, "stock doesn't");
    assert!(DraftWriter::default().draft().is_none());
}

#[test]
fn its_name_is_the_typed_one_or_the_automatic_one() {
    let request = RollRequest {
        material: Some(Material::Iron),
        ..RollRequest::default()
    };
    let mut writer = writer(ItemKind::Longsword, request);
    assert_eq!(writer.name_to_write().as_deref(), Some("Iron Longsword"));
    writer.name = "  Old Faithful ".to_owned();
    assert_eq!(writer.name_to_write().as_deref(), Some("Old Faithful"));
}

#[test]
fn write_is_asked_only_for_a_draft() {
    assert!(write_ask(Craft::Alchemy, &DraftWriter::default()).is_none());
    let ask = write_ask(
        Craft::Alchemy,
        &writer(ItemKind::Dagger, RollRequest::default()),
    );
    let Some(ClientMessage::Recipe(RecipeAsk::WriteDraft { draft, name, .. })) = ask else {
        panic!("a draft is written");
    };
    assert_eq!((draft.kind, name.as_str()), (ItemKind::Dagger, "Dagger"));
}

#[test]
fn only_keeps_an_option_to_a_crafts_values() {
    let clay = [OptionValue::Material(Material::Stoneware)];
    let offered = vec![
        OptionValue::Material(Material::Glass),
        OptionValue::Material(Material::Stoneware),
    ];
    assert_eq!(kept_to(offered.clone(), &clay), clay);
    let other = [OptionValue::Material(Material::Iron)];
    assert_eq!(
        kept_to(offered.clone(), &other),
        offered,
        "none listed: all"
    );
}

#[test]
fn another_kind_lets_go_only_of_what_it_cant_be() {
    use shared::armour::Construction;
    let mut request = RollRequest {
        construction: Some(Construction::Scale),
        material: Some(Material::Iron),
        ..RollRequest::default()
    };
    let asked = request;
    let_go(ItemKind::Gauntlets, &mut request, &[]);
    assert_eq!(request, asked, "gauntlets may be of iron scales");
    let_go(ItemKind::DemiGauntlets, &mut request, &[]);
    assert_eq!(request.construction, None, "never of scales");
    assert_eq!(request.material, Some(Material::Iron), "still of iron");
}
