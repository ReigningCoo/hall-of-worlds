//! A site behind a poi: its plan, levels and stairs.

use super::building::{BuildingOptions, Rules};
use super::{
    BANDIT_CAMP_VERSION, BOXED_CAVE_VERSION, CAVE_VERSION, CORNERED_CAVE_VERSION, DEV_AREA_VERSION,
    Exit, FARM_VERSION, FIRST_BUILDING_VERSION, FIRST_HERBALIST_VERSION, Generator,
    HERBALIST_VERSION, INN_VERSION, OASIS_VERSION, SiteLevel, Stairs, StairsStyle, TOWN_VERSION,
    UNMILLED_TOWN_VERSION, UNWORKSHOPPED_TOWN_VERSION,
};
use crate::poi::PoiKind;
use crate::rng::Seed;

/// A poi's map: its plan, from which any level can be generated.
#[derive(Clone, Debug)]
pub struct Site {
    kind: PoiKind,
    seed: Seed,
    pub(super) plan: Plan,
    ruined: bool,
    /// How ruined (0 to 5): what its furniture keeps.
    ruin: u8,
}

#[derive(Clone, Debug)]
pub(super) enum Plan {
    Building(super::building::Plan),
    Cave(super::cave::Plan),
    Town(super::town::Plan),
    Farm(super::farm::Plan),
    Herbalist(super::herbalist::Plan),
    Oasis(super::oasis::Plan),
    BanditCamp(super::bandit_camp::Plan),
    DevArea(super::dev_area::Plan),
    /// The Way Inn (`shared::inn`), fixed: nothing to plan.
    Inn,
    /// A Saved Area's levels as stored (`Site::from_saved`), checked.
    Saved(std::sync::Arc<crate::saved_area::SavedArea>),
}

impl Site {
    /// The site a poi leads to, from its kind and map seed, made with
    /// the current version of its generator.
    pub fn new(kind: PoiKind, seed: Seed) -> Self {
        let version = Generator::for_poi(kind).version();
        Self::with_version(kind, seed, version).expect("the current version runs")
    }

    /// The same, made with an older (or the current) version of its
    /// generator: `None` if that version can no longer be run.
    pub fn with_version(kind: PoiKind, seed: Seed, version: u32) -> Option<Self> {
        Self::with_generator(kind, seed, version, Generator::for_poi(kind))
    }

    /// The same, with options other than the kind's own (a ruined building).
    pub fn with_generator(
        kind: PoiKind,
        seed: Seed,
        version: u32,
        generator: Generator,
    ) -> Option<Self> {
        let ruin = generator.ruin();
        let plan = match generator {
            Generator::Building(options) if version == generator.version() => {
                Plan::Building(super::building::Plan::new(&options, seed))
            }
            Generator::Building(options) if version == FIRST_BUILDING_VERSION && options.stilts => {
                let options = BuildingOptions {
                    min_floors: 1,
                    max_floors: 1,
                    same_size: false,
                    stilts: false,
                    ..options
                };
                Plan::Building(super::building::Plan::by(&options, seed, Rules::First))
            }
            Generator::Building(options) if version == FIRST_BUILDING_VERSION => {
                Plan::Building(super::building::Plan::by(&options, seed, Rules::First))
            }
            Generator::Cave(options) if version == CAVE_VERSION => {
                Plan::Cave(super::cave::Plan::new(&options, seed, true))
            }
            Generator::Cave(options) if version == CORNERED_CAVE_VERSION => {
                let plan = super::cave::Plan::new(&options, seed, true);
                Plan::Cave(plan.with_cornered_mouths())
            }
            Generator::Cave(options) if version == BOXED_CAVE_VERSION => {
                Plan::Cave(super::cave::Plan::new(&options, seed, false))
            }
            Generator::Town(options) if version == TOWN_VERSION => {
                Plan::Town(super::town::Plan::new(&options, seed))
            }
            Generator::Town(options) if version == UNWORKSHOPPED_TOWN_VERSION => {
                Plan::Town(super::town::Plan::new(&options, seed).without_workshops())
            }
            Generator::Town(options) if version == UNMILLED_TOWN_VERSION => {
                let plan = super::town::Plan::new(&options, seed).without_millers();
                Plan::Town(plan.without_workshops())
            }
            Generator::Farm(options) if version == FARM_VERSION => {
                Plan::Farm(super::farm::Plan::new(&options, seed))
            }
            Generator::Herbalist(options) if version == HERBALIST_VERSION => {
                Plan::Herbalist(super::herbalist::Plan::new(&options, seed, Rules::Now))
            }
            Generator::Herbalist(options) if version == FIRST_HERBALIST_VERSION => {
                Plan::Herbalist(super::herbalist::Plan::new(&options, seed, Rules::First))
            }
            Generator::Oasis(options) if version == OASIS_VERSION => {
                Plan::Oasis(super::oasis::Plan::new(&options, seed))
            }
            Generator::BanditCamp(options) if version == BANDIT_CAMP_VERSION => {
                Plan::BanditCamp(super::bandit_camp::Plan::new(&options, seed))
            }
            Generator::DevArea(area) if version == DEV_AREA_VERSION => {
                Plan::DevArea(super::dev_area::Plan::new(&area))
            }
            Generator::Inn if version == INN_VERSION => Plan::Inn,
            _ => return None,
        };
        Some(Self::of_plan(kind, seed, ruin, plan))
    }

