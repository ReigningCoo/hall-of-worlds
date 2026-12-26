//! `cargo xtask fight`: thousands of fights between two equal median people,
//! by `shared::combat`'s rules (blows landing on places, through the armour
//! there, a blow off the natural zone leaving the attacker out of position),
//! printing how long they last; or, with `boss=<tier>`, between one and a boss
//! of their kind (`fight/boss.rs`), and how often the boss wins. For balancing
//! combat before playing it.

use std::process::ExitCode;

use shared::armour::Construction;
use shared::bonus::Raised;
use shared::combat::{Body, Fighter, Guard, OUT_OF_POSITION_TICKS, OutOfPosition, Placed};
use shared::creature::{CreatureKind, Size};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::facing::Heading;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{ItemForm, ItemOrder, make_item};
use shared::material::Material;
use shared::mob::{BossRank, boss_attributes};
use shared::rng::{Rng, Seed};
use shared::sheet::Attributes;
use shared::skill::{SkillId, Skills};
use shared::spot::Spot;

mod arms;
mod boss;

use arms::arms;
use boss::{boss_health, tier_named};

/// Energy gained a second at normal speed: 210 a tick, 20 ticks a second.
const ENERGY_A_SECOND: f64 = 4200.0;
/// A median creature's Health, in thousandths.
const HEALTH: u64 = 20_000;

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
        high: false,
        swims: false,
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
    fn new(health: u64) -> Self {
        Self {
            left: health,
            ready: 0.0,
            attacks: 0,
            open_until: 0.0,
        }
    }
}

/// What one fight came to: how long it lasted, and how many blows (and of
/// them off the natural zone) were struck, and which side won.
struct Outcome {
    seconds: f64,
    winner: Option<usize>,
    blows: u32,
    off_zone: u32,
}

/// Who stands on one side: the fighter, the same one out of position, and
/// their Health in thousandths.
struct Corner<'a> {
    fighter: Fighter<'a>,
    open: Fighter<'a>,
    health: u64,
}

/// Both sides striking in turn, each blow landing after its wind-up: a blow off
/// the attacker's natural zone leaves its Defence lowered for a while
/// (`OutOfPosition`, as ticks in seconds), so the other's blows do more.
fn fight(corners: &[Corner; 2], rng: &mut Rng) -> Outcome {
    let placed = placed();
    let open_for = OUT_OF_POSITION_TICKS as f64 / ACTION_TICKS_PER_SECOND;
    let mut sides = [0, 1].map(|n: usize| Side::new(corners[n].health));
    let (mut blows, mut off_zone) = (0, 0);
    loop {
        // Whoever's next blow lands first strikes.
        let lands = |n: usize| {
            let swing = corners[n].fighter.swing(sides[n].attacks);
            sides[n].ready + f64::from(swing.wind_up) / ENERGY_A_SECOND
        };
        let at = lands(0).min(lands(1));
        let me = if lands(0) <= lands(1) { 0 } else { 1 };
        if at > 600.0 {
            return Outcome {
                seconds: f64::INFINITY,
                winner: None,
                blows,
                off_zone,
            };
        }
        let (fighter, them) = (&corners[me].fighter, &corners[1 - me]);
        let swing = fighter.swing(sides[me].attacks);
        let defender = match at < sides[1 - me].open_until {
            true => &them.open,
            false => &them.fighter,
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
                winner: Some(me),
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
    /// The tier of the boss on one side, if there is one.
    boss: Option<Quality>,
}

fn options(args: &[String]) -> Option<Options> {
    let mut options = Options {
        fights: 2000,
        armour: "none".into(),
        skill: 0,
        boss: None,
    };
    for arg in args {
        match arg.split_once('=') {
            Some(("fights", n)) => options.fights = n.parse().ok()?,
            Some(("armour", name)) => options.armour = name.into(),
            Some(("skill", n)) => options.skill = n.parse().ok()?,
            Some(("boss", name)) => options.boss = Some(tier_named(name)?),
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
             [skill=0] [boss=common|uncommon|rare|epic|legendary]"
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
    let attributes = Attributes::all(100);
    let others = match options.boss {
        Some(tier) => boss_attributes(attributes, tier),
        None => attributes,
    };
    let others_health = match options.boss {
        Some(_) => boss_health(&others, BossRank::Silver),
        None => HEALTH,
    };
    if let Some(tier) = options.boss {
        println!(
            "One of them is a boss: {tier:?}, attributes {}, {:.1} Health",
            others.strength,
            others_health as f64 / 1000.0
        );
    }
    println!(
        "{:<28} {:>6} {:>6} {:>6} {:>6} {:>6} {:>9} {:>11}",
        "Both using", "least", "10%", "half", "90%", "most", "off zone", "second wins"
    );
    for (n, arms) in arms().iter().enumerate() {
        let skills = skills(options.skill, arms.dual);
        let corner = |attributes, health| {
            let fighter = Fighter {
                form: None,
                kind: CreatureKind::Human,
                attributes,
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
            Corner {
                fighter,
                open,
                health,
            }
        };
        let corners = [corner(&attributes, HEALTH), corner(&others, others_health)];
        let mut rng = Seed::new(n as u64).derive("fight").rng();
        let outcomes: Vec<Outcome> = (0..options.fights)
            .map(|_| fight(&corners, &mut rng))
            .collect();
        let blows: u32 = outcomes.iter().map(|outcome| outcome.blows).sum();
        let off_zone: u32 = outcomes.iter().map(|outcome| outcome.off_zone).sum();
        let second = outcomes.iter().filter(|o| o.winner == Some(1)).count();
        let mut times: Vec<f64> = outcomes.iter().map(|outcome| outcome.seconds).collect();
        times.sort_by(f64::total_cmp);
        let at = |share: usize| times[(times.len() - 1) * share / 100];
        println!(
            "{:<28} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>8}% {:>10}%",
            arms.name,
            at(0),
            at(10),
            at(50),
            at(90),
            at(100),
            u64::from(off_zone) * 100 / u64::from(blows.max(1)),
            second * 100 / options.fights.max(1)
        );
    }
    ExitCode::SUCCESS
}
