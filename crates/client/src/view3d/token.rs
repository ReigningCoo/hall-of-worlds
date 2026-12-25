//! Tokens: how entities with a `common::Token` are drawn in the 3D views.
//!
//! Each token stands on the ground at its owner's exact position: its 3D model
//! (`model`), or until it has one its 2D `Icon` on an anchor that always faces
//! the camera. What is hidden behind something else shows through it in the
//! colour of its attitude (`xray`).
//!
//! The drawn parts live on a separate "view" entity rather than on the owner,
//! so game entities don't carry rendering components.

// Split into files (`cargo xtask lint` keeps files small).
mod aloft;
mod assets;
mod fade;
mod flash;
mod hull;
mod model;
mod parts;
mod pick;
#[cfg(feature = "debug-api")]
mod pose_debug_api;
mod skinned;
mod sync;
mod turn;
mod void_skin;
mod xray;

pub use aloft::Aloft;
pub use assets::TokenAssets;
use assets::base_radius;
use assets::outline_width;
pub use fade::fade_models;
#[cfg(feature = "debug-api")]
pub(super) use flash::debug_api::add as add_flash_debug_api;
pub use flash::{FlashMaterial, FlashMaterials, TokenFlash, flash_models, flash_tokens};
pub use hull::{HullMaterial, HullMaterials, grow_hulls};
use model::ModelPart;
pub use model::{MODEL_SCALE, ModelAnchor, ModelJoint, sync_models};
pub use parts::{IconAnchor, TokenView};
pub use pick::{ClickedToken, HoveredToken, find_token_under_cursor};
#[cfg(feature = "debug-api")]
pub(super) use pose_debug_api::add as add_pose_debug_api;
pub use sync::{sync_icons, sync_tokens};
pub use turn::{TURN_SPEED, turn_models};
pub use void_skin::{VoidMaterial, VoidMaterials};
pub use xray::{AFTER_XRAYS, XRAY_WHITE, XrayMaterial};

/// A Medium creature's width in 3D units: the diameter of the circle it
/// stands on.
pub const DIAMETER: f32 = 16.0;

/// Outline width on screen.
const OUTLINE_PIXELS: f32 = 2.0;

/// Icon files are this many pixels square...
const ICON_FILE_PIXELS: f32 = 54.0;

/// ...with the main picture in the central square this size.
const ICON_ART_PIXELS: f32 = 32.0;

/// Width of that central square in grid units, at `TokenSize::Default` (each
/// token's size scales it). Icons scale with the map, like models,
/// so their pixels aren't whole screen pixels (a blockier, retro look).
const ICON_ART_SIZE: f32 = DIAMETER * 1.5;

/// Gap, in icon pixels, between the ground and the bottom of the
/// icon's main picture.
const ICON_GAP_PIXELS: f32 = 1.0;

/// Most pictures end in a shadow a few art pixels above the bottom of the
/// central square; the icon is lowered by this many art pixels so characters
/// stand on the ground rather than float above it.
const ICON_SHADOW_PIXELS: f32 = 3.0;

/// Grid units per icon art pixel, at `TokenSize::Default`.
const ICON_PIXEL: f32 = ICON_ART_SIZE / ICON_ART_PIXELS;
