//! `look_of`: what can be seen of an item, from its kind and form.

use shared::item::{Item, ItemKind};
use shared::item_form::ItemForm;
use shared::material::Material;

use super::look::{Look, RingLook, setting_looks};

/// How this item looks, if it has a form to go by.
pub fn look_of(item: &Item) -> Option<Look> {
    if let Some(skin) = super::Skin::of_ware(item) {
        return Some(Look::Ware(item.kind, skin));
    }
    match item.kind {
        ItemKind::Parcel => return Some(Look::Parcel),
        ItemKind::Keepsake => return Some(Look::Keepsake),
        ItemKind::Backpack => return Some(Look::Backpack),
        ItemKind::Bag => return Some(Look::Bag),
        ItemKind::Pouch => return Some(Look::Pouch),
        ItemKind::Keyring => return Some(Look::Keyring),
        ItemKind::Key => return Some(Look::Key(super::KeyLook::of(item))),
        ItemKind::HerbPouch => return Some(Look::HerbPouch),
        _ if let Some(shared::item_form::ItemForm::Tack(tack)) = &item.form => {
            return Some(Look::Tack(*tack));
        }
        ItemKind::CopperCoin => return Some(Look::Coin(Material::Copper)),
        ItemKind::SilverCoin => return Some(Look::Coin(Material::Silver)),
        ItemKind::GoldCoin => return Some(Look::Coin(Material::Gold)),
        kind @ (ItemKind::Cauldron
        | ItemKind::MortarAndPestle
        | ItemKind::Retort
        | ItemKind::Alembic
        | ItemKind::Cupel
        | ItemKind::Filter
        | ItemKind::Pelican
        | ItemKind::OilPress
        | ItemKind::Tap
        | ItemKind::Lantern
        | ItemKind::Pan
        | ItemKind::Bowl
        | ItemKind::Sieve
        | ItemKind::Saw
        | ItemKind::Froe
        | ItemKind::Drawknife
        | ItemKind::Chisel
        | ItemKind::Anvil
        | ItemKind::SmallAnvil
        | ItemKind::SlackTub
        | ItemKind::Grindstone
        | ItemKind::Tongs
        | ItemKind::SwageBlock
        | ItemKind::Stakes
        | ItemKind::DrawPlate
        | ItemKind::MailPliers
        | ItemKind::Files
        | ItemKind::Vise
        | ItemKind::SmithsCrucible
        | ItemKind::Moulds
        | ItemKind::RoundKnife
        | ItemKind::Awl
        | ItemKind::Last
        | ItemKind::Stamps
        | ItemKind::Cards
        | ItemKind::Spindle
        | ItemKind::BandLoom
        | ItemKind::Vat
        | ItemKind::Shears
        | ItemKind::Needle
        | ItemKind::JewellersHammer
        | ItemKind::Pliers
        | ItemKind::Blowpipe
        | ItemKind::Graver
        | ItemKind::Burnisher
        | ItemKind::GlassPot
        | ItemKind::BlowingIron
        | ItemKind::Jacks
        | ItemKind::Pontil
        | ItemKind::WedgingWire
        | ItemKind::TurningTool
        | ItemKind::GlazeMop
        | ItemKind::Whetstone) => {
            return Some(Look::Tool(kind));
        }
        kind if super::ranged::is_gear(kind) => return Some(Look::Gear(kind)),
        // It has no form of its own: every one looks alike.
        ItemKind::Cloak => {
            let shape = item.shape();
            let cloak = shared::clothing::ClothingForm::CLOAK;
            return Some(Look::Clothing {
                clothing: super::ClothingLook::new(cloak, (shape.width, shape.height)),
                quality: item.quality,
            });
        }
        ItemKind::Yeast => return Some(Look::Yeast),
        ItemKind::Dyestuff => {
            return item.dyestuff().map(|form| Look::Dyestuff(form.dyestuff));
        }
        ItemKind::Colourant => {
            return item.colourant().map(|form| Look::Colourant(form.colourant));
        }
        ItemKind::Glaze => return item.glaze().map(|form| Look::Glaze(form.glaze)),
        ItemKind::Recipe => {
            let craft = item.recipe().map(|form| form.craft).unwrap_or_default();
            return Some(Look::Recipe(super::ScrollLook { craft }));
        }
        ItemKind::SpellScroll => return Some(Look::SpellScroll),
        kind @ (ItemKind::Salt
        | ItemKind::Sulphur
        | ItemKind::Mercury
        | ItemKind::Ash
        | ItemKind::Tanbark
        | ItemKind::Alum
        | ItemKind::AlumStone
        | ItemKind::Sand
        | ItemKind::Soda
        | ItemKind::Lime
        | ItemKind::Grog) => {
            return Some(Look::Solid(kind));
        }
        kind @ (ItemKind::Bread | ItemKind::DwarvenBread | ItemKind::RawMeat) => {
            return Some(Look::Food(kind));
        }
        // Parts taken from corpses (`shared::butchery`); the raw meat's
        // placeholder for one without its form.
        ItemKind::Meat | ItemKind::AnimalPart => {
            let look = super::ButcheredLook::of(item);
            return Some(look.map_or(Look::Food(ItemKind::RawMeat), Look::Butchered));
        }
        ItemKind::Spoiled => return item.spoiled().map(|form| Look::Spoiled(form.spoils)),
        // A pet for sale: the animal (companions plan PR 7).
        ItemKind::Pet => return item.pet().and_then(super::pet::pet_look),
        _ => {}
    }
    // Blanks before stock, which draws any other work piece.
    if let Some(blank) = super::JewelBlankLook::of(item) {
        return Some(Look::JewelBlank(blank));
    }
    if let Some(blank) = super::BlankLook::of(item) {
        return Some(Look::Blank(blank));
    }
    if let Some(stock) = super::stock::StockLook::of(item) {
        return Some(Look::Stock(stock));
    }
    if let Some(flour) = super::FlourLook::of(item) {
        return Some(Look::Flour(flour));
    }
    if let Some(dish) = super::DishLook::of(item) {
        return Some(Look::Dish(dish));
    }
    if let Some(egg) = super::EggLook::of(item) {
        return Some(Look::Egg(egg));
    }
    if let Some(vessel) = item.vessel() {
        return Some(Look::Vessel(vessel.vessel, super::Skin::of_vessel(item)));
    }
    if let Some(log) = item.log() {
        return Some(Look::Log(log.wood));
    }
    if let Some(kindling) = item.kindling() {
        return Some(Look::Kindling(kindling.wood));
    }
    if let Some(ItemForm::Sheath(form)) = &item.form {
        return Some(Look::Sheath(super::SheathLook::new(*form, item.quality)));
    }
    if let Some(lace) = super::LaceLook::of(item) {
        return Some(Look::Lace(lace));
    }
    if let Some(trap) = super::trap::TrapLook::of(item) {
        return Some(Look::Trap(trap));
    }
    if let Some(part) = super::PartLook::of(item) {
        return Some(Look::Part(part));
    }
    if let Some(ItemForm::Furniture(form)) = &item.form {
        return Some(Look::Furniture(*form));
    }
    if let Some(cask) = item.cask() {
        return Some(Look::Cask(cask.look()));
    }
    if let Some(bottle) = item.bottle() {
        return Some(Look::Bottle {
            bottle: super::BottleLook::of(bottle),
            liquid: super::LiquidLook::of_bottle(bottle),
        });
    }
    if let Some(ointment) = item.ointment() {
        let salve = super::LiquidLook::of(&ointment.contents);
        return Some(Look::Ointment(salve));
    }
    if let Some(paste) = item.paste() {
        return Some(Look::Paste(super::LiquidLook::of(&paste.contents)));
    }
    if let Some(powder) = item.powder() {
        return Some(Look::Powder(super::LiquidLook::of(&powder.contents)));
    }
    if let Some(fruit) = item.fruit() {
        return Some(Look::Fruit(super::FruitItemLook::of(fruit)));
    }
    if let Some(vegetable) = item.vegetable() {
        return Some(Look::Vegetable(super::VegetableItemLook::of(vegetable)));
    }
    if let Some(fungus) = item.fungus() {
        return Some(Look::Fungus(super::FungusItemLook::of(fungus)));
    }
    if let Some(herb) = item.herb() {
        return Some(Look::Herb(super::HerbLook::of(herb)));
    }
    let quality = item.quality;
    match item.form.as_ref()? {
        ItemForm::Blade(form) => Some(super::looks::blade_look(item, form)),
        ItemForm::Blunt(form) => Some(Look::Blunt {
            blunt: super::blunt::blunt_look(item, form),
            quality,
        }),
        ItemForm::Shield(form) => Some(Look::Shield {
            shield: super::shield::shield_look(item, form),
            quality,
        }),
        ItemForm::Ranged(form) => Some(Look::Ranged {
            ranged: super::ranged::ranged_look(item, form),
            quality,
        }),
        ItemForm::Ammo(form) => Some(Look::Ammo(super::ranged::ammo_look(item, form))),
        ItemForm::Gem(gem) => Some(Look::Gem { gem: *gem, quality }),
        ItemForm::Ring(ring) => Some(Look::Ring {
            ring: RingLook {
                metal: ring.metal,
                profile: ring.profile,
                width: ring.width,
                pattern: ring.pattern,
                settings: setting_looks(&ring.settings, item.made.size),
            },
            quality,
        }),
        ItemForm::Necklace(necklace) => Some(Look::Necklace {
            necklace: super::NecklaceLook::new(necklace, item.made.size),
            quality,
        }),
        ItemForm::Under(form) => {
            let shape = item.shape();
            Some(Look::Under {
                under: super::UnderLook::new(*form, (shape.width, shape.height)),
                quality,
            })
        }
        ItemForm::Clothing(form) => {
            let shape = item.shape();
            Some(Look::Clothing {
                clothing: super::ClothingLook::new(*form, (shape.width, shape.height))
                    .with_digits(shared::armour::hands::Hand::digits(item.made.fingers)),
                quality,
            })
        }
        ItemForm::Footwear(form) => {
            let shape = item.shape();
            Some(Look::Footwear {
                footwear: super::FootwearLook::new(*form, (shape.width, shape.height)),
                quality,
            })
        }
        _ => super::looks::armour_look(item),
    }
}
