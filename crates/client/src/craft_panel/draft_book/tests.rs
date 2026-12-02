use shared::craft::{Decides, Draft, OptionTable};
use shared::item::ItemKind;
use shared::item_form::{Field, Limits, RollRequest};
use shared::lang::{Lang, Language};
use shared::material::Material;
use shared::recipe::{Craft, RecipeBook};

use super::*;

const TABLE: OptionTable = OptionTable(&[
    Decides {
        tool: ItemKind::Hammer,
        field: Field::Material,
        kinds: &[],
    },
    Decides {
        tool: ItemKind::Knife,
        field: Field::Limits,
        kinds: &[],
    },
]);

fn sword() -> Draft {
    let request = RollRequest {
        material: Some(Material::Iron),
        limits: Some(Limits {
            at_least_long: Some(3),
            ..Limits::NONE
        }),
        ..RollRequest::default()
    };
    Draft::new(ItemKind::Longsword, None, request)
}

#[test]
fn a_draft_reads_as_its_kind_and_what_it_asks() {
    assert_eq!(draft_about(&sword()), "Longsword: Iron, 3+ cells long");
    let plain = Draft::new(ItemKind::Dagger, None, RollRequest::default());
    assert_eq!(draft_about(&plain), "Dagger, all rolled");
}

#[test]
fn beyond_the_skill_it_says_by_how_much() {
    let lang = Lang::new(Language::English);
    let words = beyond_words(&sword(), &TABLE, ("Smithing", 0), &lang);
    assert_eq!(
        words.as_deref(),
        Some("2 steps beyond your Smithing skill: a 25% chance.")
    );
    assert_eq!(
        beyond_words(&sword(), &TABLE, ("Smithing", 100), &lang),
        None
    );
}

#[test]
fn only_this_crafts_drafts_are_listed() {
    let mut book = RecipeBook::default();
    book.write_draft(Craft::Alchemy, sword(), "Alchemist's sword".to_owned());
    assert_eq!(draft_entries(&book, Craft::Alchemy).len(), 1);
    assert!(draft_entries(&book, Craft::Cooking).is_empty());
}

#[test]
fn its_picture_is_what_it_makes_the_same_each_time() {
    let id = Id::stand_in(1);
    let a = draft_item(&sword(), CreatureKind::Human, id).unwrap();
    let b = draft_item(&sword(), CreatureKind::Human, id).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.kind, ItemKind::Longsword);
}
