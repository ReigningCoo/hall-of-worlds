//! Giving a new item its form as asked for: `give_form_to`, which every other way of
//! giving a form comes down to.

use super::ItemForm;
use super::armour::Piece;
use super::armour_ask::armour_form_to;
use super::gem::{GemAsk, GemForm, roll_gem};
use super::give_weapon::{blade_form_to, blunt_form_to};
use super::necklace_ask::NecklaceAsk;
use super::necklace_roll::roll_necklace;
use super::request::{Field, Refused, RollRequest};
use super::ring_ask::RingAsk;
use super::ring_roll::{roll_ring, roll_ring_size};
use crate::creature::Size;
use crate::id::Id;
use crate::item::{Item, ItemKind, Made, MadeAt, Quality};
use crate::livestock::Product;
use crate::potion::bottle_to;
use crate::rng::Seed;
use crate::spell_scroll::rolled_scroll;
use crate::tack::{Tack, tack_form};

/// Gives a new item its form, for kinds that have one, going by its quality and
/// rolled from `seed`, keeping to what `request` asks; `RollRequest::NONE` rolls what
/// `give_form_from` does. `size` is what it must be; without one, it is rolled. A
/// blade within limits may become another family's kind. Anything inside it, such as
/// a ring's gems, gets its id from `new_id`. Refused, changing nothing, if the kind
/// doesn't take an option asked for or nothing can be made so.
pub fn give_form_to(
    item: &mut Item,
    size: Option<Size>,
    seed: Seed,
    request: &RollRequest,
    new_id: &mut impl FnMut() -> Id,
) -> Result<(), Refused> {
    if let Some(field) = request.not_for(item.kind) {
        return Err(Refused(field));
    }
    let mut rng = seed.derive("item form").rng();
    let quality = item.quality.unwrap_or_default();
    let (form, rolled_size) = match item.kind {
        kind if let Some(piece) = Piece::of(kind) => {
            let form = match *request == RollRequest::NONE {
                true => piece.roll(&mut rng, quality, None),
                false => armour_form_to(piece, &mut rng, quality, request)?,
            };
            (form, size.unwrap_or(Size::Medium))
        }
        // An apple: shops and mobs' gear are suited to their place later
        // (`shared::produce`); Give Item's is chosen as herbs' (`fruit::dev_fruit`).
        ItemKind::Fruit => {
            let def = crate::fruit::Fruits::built_in().get(crate::fruit::APPLE);
            let def = def.expect("the built-in fruits have the apple");
            let form = crate::fruit::FruitForm::new(def, seed);
            (ItemForm::Fruit(form), Size::Medium)
        }
        // Any vegetable, rolled from the seed (`vegetable::dev_vegetable`).
        ItemKind::Vegetable => {
            let def = crate::vegetable::dev_vegetable(None, seed);
            let def = def.expect("the built-in vegetables");
            let form = crate::vegetable::VegetableForm::new(def, seed);
            (ItemForm::Vegetable(form), Size::Medium)
        }
        // Any fungus, rolled from the seed (`fungus::dev_fungus`).
        ItemKind::Fungus => {
            let def = crate::fungus::dev_fungus(None, seed);
            let def = def.expect("the built-in fungi");
            let form = crate::fungus::FungusForm::new(def, seed);
            (ItemForm::Fungus(form), Size::Medium)
        }
        // A recipe scroll of a dish, a spell scroll of a beginner's spell.
        ItemKind::Recipe => {
            let form = crate::recipe::dev_recipe(None, seed).expect("the built-in dishes");
            (ItemForm::Recipe(form), Size::Medium)
        }
        ItemKind::SpellScroll => (ItemForm::SpellScroll(rolled_scroll(seed)), Size::Medium),
        kind if let Some(tack) = Tack::of(kind) => tack_form(tack, size, seed, request.material),
        // Any grain's flour, rolled from the seed (`flour::dev_flour`).
        ItemKind::Flour => {
            let def = crate::flour::dev_flour(None, seed);
            let def = def.expect("the built-in grains");
            let form = crate::flour::FlourForm::of(def).expect("grain mills");
            (ItemForm::Flour(form), Size::Medium)
        }
        // A bought dyestuff rolled from the seed (`dyestuff::dev_dyestuff`).
        ItemKind::Dyestuff => {
            let dyestuff = crate::dyestuff::dev_dyestuff(seed);
            let form = crate::dyestuff::DyestuffForm { dyestuff };
            (ItemForm::Dyestuff(form), Size::Medium)
        }
        // A colourant or glaze rolled from the seed (`shared::glass`, `clay`).
        ItemKind::Colourant => {
            let colourant = crate::glass::dev_colourant(seed);
            let form = crate::glass::ColourantForm { colourant };
            (ItemForm::Colourant(form), Size::Medium)
        }
        ItemKind::Glaze => {
            let glaze = crate::clay::dev_glaze(seed);
            let form = crate::clay::GlazeForm { glaze };
            (ItemForm::Glaze(form), Size::Medium)
        }
        // A ware of the material asked for (`shared::ware`): its usual one
        // keeps no form.
        kind if kind.usual_material().is_some() => {
            match crate::ware::ware_to(kind, request.material)? {
                Some(ware) => (ItemForm::Ware(ware), Size::Medium),
                None => return Ok(()),
            }
        }
        // Any animal's egg, rolled from the seed (`farmyard::dev_animal`).
        ItemKind::Egg => {
            let def = crate::farmyard::dev_animal(Product::Egg, None, seed);
            let def = def.expect("the built-in laying animals");
            let form = crate::farmyard::EggForm::of(def).expect("it lays");
            (ItemForm::Egg(form), Size::Medium)
        }
        // A log or kindling of the wood asked for, or rolled from the seed
        // (`woodcutting::dev_wood`).
        ItemKind::Log | ItemKind::Kindling => {
            let wood = crate::woodcutting::dev_wood(request.material, seed)?;
            let form = match item.kind {
                ItemKind::Log => ItemForm::Log(crate::woodcutting::LogForm {
                    wood,
                    green_day: None,
                }),
                _ => ItemForm::Kindling(crate::woodcutting::KindlingForm { wood }),
            };
            (form, Size::Medium)
        }
        // A piece of stock of the material asked for, or rolled
        // (`stock::dev_stock`).
        kind if let Some(stock) = crate::stock::Stock::of(kind) => {
            let form = crate::stock::dev_stock(stock, request.material, seed)?;
            (ItemForm::Stock(form), Size::Medium)
        }
        // A blade's blank of the metal asked for (`craft::dev_work_piece`).
        ItemKind::WorkPiece => {
            let form = crate::craft::dev_work_piece(request.material)?;
            (ItemForm::Work(Box::new(form)), Size::Medium)
        }
        // A sample cooked by the rules, chosen from the seed (`food::dev_food`).
        ItemKind::Dish | ItemKind::Intermediate => {
            let form = crate::food::dev_food(item.kind, quality, seed);
            (
                ItemForm::Food(Box::new(form.expect("the samples cook"))),
                Size::Medium,
            )
        }
        // Its fount empty (`shared::lantern`): oil is bought or pressed.
        ItemKind::Lantern => (
            ItemForm::Lantern(crate::lantern::LanternForm::default()),
            Size::Medium,
        ),
        // Fed just now (`shared::yeast`).
        ItemKind::Yeast => (
            ItemForm::Yeast(crate::yeast::YeastForm::default()),
            Size::Medium,
        ),
        // Empty unless asked for a liquid or effects: potions are brewed, not rolled.
        ItemKind::Bottle => {
            let look = seed.derive("bottle look").value();
            let bottle = bottle_to(&mut rng, request, look)?.rolled_at(quality);
            (ItemForm::Bottle(bottle), Size::Medium)
        }
        // Design, size and wood rolled or as asked (`shared::furniture`).
        kind if kind.is_furniture() => {
            let furniture = crate::furniture::furniture_to(&mut rng, kind, request)?;
            (ItemForm::Furniture(furniture), Size::Medium)
        }
        // A smith's part (`shared::part`) as asked: a head's weapon at `size`.
        kind if kind.is_part() => {
            let made = (size, quality, seed);
            let part = crate::part::part_to(&mut rng, kind, made, request, new_id)?;
            (ItemForm::Part(part), Size::Medium)
        }
        ItemKind::Trap | ItemKind::TrapTrigger => {
            let trap = crate::trap::trap_to(&mut rng, item.kind, request)?;
            (ItemForm::Trap(trap), Size::Medium)
        }
        // A sheath, scabbard or frog (`shared::sheath`) of a length it is made
        // in, of the leather, core wood or fittings' metal asked for.
        kind if let Some(hanger) = crate::sheath::Hanger::of(kind) => {
            let sheath = crate::sheath::roll_sheath(&mut rng, hanger, quality, request.material)
                .ok_or(Refused(Field::Material))?;
            (ItemForm::Sheath(sheath), size.unwrap_or(Size::Medium))
        }
        // A strap or leather cord (`shared::leatherwork`) of the leather
        // asked for, or rolled.
        kind if kind.is_lace() => {
            let lace = crate::leatherwork::roll_lace(&mut rng, kind, request.material)
                .ok_or(Refused(Field::Material))?;
            (ItemForm::Lace(lace), Size::Medium)
        }
        // Size and wood rolled or as asked, empty or full of a water or oil.
        ItemKind::Cask => {
            let cask = crate::cask::cask_to(&mut rng, request)?;
            (ItemForm::Cask(cask), Size::Medium)
        }
        // Which vessel rolled or as asked, empty or full of a water or oil.
        ItemKind::Vessel => {
            let vessel = crate::vessel::vessel_to(&mut rng, request)?;
            (ItemForm::Vessel(vessel), Size::Medium)
        }
        // Rolled doses (1 to 4 effects, or as asked), its quality from them,
        // as Alchemy would make it (`alchemy`); a paste or powder the same.
        ItemKind::Ointment | ItemKind::Paste | ItemKind::Powder => {
            use crate::potion::{MOST_EFFECTS, roll_contents};
            let effects = request.effects.unwrap_or_else(|| rng.range_u64(1, 4) as u8);
            if !(1..=MOST_EFFECTS).contains(&effects) {
                return Err(Refused(Field::Effects));
            }
            let contents = roll_contents(&mut rng, effects);
            item.quality = Some(crate::brewing::quality(&contents));
            let form = crate::brewing::OintmentForm { contents };
            match item.kind {
                ItemKind::Paste => (ItemForm::Paste(form), Size::Medium),
                ItemKind::Powder => (ItemForm::Powder(form), Size::Medium),
                _ => (ItemForm::Ointment(form), Size::Medium),
            }
        }
        // Ammunition (`shared::ranged`) of the make and shaft asked for.
        kind if kind.is_ammo() => {
            let form = crate::ranged::roll_ammo(&mut rng, kind, request.ammo, request.material);
            let refused = match request.ammo {
                Some(_) => Field::Ammo,
                None => Field::Material,
            };
            (ItemForm::Ammo(form.ok_or(Refused(refused))?), Size::Medium)
        }
        // A ranged weapon (`shared::ranged`), its main part of the material
        // asked for.
        kind if let Some(family) = kind.ranged_family() => {
            let size = size.unwrap_or(Size::Medium);
            let ranged = crate::ranged::roll_ranged(&mut rng, family, size, request.material)
                .ok_or(Refused(Field::Material))?;
            (ItemForm::Ranged(ranged), size)
        }
        // A shield (`shared::shield`) of any family, its face's main part of
        // the material asked for.
        ItemKind::Shield => {
            let size = size.unwrap_or(Size::Medium);
            let shield = crate::shield::roll_any_shield(&mut rng, size, request.material)
                .ok_or(Refused(Field::Material))?;
            (ItemForm::Shield(Box::new(shield)), size)
        }
        ItemKind::Gem => {
            let ask = GemAsk::of(request);
            ask.check(quality, true)?;
            let (gem, size) = roll_gem(&mut rng, quality, true, ask);
            (ItemForm::Gem(gem), size)
        }
        ItemKind::Ring => {
            let ask = RingAsk::of(request);
            ask.check(quality)?;
            let size = size.unwrap_or_else(|| roll_ring_size(&mut rng));
            let made_at = item.made_at;
            let mut new_gem =
                |gem, gem_size, quality| set_gem(new_id(), gem, gem_size, quality, made_at);
            let ring = roll_ring(&mut rng, quality, size, ask, &mut new_gem);
            (ItemForm::Ring(Box::new(ring)), size)
        }
        ItemKind::Necklace => {
            let ask = NecklaceAsk::of(request);
            ask.check(quality)?;
            let size = size.unwrap_or(Size::Medium);
            let made_at = item.made_at;
            let mut new_gem =
                |gem, gem_size, quality| set_gem(new_id(), gem, gem_size, quality, made_at);
            let necklace = roll_necklace(&mut rng, quality, size, ask, &mut new_gem);
            (ItemForm::Necklace(Box::new(necklace)), size)
        }
        // Blades and blunt weapons, which limits may turn into another
        // family's kind (`give_weapon.rs`).
        kind => {
            let done = match (kind.blunt_family(), kind.blade_family()) {
                (Some(family), _) => blunt_form_to(item, family, size, &mut rng, quality, request)?,
                (_, Some(family)) => blade_form_to(item, family, size, &mut rng, quality, request)?,
                _ => None,
            };
            match done {
                Some(done) => done,
                None => return Ok(()),
            }
        }
    };
    let size = size.unwrap_or(rolled_size);
    item.made = Made::for_body(item.kind, size, item.made.fingers, item.made.magical);
    item.form = Some(form);
    Ok(())
}

/// A gem for a setting, as a whole item.
fn set_gem(id: Id, gem: GemForm, size: Size, quality: Quality, made_at: Option<MadeAt>) -> Item {
    let mut stone = Item::new(id, ItemKind::Gem);
    stone.made = Made::for_body(ItemKind::Gem, size, None, false);
    stone.quality = Some(quality);
    stone.made_at = made_at;
    stone.form = Some(ItemForm::Gem(gem));
    stone
}
