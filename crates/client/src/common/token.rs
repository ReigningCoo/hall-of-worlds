//! How entities are shown on maps: tokens, their sizes, icons and attitudes.

use bevy::prelude::*;

/// How an entity is shown on maps: standing on the ground at its position, as
/// its 3D model (`TokenModel`), its `Icon` until it has one, or whatever the
/// view puts there (a world map poi's model). Put it on any entity with a
/// position and the views draw it.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Token {
    /// How it feels about the player: the colour it shows in through what
    /// hides it.
    pub attitude: Attitude,
    /// Secondary state, e.g. a place already dealt with: fainter on the
    /// minimap.
    pub completed: bool,
    /// How big the entity's `Icon` is drawn.
    pub size: TokenSize,
    /// The creature's size: the circle it stands on, drawn to scale by
    /// `Size::radius` (Medium's is `view3d`'s usual diameter), the same it
    /// blocks with. It can be clicked anywhere on that circle.
    pub base: shared::creature::Size,
    /// A creature on its feet: the player or anyone else alive, not a body,
    /// a poi or a mark. A soft patch lies under it and grass parts round it.
    pub standing: bool,
}

/// How big an entity's icon is drawn, relative to the `Default` size. The
/// circle it stands on is the same size whatever this is.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenSize {
    /// Half size: world map pois, whose pictures fill the whole tile.
    Tiny,
    Small,
    /// Characters such as the player.
    #[default]
    Default,
    Large,
    Giant,
    Titan,
}

impl TokenSize {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub const ALL: [Self; 6] = [
        Self::Tiny,
        Self::Small,
        Self::Default,
        Self::Large,
        Self::Giant,
        Self::Titan,
    ];

    /// Icon scale relative to `Default`.
    pub fn scale(self) -> f32 {
        match self {
            Self::Tiny => 0.5,
            Self::Small => 0.75,
            Self::Default => 1.0,
            Self::Large => 1.25,
            Self::Giant => 1.5,
            Self::Titan => 2.0,
        }
    }
}

/// A 2D picture shown where an entity stands, always facing the camera. The
/// path is relative to the assets folder, e.g. `monsters/humanarcher.png`:
/// 54×54 pixel art whose main picture fills the central 32×32 (some spill
/// outside it), on a transparent background.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Icon(pub String);

/// How an entity feels about the player, and the colour that is shown in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Attitude {
    /// No attitude (e.g. the player's own token): white.
    #[default]
    None,
    /// Green.
    Friendly,
    /// Blue.
    Neutral,
    /// Red.
    Unfriendly,
}

impl Attitude {
    pub const ALL: [Self; 4] = [Self::None, Self::Friendly, Self::Neutral, Self::Unfriendly];

    /// The colour every view uses for this attitude.
    pub fn colour(self) -> Color {
        match self {
            Self::None => Color::WHITE,
            Self::Friendly => Color::srgb_u8(0x33, 0xcc, 0x33),
            Self::Neutral => Color::srgb_u8(0x33, 0x88, 0xff),
            Self::Unfriendly => Color::srgb_u8(0xee, 0x33, 0x33),
        }
    }
}