    /// A site of `plan`, ruined `ruin` (0 to 5).
    pub(super) fn of_plan(kind: PoiKind, seed: Seed, ruin: u8, plan: Plan) -> Self {
        Self {
            kind,
            seed,
            plan,
            ruined: ruin > 0,
            ruin,
        }
    }

    /// Whether it is a ruined building, and is named as one.
    pub fn is_ruined(&self) -> bool {
        self.ruined
    }

    /// How ruined it is, 0 to 5.
    pub fn ruin(&self) -> u8 {
        self.ruin
    }

    pub fn kind(&self) -> PoiKind {
        self.kind
    }

    /// Whether its levels are a building's floors (going up from the ground)
    /// rather than a cave's depths (going down).
    pub fn is_building(&self) -> bool {
        matches!(
            self.plan,
            Plan::Building(_) | Plan::Farm(_) | Plan::Herbalist(_) | Plan::Inn
        ) || matches!(&self.plan, Plan::Saved(_) if super::saved::goes_up(self.kind))
    }

    /// Whether it is a cave (or a dug dungeon): its levels' floors swell
    /// (`relief::LevelGround::Cave`).
    pub fn is_cave(&self) -> bool {
        matches!(self.plan, Plan::Cave(_))
            || matches!(&self.plan, Plan::Saved(_) if super::saved::is_cave(self.kind))
    }

    /// A bandit camp's campfire cell, which its bandits keep burning; `None`
    /// for any other site.
    pub fn camp_fire(&self) -> Option<(i64, i64)> {
        match &self.plan {
            Plan::BanditCamp(plan) => Some(plan.fire()),
            _ => None,
        }
    }

    /// Whether its last level is a basement: below the ground floor, whatever
    /// its index says.
    pub fn has_basement(&self) -> bool {
        match &self.plan {
            Plan::Building(plan) => plan.has_basement(),
            Plan::Farm(plan) => plan.has_basement(),
            Plan::Herbalist(plan) => plan.house().has_basement(),
            Plan::Saved(area) => area.basement,
            // The lower floor.
            Plan::Inn => true,
            _ => false,
        }
    }

    /// Whether level `index` is under the ground: any of a cave's (its first
    /// level's caves lie inside the hill), or a building's basement.
    pub fn is_underground(&self, index: u32) -> bool {
        self.is_cave() || (self.has_basement() && index + 1 == self.levels())
    }

