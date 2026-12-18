//! The entries down the left: one per other member (their picture, name, a
//! Health bar over a Mana bar in the vitals circle's red and blue, and a row
//! of small effect icons, the effect bar's, shaded as they run out, with its
//! popup), greyed with no bars while they are offline; and under each owner
//! their companions (companions plan PR 3), smaller and right-aligned, a pet
//! with Health only, a hireling with Mana too if it has any. The player's own
//! companions come first; not in a group, at a member's size. Drawn again
//! whenever who is shown, how they look or which effects show changes; the
//! bars are kept full by `bars.rs`, each entry built by `entry.rs`.

use bevy::prelude::*;
use shared::bonus::Effect;
use shared::companion::{CompanionKind, ShownCompanion};
use shared::id::Id;
use shared::mob::EntityLook;

use super::entry::spawn_entry;
use super::members::MembersCanvas;
use crate::common::companions::TakesGiven;
use crate::common::{OwnGroup, ServerTick};
use crate::effect_bar::timed;

/// Between entries.
const GAP: f32 = 6.0;

/// One entry as drawn.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Entry {
    pub id: Id,
    pub name: String,
    pub look: EntityLook,
    /// Offline, or knocked out: picture and name faint.
    pub faint: bool,
    /// Its Health bar, and its Mana bar.
    pub bars: (bool, bool),
    /// Effects showing now.
    pub effects: Vec<Effect>,
    /// A companion under its owner's entry: smaller and right-aligned.
    pub small: bool,
    /// One of the player's own companions: things are given to it by
    /// letting go of them on its entry (`TakesGiven`).
    pub given: Option<TakesGiven>,
}

/// What the entries show at tick `now` (`None` before it is known): the
/// player's own companions, then each other member followed by theirs.
pub(super) fn shown(group: &OwnGroup, now: Option<f64>) -> Vec<Entry> {
    let showing = |effects: Option<&Vec<Effect>>, live: bool| match (now, effects) {
        (Some(now), Some(effects)) if live => timed(effects, now).cloned().collect(),
        _ => Vec::new(),
    };
    let small = group.in_group();
    let companions_of = |owner: Option<Id>| {
        let theirs = group
            .companions
            .iter()
            .filter(move |shown| shown.look.companion.as_ref().map(|c| c.owner) == owner);
        theirs.map(move |shown| companion_entry(group, shown, small, &showing))
    };
    let mut entries: Vec<Entry> = companions_of(group.me).collect();
    for member in group.members.iter().filter(|m| Some(m.id) != group.me) {
        entries.push(Entry {
            id: member.id,
            name: member.name.clone(),
            look: member.look.clone(),
            faint: !member.online,
            bars: (member.online, member.online),
            effects: showing(group.effects.get(&member.id), member.online),
            small: false,
            given: None,
        });
        entries.extend(companions_of(Some(member.id)));
    }
    entries
}

/// A companion's entry: faint while knocked out; a pet's Health only, a
/// hireling's Mana too once it is told it has some.
fn companion_entry(
    group: &OwnGroup,
    shown: &ShownCompanion,
    small: bool,
    showing: &impl Fn(Option<&Vec<Effect>>, bool) -> Vec<Effect>,
) -> Entry {
    let look = &shown.look;
    let pet = (look.companion.as_ref()).is_some_and(|c| c.kind == CompanionKind::Pet);
    let mana = group
        .vitals
        .get(&look.id)
        .is_some_and(|told| told.mana.most > 0);
    Entry {
        id: look.id,
        name: look.name.clone().unwrap_or_default(),
        look: look.clone(),
        faint: look.companion.as_ref().is_some_and(|c| c.out),
        bars: (true, mana && !pet),
        effects: showing(Some(&shown.effects), true),
        small,
        given: (look.companion.as_ref())
            .filter(|c| Some(c.owner) == group.me)
            .map(|c| TakesGiven {
                who: look.id,
                kind: c.kind,
                creature: look.kind,
            }),
    }
}

pub(super) fn draw_entries(
    (group, clock, time): (Res<OwnGroup>, Res<ServerTick>, Res<Time>),
    canvas: Option<Single<Entity, With<MembersCanvas>>>,
    added: Query<(), Added<MembersCanvas>>,
    assets: Res<AssetServer>,
    mut drawn: Local<Vec<Entry>>,
    mut commands: Commands,
) {
    let Some(canvas) = canvas else {
        return;
    };
    let now = shown(&group, clock.now(time.elapsed_secs_f64()));
    if now == *drawn && added.is_empty() {
        return;
    }
    let column = Node {
        flex_direction: FlexDirection::Column,
        // Companions sit at the right edge, under their owner.
        align_items: AlignItems::FlexEnd,
        row_gap: px(GAP),
        ..default()
    };
    let mut canvas = commands.entity(*canvas);
    canvas.despawn_related::<Children>();
    canvas.with_children(|inside| {
        inside.spawn(column).with_children(|column| {
            for entry in &now {
                spawn_entry(column, entry, &assets);
            }
        });
    });
    *drawn = now;
}
