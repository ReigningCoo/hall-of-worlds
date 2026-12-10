//! What one cell of a level is, and what that allows.

use serde::{Deserialize, Serialize};

/// One grid cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cell {
    /// Open: can be walked on, seen across and lit through.
    Floor,
    /// Solid: blocks movement, sight and light.
    Wall,
    /// A doorway with a door in it (`crate::door`). Open, it behaves like
    /// floor; closed, it blocks movement, sight and light (`Level::is_shut`):
    /// the rules here are the cell's alone, as if it were open.
    Door,
    /// A hidden door: a wall while closed, and to anyone who hasn't found it.
    /// Generators only put them where nothing depends on them.
    SecretDoor,
    /// Outside ground round a building or cave mouth: walkable, and the way
    /// back to the world map.
    Ground,
    /// Seen and lit across, but not walkable: it can only be jumped over
    /// (`movement`; swimming later).
    Water,
    /// As water, hotter.
    Lava,
    /// Blocks movement but not sight or light. Joins the walls either side
    /// of it, like a door.
    Window,
    /// Road surfaces in a town, poorest first: walkable outside ground, the
    /// land's own beyond them.
    DirtTrack,
    GravelTrack,
    WoodenBoards,
    Cobblestone,
    Flagstones,
    DressedStone,
    /// Walkable outside ground, planted: a town's garden.
    Garden,
    /// The door of a town's solid building: part of its wall, with nothing
    /// behind it to go into. Used from the cell it faces.
    BuildingDoor,
    /// A window in a town's solid building, for looks: part of its wall.
    BlindWindow,
    /// A gap in the floor, or open air beyond a ruined floor's edge: seen and
    /// lit across, and not out in the weather. Not walkable: as with liquid,
    /// one cell of it can only be jumped over (`movement`).
    Hole,
    /// Walkable outside ground, sown: a farm's field. What grows there is only
    /// looks, and the client's to choose.
    Field,
    /// Round a field: seen and lit across, and not walkable: as with liquid,
    /// it can only be jumped over (`movement`).
    Fence,
    /// The way through a fence: walkable.
    FieldGate,
    /// Walkable outside ground, tended: a strip of a herbalist's patch. What
    /// grows there is only looks, and the client's to choose.
    HerbBed,
    /// Walkable ground like `Ground`, but with something built over it: the
    /// weather and the light of outside don't reach it. Under a stilt hut, say.
    CoveredGround,
    /// The floor a World Gate stands on, in the Hall of Worlds
    /// (`shared::hall`): walkable floor, with the gate's own model on it.
    WorldGate,
    /// Walkable outside ground, grassed: round an oasis's pools.
    Grass,
    /// A tree on grass: not walkable, but seen and lit past.
    Tree,
    /// Water shallow enough to wade: walkable outside, drawn as water at half
    /// depth. Within `wilderness::SHALLOWS_REACH` of land in the wilderness.
    Shallows,
    /// A road over water in the wilderness: walkable, drawn as boards.
    Bridge,
    /// Open space beside a building's upper floor, outside its outline: sight
    /// and light pass, nothing can step into it or jump it, and it is drawn as
    /// nothing of its own (what is below shows through). Not a `Hole`, which is
    /// a ruined floor's gap with a rough edge. Not `is_outside`: it is no
    /// ground, and never leads out.
    Air,
    /// Water frozen by a spell (magic plan PR 11), for a while: walkable,
    /// drawn as ice. Only the server sets it, and puts back what was there.
    Ice,
    /// Deep water too murky to see the bed of: acts as `Water` everywhere
    /// (`is_deep_water`). For marshes and underground later; no generator
    /// places it yet.
    MurkyWater,
    /// Wet mud: walkable and wet like `Shallows` (`is_wadeable`), but a step
    /// onto it costs half again a wade (`movement::level_step_cost`). No
    /// generator places it yet.
    Mud,
}

impl Cell {
    /// Whether it can be walked on.
    pub fn is_walkable(self) -> bool {
        matches!(
            self,
            Self::Floor
                | Self::Door
                | Self::Ground
                | Self::Garden
                | Self::Field
                | Self::FieldGate
                | Self::HerbBed
                | Self::CoveredGround
                | Self::WorldGate
                | Self::Grass
                | Self::Ice
        ) || self.is_wadeable()
            || self.is_road()
    }

    /// Whether it is a road's surface.
    pub fn is_road(self) -> bool {
        matches!(
            self,
            Self::DirtTrack
                | Self::GravelTrack
                | Self::WoodenBoards
                | Self::Cobblestone
                | Self::Flagstones
                | Self::DressedStone
                | Self::Bridge
        )
    }

    /// Whether it is out in the open: weather falls on it.
    pub fn is_outside(self) -> bool {
        matches!(
            self,
            Self::Ground
                | Self::Garden
                | Self::Field
                | Self::Fence
                | Self::FieldGate
                | Self::HerbBed
                | Self::Grass
                | Self::Tree
        ) || self.is_wadeable()
            || self.is_road()
    }

    /// Whether it is deep water: swum by good swimmers, jumped by everyone
    /// else (`Water`, `MurkyWater`).
    pub fn is_deep_water(self) -> bool {
        matches!(self, Self::Water | Self::MurkyWater)
    }

    /// Whether it is walked through wet, a wade (`Shallows`, `Mud`).
    pub fn is_wadeable(self) -> bool {
        matches!(self, Self::Shallows | Self::Mud)
    }

    /// Whether a step onto it is waded or swum: deep water or a wade.
    pub fn is_wet(self) -> bool {
        self.is_deep_water() || self.is_wadeable()
    }

    /// Whether it is a liquid: not walkable, but one cell of it can be jumped.
    pub fn is_liquid(self) -> bool {
        self.is_deep_water() || self == Self::Lava
    }

    /// Whether one cell of it can be jumped over: liquid, a hole or a fence.
    pub fn is_jumpable(self) -> bool {
        self.is_liquid() || matches!(self, Self::Hole | Self::Fence)
    }

    /// Whether sight and light pass through it.
    pub fn is_open(self) -> bool {
        self.is_walkable()
            || self.is_liquid()
            || matches!(
                self,
                Self::Window | Self::Hole | Self::Fence | Self::Tree | Self::Air
            )
    }

    /// Whether it is a wall (a hidden door looks and acts like one, and so do
    /// the doors and windows of a town's solid buildings).
    pub fn is_wall(self) -> bool {
        matches!(
            self,
            Self::Wall | Self::SecretDoor | Self::BuildingDoor | Self::BlindWindow
        )
    }

    /// Whether it is a hole in a wall, which joins the walls either side.
    pub fn is_opening(self) -> bool {
        matches!(self, Self::Door | Self::Window)
    }
}
