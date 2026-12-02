use super::*;
use crate::craft::Draft;
use crate::item::ItemKind;
use crate::item_form::RollRequest;

fn draft(kind: ItemKind) -> Draft {
    Draft {
        kind,
        size: None,
        request: RollRequest::NONE,
    }
}

#[test]
fn drafts_are_kept_apart_and_renamed() {
    let mut book = RecipeBook::default();
    book.write_draft(Craft::Alchemy, draft(ItemKind::Dagger), "Mine".into());
    book.write_draft(Craft::Alchemy, draft(ItemKind::Dagger), "Renamed".into());
    assert_eq!(book.len(), 1);
    let Some(Entry::Own(Own::Draft { name, .. })) = book.iter().next() else {
        panic!("a draft");
    };
    assert_eq!(name, "Renamed");
    for n in 0..MOST_OWN + 5 {
        let kind = ItemKind::ALL[n % ItemKind::ALL.len()];
        let mut it = draft(kind);
        it.size = Some(crate::creature::Size::ALL[n / ItemKind::ALL.len()]);
        book.write_draft(Craft::Alchemy, it, n.to_string());
    }
    book.write(
        crate::alchemy::Formula {
            source: None,
            steps: Vec::new(),
        },
        "Formula".into(),
    );
    // Drafts past the cap go; a formula of the same craft counts apart.
    let drafts = book
        .iter()
        .filter(|e| matches!(e, Entry::Own(Own::Draft { .. })))
        .count();
    assert_eq!(drafts, MOST_OWN);
    assert_eq!(book.len(), MOST_OWN + 1);
}
