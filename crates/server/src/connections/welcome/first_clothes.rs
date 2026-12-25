//! What each playable people starts dressed in: a small outfit of its own
//! style, in its size, made only of pieces its body can wear (owner,
//! 2026-12-24). The cloth and colour of most pieces are settled here, and
//! the rest (cut, sleeves, stitching) is rolled, so no two are quite alike.
//! No belts: Garrick's room chest has one (`quests/tutorial`).

use shared::armour::Dye;
use shared::clothing::{GarmentAsk, GarmentOpt};
use shared::creature::CreatureKind;
use shared::item::{Inventory, ItemKind, MadeAt, Quality};
use shared::item_form::{ItemOrder, RollRequest, make_item};
use shared::material::Material;

/// A piece of an outfit: its kind, and its material and colour, if settled.
type Piece = (ItemKind, Option<(Material, Dye)>);

fn plain(kind: ItemKind) -> Piece {
    (kind, None)
}

fn of(kind: ItemKind, material: Material, dye: Dye) -> Piece {
    (kind, Some((material, dye)))
}

/// What a people starts in, from the skin out; nothing for kinds nobody
/// plays.
fn outfit(kind: CreatureKind) -> Vec<Piece> {
    use Dye::{Black, Blue, Brown, Green, Natural, Red, White, Yellow};
    use ItemKind::{
        Boots, Braies, Hood, Hose, Loincloth, Sandals, Shawl, Shirt, Shoes, Skirt, Trousers, Tunic,
        Vest,
    };
    use Material::{Hemp, Leather, Linen, Wool};
    match kind {
        // Plain townsfolk's clothes, however they come.
        CreatureKind::Human => vec![plain(Shirt), plain(Braies), plain(Trousers), plain(Shoes)],
        // Comfortable country clothes, and sandals to show their feet.
        CreatureKind::Halfling => vec![
            of(Shirt, Linen, White),
            plain(Braies),
            of(Trousers, Wool, Brown),
            of(Vest, Wool, Yellow),
            of(Sandals, Leather, Natural),
        ],
        // For work at the forge or in the mine.
        CreatureKind::Dwarf => vec![
            of(Shirt, Linen, Natural),
            plain(Braies),
            of(Trousers, Wool, Black),
            of(Vest, Leather, Brown),
            of(Boots, Leather, Black),
        ],
        // Woodland greens over fitted hose.
        CreatureKind::Elf => vec![
            of(Shirt, Linen, White),
            plain(Braies),
            of(Hose, Wool, Brown),
            of(Tunic, Linen, Green),
            of(Shoes, Leather, Natural),
        ],
        // A raider's leathers, the arms bare.
        CreatureKind::Orc => vec![
            plain(Loincloth),
            of(Trousers, Wool, Brown),
            of(Vest, Leather, Black),
            of(Boots, Leather, Brown),
        ],
        // Rough cloth, and a hood to skulk in.
        CreatureKind::Goblin => vec![
            plain(Loincloth),
            of(Trousers, Linen, Brown),
            of(Tunic, Hemp, Natural),
            of(Hood, Wool, Green),
            of(Shoes, Leather, Brown),
        ],
        // From here on, on their toes, hooves or talons: no footwear fits.
        // A miner's vest and a wrap that leaves the tail free.
        CreatureKind::Kobold => vec![
            plain(Loincloth),
            of(Skirt, Wool, Red),
            of(Vest, Leather, Brown),
        ],
        // A wrap and a shawl, easily shed at the water's edge.
        CreatureKind::Lizardfolk => vec![
            plain(Loincloth),
            of(Skirt, Linen, Green),
            of(Shawl, Linen, Natural),
        ],
        // A labyrinth-keeper's kilt.
        CreatureKind::Minotaur => vec![
            plain(Loincloth),
            of(Skirt, Wool, Brown),
            of(Tunic, Wool, Red),
        ],
        // Arms that are wings take no sleeves, so a vest.
        CreatureKind::Birdfolk => vec![
            plain(Loincloth),
            of(Trousers, Linen, Natural),
            of(Vest, Wool, Blue),
        ],
        _ => Vec::new(),
    }
}

/// A shirt's shortest length, to the hip, by its place in `shirt::Length`:
/// longer ones hang out over the trousers.
const HIP: u8 = 0;

/// What is asked of a piece.
fn request((kind, asked): Piece) -> RollRequest {
    let short = GarmentAsk::default().with(GarmentOpt::Length, HIP);
    RollRequest {
        material: asked.map(|(material, _)| material),
        dye: asked.map(|(_, dye)| dye),
        tailored: (kind == ItemKind::Shirt).then_some(short),
        ..RollRequest::NONE
    }
}

/// Dresses a new character in their people's outfit, once.
pub(super) fn give_first_clothes(inventory: &mut Inventory, made_at: MadeAt) {
    if std::mem::replace(&mut inventory.outfitted, true) {
        return;
    }
    for piece in outfit(inventory.creature) {
        let order = ItemOrder {
            request: request(piece),
            ..ItemOrder::plain(piece.0, Quality::Common)
        };
        let id = crate::ids::new_id();
        let made_at = Some(made_at);
        let new_id = &mut crate::ids::new_id;
        let item = make_item(&order, inventory.creature, id, id.seed(), made_at, new_id);
        // Straight on, as the inventory may be full.
        inventory.worn.push(item);
    }
}

#[cfg(test)]
mod tests;
