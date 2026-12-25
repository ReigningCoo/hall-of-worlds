//! Which pictures a site is drawn with: walls and floors by the kind of place
//! (stone, desert, wood, tents, the Way Inn, crypts, caves, ice, the Hall),
//! each a few of Poly Haven's textures (`textures`) with one picked per site
//! (`pick`); doors, timber and furniture's atlas the same everywhere; a
//! town's roads, walls and roofs and walls round sites by what they are made
//! of (`built_texture`); the outside ground by the land (`outdoor_ground`);
//! liquids by their looks, drawn by a shader (`liquid::look_of`); the town's
//! atlas still small pixel-art tiles.

mod built;
mod lists;
mod rocks;

use shared::poi::PoiKind;
use shared::protocol::{LevelInfo, LevelKind};
use shared::rng::Seed;

use super::mesh::Surface;
use super::textures::Texture;
use built::built_texture;
use lists::*;
#[cfg(test)]
use rocks::Rock;
pub use rocks::{Cut, rocks};

/// A town's hedges, windows, doors and fences (its roads, walls
/// and roofs are textures: `built_texture`).
pub const TOWN_ATLAS: &str = "town_atlas.png";

/// How a place's walls, doors and windows are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Straight walls, square doors, framed windows: buildings.
    Built,
    /// Walls curved like a letter C, arched doors, windows that are lines of
    /// columns: dungeons and caves.
    Natural,
}

/// A kind of place's wall and floor textures to pick from, and how its walls
/// are made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub walls: &'static [Texture],
    pub floors: &'static [Texture],
    pub shape: Shape,
}

/// What a surface is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Picture {
    /// A texture, its coordinates from where the surface is (or the mesh's
    /// own, for door leaves, which swing).
    Texture(Texture),
    /// A small picture sampled pixel by pixel, a cell a tile.
    Tile(&'static str),
    /// The outside ground: a texture by the land under each cell
    /// (`outdoor_ground`).
    Ground,
    /// No picture: a liquid, drawn by its look (`liquid.wesl`).
    Liquid,
}

/// One site's wall and floor, picked from its theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dressing {
    pub wall: Texture,
    pub floor: Texture,
}

impl Theme {
    /// The theme for a level: its poi's, the Hall's, or The Way Inn's.
    pub fn of_level(kind: Option<LevelKind>) -> Self {
        match kind {
            Some(LevelKind::Hall { .. }) => HALL,
            Some(LevelKind::Poi(kind)) => Self::of(Some(kind)),
            Some(LevelKind::Inn) => INN,
            Some(LevelKind::Wilderness) | None => Self::of(None),
        }
    }

    /// The theme for a kind of place (stone when there is none: the test
    /// room).
    pub fn of(kind: Option<PoiKind>) -> Self {
        use PoiKind::*;
        let Some(kind) = kind else {
            return STONE;
        };
        match kind {
            Castle | Fort | StoneTower | StoneCottage | Warehouse | ArcheryRange | Hamlet
            | Village | Town | City => STONE,
            AdobeHouse | AdobeStore | StonePyramid | SandPyramid => DESERT,
            ThatchedHut | StiltHut | GreenStiltHut | RedRoofCottage | GreyRoofCottage
            | SnowyCottage | WoodenTower | Farm | HerbalistHut | Oasis => WOOD,
            RedTent | BlueTent | GreenTent | BanditCamp => TENT,
            Crypt | MossyCrypt | BloodyCrypt | Mausoleum | Grave | Ruins | Barrel | Barrels => {
                CRYPT
            }
            GrassyCave | EarthCave | RockCave | Boulders => rocks::cave_theme(),
            IceCave | IceShelter => ICE,
        }
    }

    /// One wall and one floor for the site `seed` stands for, the same each
    /// time (a visual choice: client-only).
    pub fn pick(self, seed: Seed) -> Dressing {
        let pick = |list: &'static [Texture], purpose: &str| {
            list[(seed.derive(purpose).at(&[]) % list.len() as u64) as usize]
        };
        Dressing {
            wall: pick(self.walls, "theme wall"),
            floor: pick(self.floors, "theme floor"),
        }
    }
}

/// The wall and floor a level is drawn with, the same each time: under the
/// ground (`underground`) by rock, each level its own, else its theme's, by
/// `seed` (the site's).
pub fn dress_level(info: Option<&LevelInfo>, seed: Seed) -> Dressing {
    match info.and_then(|info| underground(info).map(|cut| (info, cut))) {
        Some((info, cut)) => {
            let level = Seed::new(seed.derive("level").at(&[i64::from(info.index)]));
            rocks().pick(cut, level)
        }
        None => Theme::of_level(info.map(|info| info.kind)).pick(seed),
    }
}

/// Whether a level is in the rock, and how its walls were made: every level
/// of a cave (natural), a building's basement (dressed); ice caves stay ice.
pub fn underground(info: &LevelInfo) -> Option<Cut> {
    let LevelKind::Poi(kind) = info.kind else {
        return None;
    };
    if Theme::of(Some(kind)) == rocks::cave_theme() {
        Some(Cut::Natural)
    } else if info.building && info.storey(info.index) < 0 {
        Some(Cut::Dressed)
    } else {
        None
    }
}

impl Dressing {
    /// What a surface is drawn with.
    pub fn picture(self, surface: Surface) -> Picture {
        match surface {
            Surface::Floor => Picture::Texture(self.floor),
            Surface::Wall | Surface::WallBlend => Picture::Texture(self.wall),
            Surface::Door => Picture::Texture(DOOR),
            Surface::Timber => Picture::Texture(TIMBER),
            Surface::Ground => Picture::Ground,
            Surface::Water | Surface::Lava | Surface::MurkyWater | Surface::Mud => Picture::Liquid,
            Surface::Town | Surface::TownBlend => Picture::Tile(TOWN_ATLAS),
            Surface::Furniture => Picture::Texture(FURNITURE),
            Surface::Ice => Picture::Texture(FROZEN),
            Surface::Built(built) => Picture::Texture(built_texture(built)),
        }
    }
}

#[cfg(test)]
mod tests;
