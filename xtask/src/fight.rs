//! `cargo xtask fight`: thousands of fights between two equal median people,
//! by `shared::combat`'s rules (blows landing on places, through the armour
//! there), printing how long they last. For balancing combat before playing it.

use std::process::ExitCode;

use shared::armour::Construction;
use shared::blade::Family;
use shared::bonus::Raised;
use shared::combat::{Body, Fighter, Guard, Placed, Split, Weapon, Wielded};
use shared::creature::{CreatureKind, Size};
use shared::facing::Heading;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{ItemForm, ItemOrder, make_item};
use shared::material::Material;
use shared::rng::{Rng, Seed};
use shared::sheet::Attributes;
use shared::skill::{SkillId, Skills};
use shared::spot::Spot;

/// Energy gained a second at normal speed: 210 a tick, 20 ticks a second.
const ENERGY_A_SECOND: f64 = 4200.0;
/// A median creature's Health, in thousandths.
const HEALTH: u64 = 20_000;

/// What one side fights with: a weapon in one hand or one in each.
struct Arms {
    name: &'static str,
    wielded: Wielded,
    /// Dual wielding skill as a percentage, when there are two.
    dual: u32,
}

fn blade(family: Family, grams: u32, length_mm: u32, split: Split) -> Weapon {
    Weapon {
        family: Some(family),
        grams,
        length_mm,
        quality: Quality::Common,
        metal_tier: 2,
        skill: None,
        split,
    }
}

fn arms() -> Vec<Arms> {
    let dagger = blade(Family::Dagger, 300, 350, Split::new(400, 600, 0));
    let sword = blade(Family::Sword, 1200, 1000, Split::new(600, 300, 100));
    let polearm = blade(Family::Polearm, 2600, 2200, Split::new(400, 450, 150));
    let one = |name, main| Arms {
        name,
        wielded: Wielded { main, off: None },
        dual: 0,
    };
    let two = |name, dual| Arms {
        name,
        wielded: Wielded {
            main: sword,
            off: Some(dagger),
        },
        dual,
    };
    vec![
        one("Bare hands", Weapon::UNARMED),
        one("Dagger (300 g)", dagger),
        one("Sword (1.2 kg)", sword),
        one("Polearm (2.6 kg)", polearm),
        two("Sword + dagger, untrained", 0),
        two("Sword + dagger, mastered", 100),
    ]
}

/// A Common torso armour of this make, front and back.
fn torso(construction: Construction, material: Material) -> Item {
    let mut item = make_item(
        &ItemOrder::plain(ItemKind::TorsoArmour, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(3),
        None,
        &mut || Id::for_test(2),
    );
    if let Some(ItemForm::Torso(form)) = item.form.as_mut() {
        form.construction = construction;
        form.material = material;
        form.back = true;
    }
    item
}

fn armour(name: &str) -> Option<Vec<Item>> {
    let make = match name {
        "none" => return Some(Vec::new()),
        "padded" => (Construction::Padded, Material::Linen),
        "leather" => (Construction::Leather, Material::HardenedLeather),
        "mail" => (Construction::Mail, Material::Steel),
        "plate" => (Construction::Plate, Material::Steel),
        _ => return None,
    };
    Some(vec![torso(make.0, make.1)])
}

/// Two people a step apart, facing each other.
fn placed() -> Placed {
    let body = |x| Body {
        at: Spot::middle_of((x, 0)),
        height: 0,
        size: Size::Medium,
    };
    Placed {
        attacker: body(0),
        target: body(1),
        heading: Heading::WEST,
    }
}

/// How long one side takes to bring the other down, the seconds its blows land.
fn time_to_kill(attacker: &Fighter, defender: &Fighter, rng: &mut Rng) -> f64 {
    let placed = placed();
    let (mut left, mut ready) = (HEALTH, 0.0);
    for n in 0.. {
        let swing = attacker.swing(n);
        let lands = ready + f64::from(swing.wind_up) / ENERGY_A_SECOND;
        if lands > 600.0 {
            break;
        }
        let hit = attacker.harm(&swing, defender, Some(&placed), rng);
        left = left.saturating_sub(u64::from(hit.harm.0));
        if left == 0 {
            return lands;
        }
        ready += f64::from(swing.cost) / ENERGY_A_SECOND;
    }
    f64::INFINITY
}

struct Options {
    fights: usize,
    armour: String,
    skill: u32,
}

fn options(args: &[String]) -> Option<Options> {
    let mut options = Options {
        fights: 2000,
        armour: "none".into(),
        skill: 0,
    };
    for arg in args {
        match arg.split_once('=') {
            Some(("fights", n)) => options.fights = n.parse().ok()?,
            Some(("armour", name)) => options.armour = name.into(),
            Some(("skill", n)) => options.skill = n.parse().ok()?,
            _ => return None,
        }
    }
    Some(options)
}

fn skills(percent: u32, dual: u32) -> Skills {
    let mut skills = Skills::default();
    skills.set_all(percent);
    if let Some(id) = SkillId::find("combat/melee/dual") {
        skills.set_percent(id, dual.max(percent));
    }
    skills
}

pub fn run(args: &[String]) -> ExitCode {
    let Some(options) = options(args) else {
        eprintln!(
            "Usage: cargo xtask fight [fights=2000] [armour=none|padded|leather|mail|plate] \
             [skill=0]"
        );
        return ExitCode::FAILURE;
    };
    let Some(worn) = armour(&options.armour) else {
        eprintln!("armour is none, padded, leather, mail or plate (a torso piece, Common)");
        return ExitCode::FAILURE;
    };
    println!(
        "{} fights a side between equal median people (20 Health, skills {}%, a step apart \
         face to face, both in {} torso armour): seconds until one falls",
        options.fights, options.skill, options.armour
    );
    println!(
        "{:<28} {:>6} {:>6} {:>6} {:>6} {:>6}",
        "Both using", "least", "10%", "half", "90%", "most"
    );
    let attributes = Attributes::all(100);
    for (n, arms) in arms().iter().enumerate() {
        let skills = skills(options.skill, arms.dual);
        let fighter = Fighter {
            kind: CreatureKind::Human,
            attributes: &attributes,
            skills: Some(&skills),
            raised: Raised::default(),
            wielded: arms.wielded,
            guard: Guard::NONE,
            worn: &worn,
        };
        let mut rng = Seed::new(n as u64).derive("fight").rng();
        let mut times: Vec<f64> = (0..options.fights)
            .map(|_| {
                // A fight ends when the quicker of the two lands the last blow.
                let one = time_to_kill(&fighter, &fighter, &mut rng);
                let other = time_to_kill(&fighter, &fighter, &mut rng);
                one.min(other)
            })
            .collect();
        times.sort_by(f64::total_cmp);
        let at = |share: usize| times[(times.len() - 1) * share / 100];
        println!(
            "{:<28} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.1}",
            arms.name,
            at(0),
            at(10),
            at(50),
            at(90),
            at(100)
        );
    }
    ExitCode::SUCCESS
}
