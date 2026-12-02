use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{ItemKind, Quality};
use shared::item_form::{ItemOrder, make_item};
use shared::lang::{Lang, Language};
use shared::rng::Seed;

use super::*;

fn made(kind: ItemKind) -> Item {
    make_item(
        &ItemOrder::plain(kind, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(3),
        None,
        &mut || Id::for_test(2),
    )
}

#[test]
fn a_weapon_says_its_damage_and_split() {
    let lang = Lang::new(Language::English);
    let lines = weapon_lines(&made(ItemKind::Dagger), 100, &lang);
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("Damage "), "{}", lines[0]);
    assert!(lines[0].contains('–'), "{}", lines[0]);
    assert!(lines[1].contains("Stab"), "{}", lines[1]);
    assert!(!lines[1].contains("Blunt"), "{}", lines[1]);
}

#[test]
fn stronger_hands_do_more() {
    let lang = Lang::new(Language::English);
    let sword = made(ItemKind::Sword);
    let weak = weapon_lines(&sword, 50, &lang);
    let strong = weapon_lines(&sword, 400, &lang);
    assert_ne!(weak[0], strong[0]);
}

#[test]
fn other_things_say_nothing() {
    let lang = Lang::new(Language::English);
    assert!(weapon_lines(&made(ItemKind::Bag), 100, &lang).is_empty());
}

#[test]
fn tenths_round_to_one_place() {
    assert_eq!(tenths(1234), "1.2");
    assert_eq!(tenths(1250), "1.3");
    assert_eq!(tenths(500), "0.5");
}

fn blunt(name: &str) -> Item {
    use shared::blunt::commission_blunt;
    use shared::creature::Size;
    use shared::item_form::{ItemForm, Limits};
    let mut rng = Seed::new(7).rng();
    let rolled = commission_blunt(&mut rng, name, Quality::Common, Size::Medium, &Limits::NONE)
        .expect("a row by that name");
    let mut item = Item::new(Id::for_test(1), rolled.form.family.kind());
    item.form = Some(ItemForm::Blunt(Box::new(rolled.form)));
    item
}

#[test]
fn a_hidden_part_is_noted_to_its_holder_only() {
    let lang = Lang::new(Language::English);
    let makila = blunt("Makila");
    let lines = weapon_lines(&makila, 100, &lang);
    let last = lines.last().expect("lines");
    assert!(
        last.starts_with("Hidden") && last.ends_with("spike"),
        "{last}"
    );
    let mut seen = makila.clone();
    seen.form = makila.form.as_ref().map(ItemForm::as_seen);
    assert!(
        weapon_lines(&seen, 100, &lang)
            .iter()
            .all(|l| !l.contains("Hidden"))
    );
    let jitte = weapon_lines(&blunt("Jitte"), 100, &lang);
    assert!(
        jitte.last().is_some_and(|l| l.ends_with("blade")),
        "{jitte:?}"
    );
}
