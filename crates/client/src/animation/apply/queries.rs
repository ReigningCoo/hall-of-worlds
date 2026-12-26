//! What posing models reads: their joints, their anchors, and what each one's
//! owner is doing.

use bevy::prelude::*;

use super::super::action::{Doing, Flinching, Shaking, Sitting, SpellCast};
use super::super::busking::Busking;
use super::super::stride::Walker;
use crate::common::{
    Abed, Acting, Asleep, Breathing, CurrentDungeon, Flies, GameView, Gripping, Lying, MapPosition,
    Other, Sneaking, Sneaks,
};
use crate::player::Player;
use crate::view3d::{ModelAnchor, ModelJoint, TokenView};
/// The models' joints, apart from the anchors and token views whose places are read.
pub(super) type Joints<'w, 's> = Query<
    'w,
    's,
    (&'static ModelJoint, &'static mut Transform),
    (Without<ModelAnchor>, Without<TokenView>),
>;

/// What each model's owner is doing: acting, casting, who they are,
/// flinching or shaking, busy, and where they stand.
pub(super) type Owners<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Acting>,
        Option<&'static SpellCast>,
        Option<&'static Other>,
        (
            Option<&'static Flinching>,
            Option<&'static Shaking>,
            Option<&'static Flies>,
            Has<Busking>,
            Option<&'static Abed>,
            Has<Asleep>,
            Has<Gripping>,
        ),
        (Option<&'static Doing>, Option<&'static Breathing>),
        Option<&'static MapPosition>,
    ),
>;

/// Each model's anchor, its walker and sitting once given them.
pub(super) type Anchors<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ModelAnchor,
        &'static ChildOf,
        &'static Transform,
        Option<&'static mut Walker>,
        Option<&'static mut Sitting>,
    ),
>;

/// Every token, and where it is.
pub(super) type Views<'w, 's> =
    Query<'w, 's, (&'static TokenView, &'static Transform), Without<ModelAnchor>>;

/// Where everyone up and about stands.
pub(super) fn alive(
    views: &Views,
    owners: &Owners,
    lying: &Query<(), With<Lying>>,
    players: &Query<(), With<Player>>,
) -> impl Iterator<Item = Vec3> {
    (views.iter())
        .filter(|(view, _)| !lying.contains(view.owner))
        .filter(|(view, _)| {
            let someone = owners
                .get(view.owner)
                .is_ok_and(|(_, _, other, ..)| other.is_some());
            someone || players.contains(view.owner)
        })
        .map(|(_, placed)| placed.translation)
}

/// The level seats are looked for on, while inside a site.
pub(super) type Seats<'w> = (Res<'w, CurrentDungeon>, Res<'w, State<GameView>>);

/// Who sneaks: the player while `Sneaking`, others with `Sneaks`.
pub(super) type Sneakers<'w, 's> = (
    Res<'w, Sneaking>,
    Query<'w, 's, (), With<Player>>,
    Query<'w, 's, (), With<Sneaks>>,
);
