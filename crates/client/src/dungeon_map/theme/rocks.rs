//! Underground rock (Poly Haven textures plan PR 5, owner 2026-12-09: mining
//! is coming, so dungeons underground need variety): every rock texture as
//! data (`rocks.ron`), each wall tagged with the kind of rock it looks like,
//! so a level's wall and floor agree, and mining can later choose a level's
//! textures by the rock it is cut in (`Rocks::of_rock`) instead of by seed.

use std::sync::LazyLock;

use serde::Deserialize;
use shared::rng::Seed;

use super::{Dressing, Shape, Theme};
use crate::dungeon_map::textures::Texture;

/// A kind of rock, as its textures look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Rock {
    /// Grey or pink, coarse and speckled: granites and gneiss.
    Granite,
    /// Dark and dense: basalt and other dark rock.
    Basalt,
    /// Pale grey or cream, in beds: limestone and chalk.
    Limestone,
    /// Warm yellows, reds and browns, gritty: sandstone.
    Sandstone,
    /// White or veined: marble.
    Marble,
    /// Dark grey and layered: slate and shale.
    Slate,
}

/// How a level's walls are made: rough where the rock is natural (caves),
/// dressed where it was cut (cellars and basements; mine tunnels later).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Natural,
    Dressed,
}

/// One rock texture: its file name, how many cells one repeat covers (its real
/// size at about 1.9 m a cell, never under one cell), and its rock (none for
/// loose floors of gravel, pebbles and mud, which go with any rock).
#[derive(Debug, Deserialize)]
struct Entry {
    texture: String,
    cells: f32,
    rock: Option<Rock>,
}

impl Entry {
    fn texture(&'static self) -> Texture {
        Texture {
            name: &self.texture,
            cells: self.cells,
        }
    }
}

/// Every underground rock texture.
#[derive(Debug, Deserialize)]
pub struct Rocks {
    natural: Vec<Entry>,
    dressed: Vec<Entry>,
    floors: Vec<Entry>,
}

static ROCKS: LazyLock<Rocks> = LazyLock::new(|| {
    ron::from_str(include_str!("rocks.ron")).expect("dungeon_map/theme/rocks.ron")
});

static NATURAL_WALLS: LazyLock<Vec<Texture>> =
    LazyLock::new(|| rocks().natural.iter().map(Entry::texture).collect());
static FLOORS: LazyLock<Vec<Texture>> =
    LazyLock::new(|| rocks().floors.iter().map(Entry::texture).collect());

/// The underground rock textures.
pub fn rocks() -> &'static Rocks {
    &ROCKS
}

/// Caves' theme: every natural rock wall and every rock floor (a level's pair
/// is picked by `Rocks::pick`, so they agree).
pub(super) fn cave_theme() -> Theme {
    Theme {
        walls: &NATURAL_WALLS,
        floors: &FLOORS,
        shape: Shape::Natural,
    }
}

impl Rocks {
    fn walls(&'static self, cut: Cut) -> &'static [Entry] {
        match cut {
            Cut::Natural => &self.natural,
            Cut::Dressed => &self.dressed,
        }
    }

    /// Every wall of `cut`, and every floor: what a level may be drawn with.
    #[cfg(test)]
    pub fn textures(&'static self, cut: Cut) -> impl Iterator<Item = Texture> {
        self.walls(cut)
            .iter()
            .chain(&self.floors)
            .map(Entry::texture)
    }

    /// A wall of `cut` for the level `seed` stands for, and a floor of the
    /// same rock (or loose), the same each time.
    pub fn pick(&'static self, cut: Cut, seed: Seed) -> Dressing {
        let walls = self.walls(cut);
        let wall = &walls[(seed.derive("rock wall").at(&[]) % walls.len() as u64) as usize];
        self.dress(wall, seed)
    }

    /// A wall of `cut` in `rock`, and a floor to go with it, picked by `seed`
    /// among those; none if no wall of that cut looks like that rock. For
    /// mining, once a level knows its rock.
    #[allow(dead_code, reason = "for mining: a level's textures by its rock")]
    pub fn of_rock(&'static self, rock: Rock, cut: Cut, seed: Seed) -> Option<Dressing> {
        let walls: Vec<&Entry> = self
            .walls(cut)
            .iter()
            .filter(|entry| entry.rock == Some(rock))
            .collect();
        let at = seed.derive("rock wall").at(&[]) % walls.len().max(1) as u64;
        walls.get(at as usize).map(|wall| self.dress(wall, seed))
    }

    /// `wall` with a floor of its rock or a loose one.
    fn dress(&'static self, wall: &'static Entry, seed: Seed) -> Dressing {
        let floors: Vec<&Entry> = self
            .floors
            .iter()
            .filter(|floor| floor.rock.is_none() || floor.rock == wall.rock)
            .collect();
        let floor = floors[(seed.derive("rock floor").at(&[]) % floors.len() as u64) as usize];
        Dressing {
            wall: wall.texture(),
            floor: floor.texture(),
        }
    }

    /// A rock texture by its name.
    pub fn named(&'static self, name: &str) -> Option<Texture> {
        let mut all = self.natural.iter().chain(&self.dressed).chain(&self.floors);
        all.find(|entry| entry.texture == name).map(Entry::texture)
    }

    /// The rock a wall or floor texture looks like (none for loose floors).
    #[cfg(test)]
    pub fn rock_of(&self, texture: Texture) -> Option<Rock> {
        let all = self.natural.iter().chain(&self.dressed).chain(&self.floors);
        all.filter(|entry| entry.texture == texture.name)
            .find_map(|entry| entry.rock)
    }

    /// Whether a dressing's floor goes with its wall: loose, or the same rock.
    #[cfg(test)]
    pub fn agree(&self, dressing: Dressing) -> bool {
        let floor = self.rock_of(dressing.floor);
        floor.is_none() || floor == self.rock_of(dressing.wall)
    }
}
