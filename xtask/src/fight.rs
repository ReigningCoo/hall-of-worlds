//! `cargo xtask fight`: thousands of fights between two equal median people,
//! by `shared::combat`'s rules (blows landing on places, through the armour
//! there, a blow off the natural zone leaving the attacker out of position),
//! printing how long they last. For balancing combat before playing it.

use std::process::ExitCode;

use shared::armour::Construction;
use shared::blade::Family;
use shared::bonus::Raised;
use shared::combat::{
    Body, Fighter, Guard, OUT_OF_POSITION_TICKS, OutOfPosition, Placed, Split, Weapon, Wielded,
};
use shared::creature::{CreatureKind, Size};
use shared::energy::ACTION_TICKS_PER_SECOND;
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
        natural: None,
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

/// One side's fight so far: Health left, when it is next ready, its attacks,
/// and until when it is out of position (in seconds).
struct Side {
    left: u64,
    ready: f64,
    attacks: u64,
    open_until: f64,
}

impl Side {
    fn new() -> Self {
        Self {
            left: HEALTH,
            ready: 0.0,
            attacks: 0,
            open_until: 0.0,
        }
    }
}

/// What one fight came to: how long it lasted, and how many blows (and of
/// them off the natural zone) were struck.
struct Outcome {
    seconds: f64,
    blows: u32,
    off_zone: u32,
}

/// Both sides striking in turn, each blow landing after its wind-up: a blow off
/// the attacker's natural zone leaves its Defence lowered for a while
/// (`OutOfPosition`, as ticks in seconds), so the other's blows do more.
/// `open` is the same fighter out of position.
fn fight(fighter: &Fighter, open: &Fighter, rng: &mut Rng) -> Outcome {
    let placed = placed();
    let open_for = OUT_OF_POSITION_TICKS as f64 / ACTION_TICKS_PER_SECOND;
    let mut sides = [Side::new(), Side::new()];
    let (mut blows, mut off_zone) = (0, 0);
    loop {
        // Whoever's next blow lands first strikes.
        let lands = |side: &Side| {
            let swing = fighter.swing(side.attacks);
            side.ready + f64::from(swing.wind_up) / ENERGY_A_SECOND
        };
        let at = lands(&sides[0]).min(lands(&sides[1]));
        let me = if lands(&sides[0]) <= lands(&sides[1]) {
            0
        } else {
            1
        };
        if at > 600.0 {
            return Outcome {
                seconds: f64::INFINITY,
                blows,
                off_zone,
            };
        }
        let swing = fighter.swing(sides[me].attacks);
        let defender = match at < sides[1 - me].open_until {
            true => open,
            false => fighter,
        };
        let hit = fighter.harm(&swing, defender, Some(&placed), rng);
        blows += 1;
        if !hit.natural {
            off_zone += 1;
            sides[me].open_until = sides[me].open_until.max(at + open_for);
        }
        let them = &mut sides[1 - me];
        them.left = them.left.saturating_sub(u64::from(hit.harm.0));
        if them.left == 0 {
            return Outcome {
                seconds: at,
                blows,
                off_zone,
            };
        }
        let side = &mut sides[me];
        side.ready += f64::from(swing.cost) / ENERGY_A_SECOND;
        side.attacks += 1;
    }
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
         face to face, both in {} torso armour): seconds until one falls, and the share of \
         blows off the natural zone",
        options.fights, options.skill, options.armour
    );
    println!(
        "{:<28} {:>6} {:>6} {:>6} {:>6} {:>6} {:>9}",
        "Both using", "least", "10%", "half", "90%", "most", "off zone"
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
        let open = Fighter {
            raised: Raised::default(),
            guard: OutOfPosition { until: 1 }.guard(Guard::NONE, 0),
            ..fighter
        };
        let mut rng = Seed::new(n as u64).derive("fight").rng();
        let outcomes: Vec<Outcome> = (0..options.fights)
            .map(|_| fight(&fighter, &open, &mut rng))
            .collect();
        let blows: u32 = outcomes.iter().map(|outcome| outcome.blows).sum();
        let off_zone: u32 = outcomes.iter().map(|outcome| outcome.off_zone).sum();
        let mut times: Vec<f64> = outcomes.iter().map(|outcome| outcome.seconds).collect();
        times.sort_by(f64::total_cmp);
        let at = |share: usize| times[(times.len() - 1) * share / 100];
        println!(
            "{:<28} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>8}%",
            arms.name,
            at(0),
            at(10),
            at(50),
            at(90),
            at(100),
            u64::from(off_zone) * 100 / u64::from(blows.max(1))
        );
    }
    ExitCode::SUCCESS
}
