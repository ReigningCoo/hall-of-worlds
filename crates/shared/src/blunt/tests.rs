use super::table::rows;
use super::*;
use crate::creature::Size;
use crate::item::Quality;
use crate::item_form::Limits;
use crate::rng::Seed;
use std::collections::BTreeMap;

const ROLLS: u64 = 4000;

fn rolled(family: Family) -> impl Iterator<Item = BluntForm> {
    (0..ROLLS).map(move |seed| roll_blunt(&mut Seed::new(seed).rng(), family, Quality::Common))
}

fn every_rolled() -> impl Iterator<Item = BluntForm> {
    Family::ALL.into_iter().flat_map(rolled)
}

/// The lightest and heaviest of each name rolled.
fn weights() -> BTreeMap<&'static str, (u32, u32)> {
    let mut weights = BTreeMap::new();
    for form in every_rolled() {
        let grams = form.grams();
        let entry = weights.entry(form.name()).or_insert((grams, grams));
        *entry = (entry.0.min(grams), entry.1.max(grams));
    }
    weights
}

#[test]
fn the_same_seed_rolls_the_same_weapon() {
    let roll = || roll_blunt(&mut Seed::new(1).rng(), Family::Mace, Quality::Common);
    assert_eq!(roll(), roll());
}

#[test]
fn every_row_can_be_made_somewhere() {
    for row in rows() {
        assert!(row.places().next().is_some(), "{} has no cell", row.name);
        assert!(!row.heads.is_empty(), "{} has no head", row.name);
    }
}

#[test]
fn every_row_is_reachable() {
    let names: Vec<_> = every_rolled().map(|form| form.name()).collect();
    for row in rows().filter(|row| !row.generic) {
        assert!(names.contains(&row.name), "{} never turns up", row.name);
    }
}

#[test]
fn every_cell_is_made() {
    let forms: Vec<_> = every_rolled().collect();
    for cell in &CELLS {
        let made = forms.iter().any(|form| {
            form.build == cell.build
                && within(cell.head, form.head)
                && within(cell.handle, form.handle)
        });
        assert!(made, "{cell:?} is never made");
    }
}

#[test]
fn nothing_is_made_outside_the_grids() {
    for form in every_rolled() {
        assert!(
            cell_of(form.build, form.head, form.handle).is_some(),
            "{form:?}"
        );
    }
}

#[test]
fn rigid_heads_stay_at_or_under_a_tenth_cut() {
    for form in every_rolled() {
        let shares = form.shares();
        assert_eq!(shares.cut + shares.stab + shares.blunt, 1000, "{form:?}");
        if form.build != Build::Lash {
            assert!(
                shares.cut <= MOST_RIGID_CUT,
                "{} cuts {}",
                form.name(),
                shares.cut
            );
        }
        assert!(shares.blunt > 0, "{form:?}");
    }
}

#[test]
fn weights_match_the_museum_pieces() {
    let weights = weights();
    let about = |name: &str, least: u32, most: u32| {
        let (light, heavy) = weights[name];
        assert!(
            least <= light && heavy <= most,
            "{name}: {light} to {heavy} g"
        );
    };
    about("Flanged Mace", 550, 1600);
    about("Horseman's Pick", 600, 1600);
    about("Pole Hammer", 1200, 4500);
    about("Quarterstaff", 600, 2000);
    about("Bullwhip", 80, 800);
    about("Brass Knuckles", 100, 550);
    about("Blackjack", 150, 650);
    about("Nunchaku", 250, 800);
    about("Sledgehammer", 500, 10_000);
}

#[test]
fn whips_crack_and_saps_are_silent() {
    for form in every_rolled() {
        match form.name() {
            "Bullwhip" | "Stockwhip" => assert_eq!(form.loudness(), Loudness::Loud),
            "Blackjack" | "Cosh" | "Sap" => assert_eq!(form.loudness(), Loudness::Silent),
            "Quarterstaff" | "Baston" => assert_eq!(form.loudness(), Loudness::Quiet),
            _ => {}
        }
    }
}

#[test]
fn tools_are_marked() {
    let tools = [
        "Hammer",
        "Mallet",
        "Sledgehammer",
        "Pickaxe",
        "Crowbar",
        "Shovel",
    ];
    for form in every_rolled() {
        if tools.contains(&form.name()) || form.name() == "Threshing Flail" {
            assert!(form.is_tool(), "{}", form.name());
        }
    }
}

#[test]
fn a_hidden_part_comes_with_its_name() {
    for form in every_rolled() {
        match form.name() {
            "Makila" => assert_eq!(form.hidden, Hidden::Spike),
            "Jitte" => assert_eq!(form.hidden, Hidden::Blade),
            "Quarterstaff" | "Mace" => assert_eq!(form.hidden, Hidden::None),
            _ => {}
        }
    }
}

#[test]
fn rolls_within_limits_keep_to_them() {
    let limits = Limits {
        fits: Some((1, 3)),
        most_grams: Some(1200),
        ..Limits::NONE
    };
    for seed in 0..400 {
        let mut rng = Seed::new(seed).rng();
        let Some(rolled) = roll_blunt_within(&mut rng, Family::Staff, Quality::Common, &limits)
        else {
            panic!("something fits");
        };
        let form = rolled.form;
        assert!(limits.allows(form.shape().scaled(rolled.size), form.grams_at(rolled.size)));
    }
}

#[test]
fn a_head_can_be_asked_for() {
    let limits = Limits {
        metal: Some(Material::Bronze),
        ..Limits::NONE
    };
    for seed in 0..200 {
        let mut rng = Seed::new(seed).rng();
        let form = roll_blunt_at_within(
            &mut rng,
            Family::Mace,
            Quality::Common,
            Size::Medium,
            &limits,
        );
        assert_eq!(form.expect("bronze maces").head_material, Material::Bronze);
    }
}

#[test]
fn a_commission_keeps_its_name() {
    let mut rng = Seed::new(3).rng();
    let rolled = commission_blunt(
        &mut rng,
        "Morning Star",
        Quality::Rare,
        Size::Large,
        &Limits::NONE,
    );
    let rolled = rolled.expect("a morning star");
    assert_eq!(
        (rolled.form.name(), rolled.size),
        ("Morning Star", Size::Large)
    );
}

#[test]
fn scaled_ones_take_their_generic_name() {
    let mut rng = Seed::new(5).rng();
    let form = roll_blunt_at(&mut rng, Family::Hammer, Quality::Common, Size::Huge);
    assert!(form.generic_only);
    assert!(
        ["War Hammer", "Maul", "Pole Hammer"].contains(&form.name()),
        "{}",
        form.name()
    );
}

#[test]
fn every_family_names_its_weapons() {
    for family in Family::ALL {
        let names = weapon_names(family);
        assert!(!names.is_empty(), "{family:?}");
        assert!(!head_materials(family).is_empty(), "{family:?}");
    }
    assert!(weapon_names(Family::Staff).contains(&"Quarterstaff"));
    assert!(weapon_names(Family::Club).contains(&"Club"));
}

#[test]
#[ignore = "prints the table's weights for calibrating"]
fn print_weights() {
    for (name, (light, heavy)) in weights() {
        println!("{name}: {light}..{heavy} g");
    }
}
