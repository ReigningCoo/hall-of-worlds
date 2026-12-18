use shared::inn::RoomTiers;
use shared::lang::{Lang, Language};

use super::for_sale;

#[test]
fn only_larger_rooms_are_for_sale_with_their_price() {
    let lang = Lang::new(Language::English);
    let all = for_sale(RoomTiers::default(), &lang);
    let tiers: Vec<u8> = all.iter().map(|(tier, _)| *tier).collect();
    assert_eq!(tiers, vec![2, 3, 4]);
    assert_eq!(all[0].1, "Room 2: 50 silver");
    let had = RoomTiers::default().with(3);
    let tiers: Vec<u8> = for_sale(had, &lang).iter().map(|(t, _)| *t).collect();
    assert_eq!(tiers, vec![4]);
}
