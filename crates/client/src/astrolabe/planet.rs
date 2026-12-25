//! The picture of the planet in the crystal (`planet_view::PlanetPicture`):
//! begun once the Astrolabe is in sight or its panel open, filled a little a frame while it is,
//! and gone with it.

use bevy::prelude::*;
use shared::hall::GatePlace;
use shared::world::WorldSeed;

use super::panel::Panel;
use super::place::Standing;
use crate::common::Astrolabe;
use crate::planet_view::PlanetPicture;
use crate::surface_style::SurfaceStyle;

#[derive(Resource, Default)]
pub(super) struct Planet(Option<PlanetPicture>);

impl Planet {
    pub(super) fn picture(&self) -> Option<Handle<Image>> {
        self.0.as_ref().map(|picture| picture.image.clone())
    }

    /// For the debug API: whether it is all there.
    #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
    pub(super) fn is_filled(&self) -> bool {
        self.0.as_ref().is_some_and(PlanetPicture::is_filled)
    }
}

pub(super) fn fill(
    astrolabe: Res<Astrolabe>,
    (standing, panel): (Res<Standing>, Res<Panel>),
    style: Res<SurfaceStyle>,
    mut planet: ResMut<Planet>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(built) = &standing.0 else {
        if planet.0.is_some() {
            planet.0 = None;
        }
        return;
    };
    let gate = astrolabe
        .gate
        .filter(|_| built.in_sight || panel.0.is_some());
    let Some(gate) = gate else {
        return;
    };
    let seed = WorldSeed::new(GatePlace::from_number(gate.place).address().seed().into());
    if planet.0.as_ref().is_none_or(|picture| picture.seed != seed) {
        planet.0 = Some(PlanetPicture::new(seed, &mut images));
    }
    if let Some(picture) = planet.bypass_change_detection().0.as_mut()
        && !picture.is_filled()
    {
        picture.fill(&style, &mut images);
    }
}
