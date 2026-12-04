//! The stock Give Item and shops make: of the material asked for, or rolled
//! from the seed, the same on both sides so the preview shows what is given.

use super::{Stock, StockForm};
use crate::clothing::Weave;
use crate::fibre::Fibre;
use crate::glass::GlassColour;
use crate::item_form::{Field, Refused};
use crate::livestock::{Cure, Hunted, Livestock};
use crate::material::Material;
use crate::rng::Seed;

/// Every animal with a hide, kept then hunted, in the tables' order, by key;
/// with fur only those cured as pelts.
pub fn hide_animals(material: Material) -> Vec<&'static str> {
    let kept =
        (Livestock::built_in().iter()).filter_map(|def| Some((&def.key, def.hide.as_ref()?)));
    let hunted = (Hunted::built_in().iter()).filter_map(|def| Some((&def.key, def.hide.as_ref()?)));
    kept.chain(hunted)
        .filter(|(_, hide)| material != Material::Fur || hide.cure == Cure::Pelt)
        .map(|(key, _)| key.as_str())
        .collect()
}

/// A piece of `stock` of its usual weight, of the material asked for or one
/// rolled from `seed`; leather's animal, raw fibre's fibre (the commoner more
/// often) and cloth's weave rolled too. Refused
/// for a material it can't be.
pub fn dev_stock(stock: Stock, asked: Option<Material>, seed: Seed) -> Result<StockForm, Refused> {
    let materials = stock.materials();
    let material = match asked {
        Some(material) if materials.contains(&material) => material,
        Some(_) => return Err(Refused(Field::Material)),
        None => {
            let at = seed.derive("dev stock").value() % materials.len() as u64;
            materials[at as usize]
        }
    };
    let source = match stock {
        Stock::Leather => {
            let animals = hide_animals(material);
            let at = seed.derive("stock animal").value() % animals.len().max(1) as u64;
            animals.get(at as usize).map(|key| (*key).to_owned())
        }
        Stock::Fibre => {
            let fibres: Vec<_> = (Fibre::of_thread(material))
                .map(|fibre| (fibre, fibre.often()))
                .collect();
            let fibre = seed.derive("stock fibre").rng().pick_weighted(&fibres);
            Some(fibre.key().to_owned())
        }
        // Glass's colour, the plainest most often (`GlassColour::often`).
        Stock::Glass => Some(glass_colour(seed).key().to_owned()),
        _ => None,
    };
    let weave = (stock == Stock::Cloth).then(|| weave_of(material, seed));
    Ok(StockForm {
        stock,
        material,
        source,
        weave,
        grams: stock.usual_grams(),
        wood: None,
        pattern: None,
        textile: None,
    })
}

/// Cloth's weave: mostly plain; twill of any woven fibre; velvet of silk or
/// wool, brocade and damask of silk, as clothes have them (`clothing::cloth`).
fn weave_of(material: Material, seed: Seed) -> Weave {
    let mut weaves = vec![(Weave::Plain, 85)];
    if material != Material::Felt {
        weaves.push((Weave::Twill, 10));
    }
    if matches!(material, Material::Silk | Material::Wool) {
        weaves.push((Weave::Velvet, 5));
    }
    if material == Material::Silk {
        weaves.extend([(Weave::Brocade, 5), (Weave::Damask, 5)]);
    }
    seed.derive("stock weave").rng().pick_weighted(&weaves)
}

/// A colour of glass rolled from `seed`, the commoner more often: shops'
/// and Give Item's.
pub fn glass_colour(seed: Seed) -> GlassColour {
    let colours: Vec<_> = (GlassColour::ALL.into_iter())
        .map(|colour| (colour, colour.often()))
        .collect();
    seed.derive("stock glass").rng().pick_weighted(&colours)
}
