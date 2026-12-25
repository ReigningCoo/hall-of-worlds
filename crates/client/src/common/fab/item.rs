//! An item in the menu of choices, as the module owning it offers it.

/// What an item shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FabIcon {
    /// An icon from `assets/icons` by its name (`lorc/magnifying-glass`),
    /// drawn in the colour of writing.
    Icon(&'static str),
    /// A picture made in code, by its `dom::Pictures` name, as it is.
    Picture(String),
}

/// Whether an item can be picked now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FabState {
    Ready,
    /// Grey with the reason, but picking it walks into reach and then does it.
    OutOfReach(String),
    /// Grey with the reason, and not to be picked.
    Unable(String),
}

impl FabState {
    /// Whether it is shown grey.
    pub fn is_grey(&self) -> bool {
        !matches!(self, Self::Ready)
    }

    /// Whether picking it does anything.
    pub fn can_pick(&self) -> bool {
        !matches!(self, Self::Unable(_))
    }

    /// Why it is grey, if it is.
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Ready => None,
            Self::OutOfReach(why) | Self::Unable(why) => Some(why),
        }
    }
}

/// One item of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FabItem {
    /// What the owner knows it by, coming back in `FabChosen` ("ground.walk").
    pub key: String,
    pub icon: FabIcon,
    /// Its name, in the centre while pointed at, and its tooltip.
    pub label: String,
    /// Its place among the others (`fab_slot`): lower first, clockwise from
    /// the top, so each action keeps its place whatever else is there.
    pub slot: u16,
    /// The group item it is in (its `key`), or none for the first ring. A
    /// group item is one that others name here; picking it opens them.
    pub group: Option<String>,
    pub state: FabState,
}

impl FabItem {
    /// A ready item in the first ring.
    pub fn new(key: impl Into<String>, icon: FabIcon, label: impl Into<String>, slot: u16) -> Self {
        Self {
            key: key.into(),
            icon,
            label: label.into(),
            slot,
            group: None,
            state: FabState::Ready,
        }
    }

    /// The same, inside the group item `group`.
    pub fn in_group(mut self, group: &str) -> Self {
        self.group = Some(group.to_owned());
        self
    }

    pub fn with_state(mut self, state: FabState) -> Self {
        self.state = state;
        self
    }
}

/// Every item's place in the first ring, lowest at the top: most used first,
/// as a hand on a phone covers the bottom. Gaps leave room for later ones.
pub mod fab_slot {
    pub const WALK: u16 = 100;
    /// The world map: Travel or Travel here (never with Walk here), and
    /// Enter a poi or World Gate.
    pub const TRAVEL: u16 = 100;
    pub const ENTER: u16 = 110;
    /// Things on the level: what each is mainly for.
    pub const RELIGHT: u16 = 105;
    pub const GO: u16 = 110;
    pub const PICK: u16 = 120;
    pub const USE: u16 = 130;
    pub const FELL: u16 = 140;
    pub const FEED: u16 = 150;
    pub const COOK: u16 = 160;
    pub const EXTINGUISH: u16 = 170;
    pub const COLLECT_WATER: u16 = 180;
    pub const WORK: u16 = 190;
    /// Creatures: fighting first, then talking and trading.
    pub const ATTACK: u16 = 200;
    pub const RANGED: u16 = 210;
    /// Taming a wild animal (companions plan PR 8).
    pub const TAME: u16 = 215;
    /// Corpses, bags and chests.
    pub const BUTCHER: u16 = 220;
    pub const OPEN: u16 = 230;
    /// Doors: Open or Close.
    pub const DOOR: u16 = 240;
    /// Traps: looking for them and taking them apart.
    pub const SEARCH: u16 = 245;
    pub const DISARM: u16 = 247;
    pub const LINK: u16 = 248;
    /// Ground: at a spot.
    pub const SHOOT_HERE: u16 = 250;
    pub const CAST: u16 = 300;
    pub const TALK: u16 = 400;
    pub const TRADE: u16 = 410;
    pub const TELL: u16 = 420;
    pub const GROUP: u16 = 430;
    /// One's own companion: Stance ▸, then the Companions panel.
    pub const STANCE: u16 = 440;
    /// One's own pet that knows a trick: Tricks ▸ (companions plan PR 9).
    pub const TRICKS: u16 = 445;
    pub const COMPANIONS: u16 = 450;
    /// One's own companion's Character panel (companions' home plan PR 8).
    pub const SHEET: u16 = 455;
    pub const MARK: u16 = 500;
    pub const REMOVE_MARK: u16 = 505;
    pub const SET_TRAP: u16 = 510;
    pub const CAMPFIRE: u16 = 520;
    /// One's own furniture in one's own Way Inn room.
    pub const TAKE_BACK: u16 = 530;
    /// Items (FAB menu on items): moving, then mending.
    pub const QUICK_MOVE: u16 = 100;
    pub const REPAIR: u16 = 310;
    /// Identify ▸ (FAB menu on items PR 2).
    pub const IDENTIFY: u16 = 320;
    /// Lock or Unlock (companions' home plan PR 2).
    pub const LOCK: u16 = 330;
    pub const EXAMINE: u16 = 900;
    /// The other things at the point.
    pub const ALSO_HERE: u16 = 1000;
}
