//! Generator versions: saves of sites made by older ones are forgotten.

/// Development tool: bump this to start clean. Every server forgets all it has
/// saved of its worlds from before (sites and players' changes to them, and what
/// characters know of them). What characters carry and their sheets are kept.
/// Every generator version goes up with it, so sites are made as new whatever
/// else has changed. The world itself stays: it comes from its seed.
pub const FORGET_BEFORE: u32 = 7;

/// The building generator's version: bump it when its output changes in a
/// way that matters (not for looks), and keep the old one runnable while
/// saved sites use it. Bumping `FORGET_BEFORE` ends that: no old version is left
/// in use, so all the code for them can go.
///
/// Now: a ruin keeps only the floors that can still be walked to from its way
/// in, and a basement always has its stairs (`building::Rules::Now`).
pub const BUILDING_VERSION: u32 = 1 + FIRST_BUILDING_VERSION;

/// Buildings from before (`building::Rules::First`), still made for saved ones.
pub const FIRST_BUILDING_VERSION: u32 = 1 + FORGET_BEFORE;

/// The version of buildings on stilts (as `BUILDING_VERSION`). A stilt hut saved
/// under `FIRST_BUILDING_VERSION` is still the plain hut it was first made as.
pub const STILTS_VERSION: u32 = 1 + FIRST_BUILDING_VERSION;

/// The cave generator's version (as `BUILDING_VERSION`): a cave mouth's top
/// level is a hill of rock round its caves, and a mouth in the furthest corner
/// has its passage like any other.
pub const CAVE_VERSION: u32 = 1 + CORNERED_CAVE_VERSION;

/// Caves from before: hills too, but a narrow mouth in the furthest corner
/// starts its passage out of the passages' bounds.
pub const CORNERED_CAVE_VERSION: u32 = 1 + BOXED_CAVE_VERSION;

/// Caves from before that: a cave mouth's top level the whole rectangle of rock.
pub const BOXED_CAVE_VERSION: u32 = 1 + FORGET_BEFORE;

/// The town generator's version (as `BUILDING_VERSION`): millers fitted in
/// once the town is finished, then a potter and a glassworks.
pub const TOWN_VERSION: u32 = 1 + UNWORKSHOPPED_TOWN_VERSION;

/// Towns from before potters and glassworks, with millers, still made for
/// saved towns.
pub const UNWORKSHOPPED_TOWN_VERSION: u32 = 1 + UNMILLED_TOWN_VERSION;

/// Towns from before millers, still made for saved towns.
pub const UNMILLED_TOWN_VERSION: u32 = 1 + FORGET_BEFORE;

/// The farm generator's version (as `BUILDING_VERSION`).
pub const FARM_VERSION: u32 = 1 + FORGET_BEFORE;

/// The herbalist's hut generator's version (as `BUILDING_VERSION`): the
/// basement always has its stairs.
pub const HERBALIST_VERSION: u32 = 1 + FIRST_HERBALIST_VERSION;

/// Huts from before (`building::Rules::First`), still made for saved ones.
pub const FIRST_HERBALIST_VERSION: u32 = 1 + FORGET_BEFORE;

/// The oasis generator's version (as `BUILDING_VERSION`).
pub const OASIS_VERSION: u32 = 1 + FORGET_BEFORE;

/// The bandit camp generator's version (as `BUILDING_VERSION`).
pub const BANDIT_CAMP_VERSION: u32 = 1 + FORGET_BEFORE;

/// The Dev Area generator's version (as `BUILDING_VERSION`).
pub const DEV_AREA_VERSION: u32 = 1 + FORGET_BEFORE;

/// The Way Inn's version (`shared::inn`, as `BUILDING_VERSION`): its layout
/// is fixed, so only a change to it on purpose bumps this.
pub const INN_VERSION: u32 = 1 + FORGET_BEFORE;