    /// How many levels it has.
    pub fn levels(&self) -> u32 {
        match &self.plan {
            Plan::Building(plan) => plan.floors(),
            Plan::Cave(plan) => plan.levels(),
            Plan::Town(_) | Plan::Oasis(_) | Plan::BanditCamp(_) | Plan::DevArea(_) => 1,
            Plan::Farm(plan) => plan.levels(),
            Plan::Herbalist(plan) => plan.house().floors(),
            Plan::Inn => crate::inn::FLOORS,
            Plan::Saved(area) => area.levels.len() as u32,
        }
    }

    /// Generates level `index` (`0` is the one entered from the world map:
    /// a building's ground floor, a cave's first level), furnished last
    /// (`furniture::furnish`, `crafting_bench::place_benches`, then
    /// `furnishings::furnish_rooms`; a Dev Area's building brings its own).
    pub fn level(&self, index: u32) -> SiteLevel {
        assert!(index < self.levels(), "no level {index}");
        #[cfg(debug_assertions)]
        Self::count_level();
        if let Plan::Saved(area) = &self.plan {
            return super::saved::level(area, index);
        }
        let mut level = match &self.plan {
            Plan::Building(plan) => plan.level(index),
            Plan::Cave(plan) => plan.level(index),
            Plan::Town(plan) => plan.level(),
            Plan::Farm(plan) => plan.level(index),
            Plan::Herbalist(plan) => plan.level(index),
            Plan::Oasis(plan) => plan.level(),
            Plan::BanditCamp(plan) => plan.level(),
            Plan::DevArea(plan) => plan.level(),
            Plan::Inn => crate::inn::level(index).expect("checked above"),
            Plan::Saved(_) => unreachable!("returned above"),
        };
        // A Dev Area's building brings its own furniture; the inn's comes
        // from its own fixed places (The Way Inn plan, PR 5).
        if !matches!(self.plan, Plan::DevArea(_) | Plan::Inn) {
            crate::furniture::furnish(&mut level, self.kind, self.seed, index, self.ruin);
            let levels = self.levels();
            crate::crafting_bench::place_benches(
                &mut level, self.kind, self.seed, levels, index, self.ruin,
            );
            let casks = self.cellar_casks(index, &level);
            let floor = crate::furnishings::Floor {
                kind: self.kind,
                seed: self.seed,
                index,
                underground: self.is_underground(index),
                ruin: self.ruin,
            };
            crate::furnishings::furnish_rooms(&mut level, floor, &casks);
        }
        level.level.set_natural_walls(self.kind.natural_walls());
        level
    }

    /// What `stairs` on level `index` are built as, the same at both ends:
    /// it depends on the site's seed and the upper of the two levels joined
    /// (the world map counts as above everything). Only for looks; it draws
    /// nothing from the generators' random sequences.
    pub fn stairs_style(&self, index: u32, stairs: Stairs) -> StairsStyle {
        let upper = match stairs.to {
            Exit::WorldMap => -1,
            Exit::Level(to) => i64::from(index.min(to)),
        };
        let choices = StairsStyle::choices(self.kind);
        let hash = self.seed.derive("stairs style").at(&[upper]);
        choices[(hash % choices.len() as u64) as usize]
    }

    /// The casks standing in level `index`'s cellar room (`level` is that
    /// level as generated): none unless it is the site's cellar level
    /// (`shared::cellar`). Their contents are the server's.
    pub fn cellar_casks(&self, index: u32, level: &SiteLevel) -> Vec<crate::cellar::CellarCask> {
        let cellar =
            crate::cellar::cellar_level(self.kind, self.seed, self.levels(), self.has_basement());
        let dev_room = matches!(&self.plan, Plan::DevArea(plan) if !plan.may_have_cellar());
        let inn = matches!(self.plan, Plan::Inn | Plan::Saved(_));
        if cellar != Some(index) || dev_room || inn {
            return Vec::new();
        }
        crate::cellar::cellar_casks(level, self.kind, self.seed, index)
    }
}
