//! Numbers start over whoever a message says took harm or healing.

use bevy::prelude::*;

use super::look::{brightest, colour, size, words};
use super::told::{Told, Whose, told};
use crate::common::{Other, Preferences};
use crate::connection::FromServer;
use crate::player::Player;
use crate::view3d::{MODEL_SCALE, ModelAnchor, TokenView};

/// How tall a token with no model shown is taken to be, in millimetres.
const NO_MODEL_HEIGHT: f32 = 1700.0;
/// How far over the head a number starts, as a share of the model's height.
const OVER_HEAD: f32 = 0.5;
/// Which way numbers drift in turn, so several at once spread apart.
const SIDES: [f32; 4] = [1.0, -1.0, 0.5, -0.5];

/// A number floating over a token.
#[derive(Component)]
pub(super) struct Number {
    /// The token it floats over.
    pub token: Entity,
    /// How far over the token's middle it starts, in 3D units.
    pub above: f32,
    /// When it started, in seconds.
    pub born: f64,
    /// Which way it drifts, from -1 to 1.
    pub side: f32,
    pub critical: bool,
    /// Its colour at its brightest.
    pub colour: Color,
}

/// Its words, drawn centred on the number's place.
#[derive(Component)]
pub(super) struct NumberText;

/// Starts a number for each harm or healing told, over a token in sight.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_numbers(
    mut from_server: MessageReader<FromServer>,
    preferences: Res<Preferences>,
    time: Res<Time>,
    player: Query<Entity, With<Player>>,
    others: Query<(Entity, &Other)>,
    tokens: Query<(Entity, &TokenView)>,
    models: Query<&ModelAnchor>,
    mut turn: Local<usize>,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        let Some(told) = told(message).filter(|_| preferences.combat.damage_numbers) else {
            continue;
        };
        let owner = match told.whose {
            Whose::Player => player.single().ok(),
            Whose::Other(id) => {
                (others.iter()).find_map(|(e, other)| (other.id == id).then_some(e))
            }
        };
        let Some((token, view)) =
            owner.and_then(|owner| (tokens.iter()).find(|(_, view)| view.owner == owner))
        else {
            continue;
        };
        let height = (models.get(view.model_anchor()).ok())
            .and_then(|anchor| anchor.model())
            .map_or(NO_MODEL_HEIGHT, |model| model.0.height);
        let side = SIDES[*turn % SIDES.len()];
        *turn += 1;
        start(
            &mut commands,
            &told,
            (token, height * MODEL_SCALE),
            side,
            time.elapsed_secs_f64(),
        );
    }
}

/// Spawns one number over `token`, whose model is `tall` 3D units.
fn start(commands: &mut Commands, told: &Told, (token, tall): (Entity, f32), side: f32, now: f64) {
    let colour = colour(told.what).with_alpha(brightest(told.own));
    let mut font = TextFont::from_font_size(size(told));
    if told.critical {
        font = font.with_font_weight(bevy::text::FontWeight::BOLD);
    }
    let number = Number {
        token,
        above: tall * (1.0 + OVER_HEAD),
        born: now,
        side,
        critical: told.critical,
        colour,
    };
    // Its place is a point: the words are centred on it, overflowing it.
    let at = Node {
        position_type: PositionType::Absolute,
        width: px(0.0),
        height: px(0.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let shadow = TextShadow {
        offset: Vec2::splat(1.5),
        color: Color::BLACK.with_alpha(colour.alpha()),
    };
    commands
        .spawn((number, at, Visibility::Hidden))
        .with_child((
            NumberText,
            Text::new(words(told)),
            font,
            TextColor(colour),
            shadow,
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
        ));
}
