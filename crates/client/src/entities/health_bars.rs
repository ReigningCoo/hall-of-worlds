//! Health bars: under the feet of whoever `rule` says has one (owner,
//! 2026-12-23): enemies always, everyone else near a fight, hurt, pointed at
//! or targeted, in the colour of how they feel. The player's from their own
//! Health; others' from what they were last seen with (`seen`). A boss's
//! has an edge of rough metal (`edge`).

mod edge;
mod place;
mod rule;
mod seen;

use bevy::math::DVec2;
use bevy::prelude::*;
use shared::sheet::Feeling;

use super::last_fight::LastFight;
use crate::common::{Other, OwnGroup, OwnVitals, SmoothPosition, Target};
use crate::player::Player;
use crate::view3d::{HoveredToken, TokenView, ViewCamera};

pub(super) use edge::{BossEdgeMaterial, BossEdges, Ranked, make_boss_edges, width as edge_width};
pub(super) use place::{BORDER_COLOUR, Row, under_token};
use rule::{Fight, Now};
pub(super) use seen::{SeenHealth, take_health};

const EMPTY: Color = Color::srgba(0.0, 0.0, 0.0, 0.7);

/// A bar, following one token's owner.
#[derive(Component)]
pub(super) struct HealthBar(Entity);

/// The coloured part of a bar.
#[derive(Component)]
pub(super) struct HealthFill;

/// A bar as it is to be drawn now.
struct Placed {
    owner: Entity,
    node: Node,
    share: f32,
    colour: Color,
    rank: Option<Ranked>,
}

/// Places a bar under everyone in sight who has one, and takes away the rest.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn show_health_bars(
    (time, last): (Res<Time>, Res<LastFight>),
    (seen, own, group): (Res<SeenHealth>, Res<OwnVitals>, Res<OwnGroup>),
    (target, hovered): (Res<Target>, Res<HoveredToken>),
    (ui_scale, edges): (Res<UiScale>, Res<BossEdges>),
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    tokens: Query<(&TokenView, &GlobalTransform, &InheritedVisibility)>,
    owners: Query<(Option<&Other>, Has<Player>, &SmoothPosition)>,
    ranks: Query<&Ranked>,
    mut bars: Query<(Entity, &HealthBar, &mut Node, &Children)>,
    mut fills: Query<(&mut Node, &mut BackgroundColor), (With<HealthFill>, Without<HealthBar>)>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    let (camera, eye) = *camera;
    let at = |smooth: &SmoothPosition| DVec2::new(smooth.x, smooth.y);
    let fight = Fight {
        last_attack: last.0,
        player: (owners.iter())
            .find_map(|(_, player, smooth)| player.then(|| at(smooth)))
            .unwrap_or_default(),
        target: (owners.iter()).find_map(|(other, _, smooth)| {
            other
                .filter(|other| target.0 == Some(other.id))
                .map(|_| at(smooth))
        }),
    };
    let bar_of = |owner: Entity| -> Option<(f32, Color)> {
        let (other, player, smooth) = owners.get(owner).ok()?;
        let (share, attitude, targeted) = match other {
            Some(other) => (
                seen.share(other.id, now),
                rule::attitude(group.is_ours(other.id), other.feeling),
                target.0 == Some(other.id),
            ),
            None if player => {
                let told = own.0?;
                let share = told.now(now).0 / told.health.most.max(1) as f32;
                (share, rule::attitude(true, Feeling::None), false)
            }
            // Bodies, pois and the like.
            None => return None,
        };
        let why = Now {
            hurt: share < 1.0,
            chosen: targeted || hovered.0 == Some(owner),
            near_fight: fight.near(at(smooth), now),
        };
        rule::shown(attitude, why).then(|| (share, attitude.colour()))
    };
    let mut placed: Vec<Placed> = (tokens.iter())
        .filter(|(.., shown)| shown.get())
        .filter_map(|(view, token, _)| {
            let (share, colour) = bar_of(view.owner)?;
            let rank = ranks.get(view.owner).ok().copied();
            let row = Row::Health {
                edge: edge_width(rank.as_ref()),
            };
            Some(Placed {
                owner: view.owner,
                node: under_token(camera, eye, (token, view.ring_radius()), ui_scale.0, row)?,
                share,
                colour,
                rank,
            })
        })
        .collect();
    for (entity, bar, mut node, children) in &mut bars {
        let Some(index) = placed.iter().position(|new| new.owner == bar.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        let new = placed.swap_remove(index);
        *node = new.node;
        for child in children {
            if let Ok((mut fill, mut colour)) = fills.get_mut(*child) {
                fill.width = percent(new.share * 100.0);
                colour.set_if_neq(BackgroundColor(new.colour));
            }
        }
    }
    for new in placed {
        let mut bar = commands.spawn((
            HealthBar(new.owner),
            new.node,
            BackgroundColor(EMPTY),
            BorderColor::all(BORDER_COLOUR),
        ));
        bar.with_child((
            HealthFill,
            Node {
                width: percent(new.share * 100.0),
                height: percent(100.0),
                ..default()
            },
            BackgroundColor(new.colour),
        ));
        if let Some(Ranked(rank)) = new.rank {
            bar.with_child(edges.edge(rank));
        }
    }
}
