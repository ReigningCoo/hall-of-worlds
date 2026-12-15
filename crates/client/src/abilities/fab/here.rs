//! At a spot on the ground in the menu of choices (FAB menu plan PR 3):
//! Shoot here (Ranged Attack at the cell's middle, as choosing a spot does)
//! and Cast ▸ with the bar's spells that start with a Point, cast ahead
//! once turned to the cell. Greyed when they can't be used, out of reach
//! beyond the shot's range or a clear line (Point's range for spells),
//! which walks beside the cell first (`at_cell.rs`).

use bevy::prelude::*;
use shared::ability::{Ability, BAR_SLOTS, BarThing};
use shared::ranged::{clear_shot, shot_range};
use shared::spell::{POINT_RANGE, Where, auto_name};
use shared::spot::Spot;

use super::super::icons::icon_path;
use super::super::own_bar::OwnBar;
use super::super::peace::Peace;
use super::super::spells::{can_cast, spell_of};
use super::at_cell::{Doing, GoingTo, Job, act, start};
use super::{CAST, icon_name};
use crate::character::{CharacterSheet, WithBonuses};
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing,
    MAGIC_ICON, MapPosition, OwnVitals, SpotPosition, Wording, fab_slot, spell_icon,
};
use crate::inventory::Carried;
use crate::player::{Player, TravelTo};

const SHOOT: &str = "here.shoot";
/// Each spell's key before its slot on the bar.
const CAST_HERE: &str = "here.cast.";

/// The ground cell the menu is about, if it can be walked to.
fn ground_cell(menu: &FabMenu) -> Option<(i64, i64)> {
    let target = menu.target()?;
    let ground = target.thing == FabThing::Ground && target.has(FabCategory::Walkable);
    target.cell.filter(|_| ground)
}

/// Whether a shot from `from` reaches `to`.
fn shot_reaches(level: &shared::dungeon::Level, from: Spot, to: Spot, range: u64) -> bool {
    from.distance(to) <= range && clear_shot(level, from, to)
}

/// Offers Shoot here and Cast ▸ on ground that can be walked to.
#[allow(clippy::too_many_arguments)]
pub(in crate::abilities) fn offer_here(
    mut menu: ResMut<FabMenu>,
    (carried, sheet, bonused): (Res<Carried>, Res<CharacterSheet>, Res<WithBonuses>),
    (bar, vitals, time, peace): (Res<OwnBar>, Res<OwnVitals>, Res<Time>, Res<Peace>),
    (dungeon, wording): (Res<CurrentDungeon>, Res<Wording>),
    player: Single<&SpotPosition, With<Player>>,
) {
    let Some(cell) = ground_cell(&menu) else {
        return;
    };
    let (from, to) = (player.0, Spot::middle_of(cell));
    let strength = (bonused.0.as_ref()).unwrap_or(&sheet.0.attributes).strength;
    let shoot = Ability::RangedAttack;
    let state = match shot_range(&carried.0, strength) {
        _ if peace.refuses(shoot) => FabState::Unable("No fighting here".to_owned()),
        None => FabState::Unable("Nothing to shoot or throw".to_owned()),
        Some(_) if !shoot.can_use(&carried.0, &sheet.0) => {
            FabState::Unable("Nothing to shoot or throw".to_owned())
        }
        Some(range) if shot_reaches(&dungeon.level, from, to, range) => FabState::Ready,
        Some(_) => FabState::OutOfReach("Out of range".to_owned()),
    };
    let icon = FabIcon::Icon(icon_name(icon_path(shoot)));
    let item = FabItem::new(SHOOT, icon, "Shoot here", fab_slot::SHOOT_HERE);
    menu.offer(item.with_state(state));
    let now = time.elapsed_secs_f64();
    let mut items = Vec::new();
    for (index, slot) in bar.0.slots[..BAR_SLOTS].iter().enumerate() {
        let Some(BarThing::Spell(key)) = slot.map(|slot| slot.thing) else {
            continue;
        };
        let Some(spell) = spell_of(key, &sheet.0) else {
            continue;
        };
        if spell
            .first_where()
            .is_none_or(|step| step.place != Where::Point)
        {
            continue;
        }
        let state = if !can_cast(key, &sheet.0, (&vitals, now), peace.0) {
            FabState::Unable("Can't cast it now".to_owned())
        } else if from.distance(to) <= POINT_RANGE {
            FabState::Ready
        } else {
            FabState::OutOfReach("Too far".to_owned())
        };
        let kept = sheet.0.spellbook.by_key(key);
        let name = kept.and_then(|kept| kept.name.clone());
        let name = name.unwrap_or_else(|| auto_name(spell, &wording.0));
        let icon = FabIcon::Icon(icon_name(spell_icon(spell)));
        let item = FabItem::new(format!("{CAST_HERE}{index}"), icon, name, index as u16);
        items.push(item.in_group(CAST).with_state(state));
    }
    let group = FabItem::new(
        CAST,
        FabIcon::Icon(icon_name(MAGIC_ICON)),
        "Cast",
        fab_slot::CAST,
    );
    menu.offer(match items.is_empty() {
        true => group.with_state(FabState::Unable("No Point spells on the bar".to_owned())),
        false => group,
    });
    for item in items {
        menu.offer(item);
    }
}

/// What a key picked here stands for, and the spot to shoot at.
fn thing_of(key: &str, bar: &OwnBar, at: Spot) -> Option<(BarThing, Option<Spot>)> {
    if key == SHOOT {
        return Some((Ability::RangedAttack.into(), Some(at)));
    }
    let index: usize = key.strip_prefix(CAST_HERE)?.parse().ok()?;
    let slot = bar.0.slots[..BAR_SLOTS].get(index)?.as_ref()?;
    matches!(slot.thing, BarThing::Spell(_)).then_some((slot.thing, None))
}

/// Shoot here or a spell picked: turned to the spot and done now when in
/// reach, else beside the cell.
#[allow(clippy::too_many_arguments)]
pub(in crate::abilities) fn here_chosen(
    mut chosen: MessageReader<FabChosen>,
    (bar, dungeon): (Res<OwnBar>, Res<CurrentDungeon>),
    player: Single<&MapPosition, With<Player>>,
    mut going: ResMut<GoingTo>,
    mut travel: MessageWriter<TravelTo>,
    mut doing: Doing,
) {
    for chosen in chosen.read() {
        let Some(cell) = chosen.target.cell else {
            continue;
        };
        let Some((thing, aimed)) = thing_of(&chosen.key, &bar, Spot::middle_of(cell)) else {
            continue;
        };
        // Spells go ahead, at no one.
        doing.1.0 = None;
        let job = Job {
            cell,
            thing,
            aimed,
            extinguish: false,
        };
        match chosen.walk {
            false => act(job, (player.x, player.y), &mut doing),
            true => start(
                job,
                (&*dungeon, &**player),
                &mut going,
                &mut travel,
                &mut doing,
            ),
        }
    }
}
