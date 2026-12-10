//! Which pictures a site is drawn with: walls and floors by the kind of place
//! (stone, desert, wood, tents, the Way Inn, crypts, caves, ice, the Hall),
//! each a few of Poly Haven's textures (`textures`) with one picked per site
//! (`pick`); doors and timber the same everywhere; a town's roads, walls and
//! roofs and walls round sites by what they are made of (`built_texture`);
//! the outside ground by the land (`outdoor_ground`); water, lava and the
//! atlases still small pixel-art tiles.

mod built;
mod lists;

use shared::poi::PoiKind;
use shared::protocol::LevelKind;
use shared::rng::Seed;

use super::mesh::Surface;
use super::textures::Texture;
use built::built_texture;
use lists::*;

/// A town's hedges, windows, doors and fences (its roads, walls
/// and roofs are textures: `built_texture`).
pub const TOWN_ATLAS: &str = "town_atlas.png";
/// Wood grain and stone for furniture (`tools/make_furniture_atlas.py`).
const FURNITURE_ATLAS: &str = "furniture_atlas.png";
const WATER: &str = "angbandtk/dg_grounds32_02_00.png";
const LAVA: &str = "angbandtk/dg_grounds32_04_00.png";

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
            RedTent | BlueTent | GreenTent => TENT,
            Crypt | MossyCrypt | BloodyCrypt | Mausoleum | Grave | Ruins | Barrel | Barrels => {
                CRYPT
            }
            GrassyCave | EarthCave | RockCave | Boulders => CAVE,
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

impl Dressing {
    /// What a surface is drawn with.
    pub fn picture(self, surface: Surface) -> Picture {
        match surface {
            Surface::Floor => Picture::Texture(self.floor),
            Surface::Wall | Surface::WallBlend => Picture::Texture(self.wall),
            Surface::Door => Picture::Texture(DOOR),
            Surface::Timber => Picture::Texture(TIMBER),
            Surface::Ground => Picture::Ground,
            Surface::Water => Picture::Tile(WATER),
            Surface::Lava => Picture::Tile(LAVA),
            Surface::Town | Surface::TownBlend => Picture::Tile(TOWN_ATLAS),
            Surface::Furniture => Picture::Tile(FURNITURE_ATLAS),
            Surface::Built(built) => Picture::Texture(built_texture(built)),
        }
    }
}

#[cfg(test)]
mod tests;
