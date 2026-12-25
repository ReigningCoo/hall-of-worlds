//! The kinds of outside ground, each one of Poly Haven's textures (the plan's
//! list, owner 2026-12-09), and which the land at a world map point is.

use shared::climate::Biome;

use crate::dungeon_map::CELL_SIZE;
use crate::dungeon_map::textures::Texture;
use crate::surface_style::SurfaceKind;

/// Land this far up towards the mountains' colours (`SurfaceStyle`'s
/// `mountain_share`) is bare rock.
const ROCK_FROM: f64 = 0.5;

/// Below this moisture, deserts are loose sand and grassland dry steppe.
const DRIEST: f64 = 0.15;

/// A kind of outside ground. Its place in `ALL` is its layer in the shader's
/// texture array (`layers`), at most 16 of them (`MaskParams::ground_repeat`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroundKind {
    /// Grassland, pasture and orchards.
    SparseGrass,
    /// Woodland.
    LeafyGrass,
    /// Rainforests.
    ForestFloor,
    /// Seasonal forest: fallen leaves.
    ForestLeaves,
    /// Boreal forest: needles.
    Conifer,
    /// Tundra.
    Withered,
    /// Savanna and dry steppe.
    Dry,
    /// Hot desert that isn't loose sand: badlands.
    Cracked,
    /// The driest hot desert.
    RedSand,
    /// Shores and beaches.
    CoastSand,
    /// High ground.
    Rock,
    /// Snow and ice.
    Snow,
    /// The banks of water.
    Mud,
    /// A ploughed field.
    Furrows,
    /// A garden.
    Garden,
    /// Bare trodden earth: a pen.
    Dirt,
}

const fn t(name: &'static str, cells: f32) -> Texture {
    Texture { name, cells }
}

impl GroundKind {
    pub const ALL: [Self; 16] = [
        Self::SparseGrass,
        Self::LeafyGrass,
        Self::ForestFloor,
        Self::ForestLeaves,
        Self::Conifer,
        Self::Withered,
        Self::Dry,
        Self::Cracked,
        Self::RedSand,
        Self::CoastSand,
        Self::Rock,
        Self::Snow,
        Self::Mud,
        Self::Furrows,
        Self::Garden,
        Self::Dirt,
    ];

    /// Its texture, repeating about at its real size (Poly Haven gives it) at
    /// 1.9 m a cell, never under one cell; the beach's, 15 m across, at 3.
    pub fn texture(self) -> Texture {
        match self {
            Self::SparseGrass => t("sparse_grass", 1.05),
            Self::LeafyGrass => t("leafy_grass", 1.05),
            Self::ForestFloor => t("forest_floor", 1.1),
            Self::ForestLeaves => t("forest_leaves_02", 1.6),
            Self::Conifer => t("forest_ground_04", 1.7),
            Self::Withered => t("withered_grass", 1.05),
            Self::Dry => t("dry_ground_01", 2.1),
            Self::Cracked => t("cracked_red_ground", 1.05),
            Self::RedSand => t("red_sand", 1.6),
            Self::CoastSand => t("coast_sand_01", 3.0),
            Self::Rock => t("rock_ground", 1.0),
            Self::Snow => t("snow_02", 1.1),
            Self::Mud => t("brown_mud_02", 1.0),
            Self::Furrows => t("farm_furrows", 1.1),
            Self::Garden => t("flower_scattered_dirt", 1.0),
            Self::Dirt => t("dirt_floor", 1.1),
        }
    }

    /// How many world units it repeats over, as the shader takes it: less than
    /// 0 for rows, which have to line up from one repeat to the next.
    pub fn repeat(self) -> f32 {
        let units = self.texture().cells * CELL_SIZE;
        if self == Self::Furrows { -units } else { units }
    }

    /// Its layer in the texture array.
    pub fn layer(self) -> u8 {
        Self::ALL.iter().position(|&kind| kind == self).unwrap_or(0) as u8
    }

    /// The ground of land: snow, shore, high ground, or its biome's.
    pub fn of_land(kind: SurfaceKind, biome: Biome, moisture: f64, mountain: f64) -> Self {
        match kind {
            SurfaceKind::Snow => return Self::Snow,
            SurfaceKind::Shore | SurfaceKind::Water => return Self::CoastSand,
            SurfaceKind::Land => {}
        }
        if mountain >= ROCK_FROM {
            return Self::Rock;
        }
        match biome {
            Biome::Tundra => Self::Withered,
            Biome::BorealForest => Self::Conifer,
            Biome::Grassland if moisture < DRIEST => Self::Dry,
            Biome::Grassland => Self::SparseGrass,
            Biome::Woodland => Self::LeafyGrass,
            Biome::SeasonalForest => Self::ForestLeaves,
            Biome::TemperateRainforest | Biome::TropicalRainforest => Self::ForestFloor,
            Biome::Desert if moisture < DRIEST => Self::RedSand,
            Biome::Desert => Self::Cracked,
            Biome::Savanna => Self::Dry,
        }
    }

    /// Whether the banks of water stay this rather than turning to mud.
    pub fn keeps_banks(self) -> bool {
        matches!(
            self,
            Self::Snow | Self::CoastSand | Self::RedSand | Self::Rock | Self::Cracked
        )
    }
}

#[cfg(test)]
mod tests;
