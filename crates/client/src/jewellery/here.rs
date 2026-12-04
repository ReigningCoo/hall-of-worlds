//! Where the player is working, found the way the server finds it
//! (`connections/jewellery/shop.rs`): facing a Jeweller's Bench told of,
//! with its tools (used before carried ones) and its furnace (lit when told
//! so), a campfire within 2 cells a flame; facing a Lapidary Wheel, with its
//! Lap and the abrasives in its storage; facing a Forge, whose fire heats
//! the Crucible and Blowpipe; else, in a town, its virtual Jeweller's Bench
//! (with a Jeweller: every tool, always lit) and Lapidary Wheel (with a Gem
//! Cutter); else only what is carried, a lit fire faced a flame for the
//! Blowpipe.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::campfire::campfire_faced;
use shared::crafting_bench::{Craft, town_jewellers_bench, town_lapidary_wheel};
use shared::fireplace::fireplace_faced;
use shared::item::Item;
use shared::jewellery::{Heat, Jewelshop};

use crate::common::{BenchHere, Benches, CurrentDungeon, Facing, GameView, SpotPosition};
use crate::player::Player;

/// How far from the player, in cells, a campfire is a flame at a bench
/// (the server's `fire_faced::NEAR`).
const NEAR: i64 = 2;

/// The workshop found, owning what `Jewelshop` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShopNow {
    /// The bench faced (a Jeweller's Bench, Lapidary Wheel or Forge): its
    /// north-west cell, sent with the order, and which.
    pub(super) bench: Option<((i64, i64), Craft)>,
    /// A Jeweller's Bench's tools.
    pub(super) tools: Option<Vec<Item>>,
    /// What lies in a Lapidary Wheel's storage.
    pub(super) storage: Vec<Item>,
    pub(super) town: bool,
    pub(super) lapidary: bool,
    pub(super) heat: Heat,
}

impl ShopNow {
    /// As the rules take it.
    pub(super) fn jewelshop(&self) -> Jewelshop<'_> {
        Jewelshop {
            bench: self.tools.as_deref(),
            town: self.town,
            lapidary: self.lapidary,
            storage: &self.storage,
            heat: self.heat,
        }
    }

    /// The bench's cell, for the order; none for a town's or carried tools.
    pub(super) fn bench_at(&self) -> Option<(i64, i64)> {
        self.bench.map(|(at, _)| at)
    }
}

/// The workshop, kept up to date while the panel is open (changed only
/// when it changes, for the rest to redraw).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(super) struct Shop(pub(super) ShopNow);

/// What finding the workshop reads.
#[derive(SystemParam)]
pub(super) struct ShopHere<'w, 's> {
    view: Res<'w, State<GameView>>,
    dungeon: Res<'w, CurrentDungeon>,
    benches: Res<'w, Benches>,
    here: Res<'w, BenchHere>,
    player: Query<'w, 's, (&'static SpotPosition, &'static Facing), With<Player>>,
}

/// Keeps `Shop` as the player moves and turns, while the panel is open.
pub(super) fn keep_shop(bench: Res<super::bench::Bench>, here: ShopHere, mut shop: ResMut<Shop>) {
    if bench.is_open() {
        shop.set_if_neq(Shop(here.now()));
    }
}

impl ShopHere<'_, '_> {
    /// The workshop the player is at now.
    fn now(&self) -> ShopNow {
        let mut now = ShopNow::default();
        if *self.view.get() != GameView::Dungeon {
            return now;
        }
        let Ok((at, _)) = self.player.single() else {
            return now;
        };
        let level = &self.dungeon.level;
        let (px, py) = at.0.cell();
        let near = (py - NEAR..=py + NEAR)
            .any(|y| (px - NEAR..=px + NEAR).any(|x| level.campfire_at(x, y).is_some()));
        if let Some((piece, Some(tools))) = self.here.0.as_ref() {
            let lit = tools.always_lit || self.benches.1.contains(&piece.at);
            let fired = Heat {
                furnace: lit,
                flame: lit || near,
            };
            match tools.craft {
                Craft::JewellersBench => now.tools = Some(tools.tools().to_vec()),
                Craft::LapidaryWheel => {
                    now.lapidary = true;
                    now.storage = tools.storage().to_vec();
                }
                Craft::Forge => {}
                _ => return self.away(now),
            }
            now.heat = match tools.craft {
                Craft::LapidaryWheel => Heat {
                    furnace: false,
                    flame: near,
                },
                _ => fired,
            };
            now.bench = Some((piece.at, tools.craft));
            return now;
        }
        self.away(now)
    }

    /// A town's virtual benches, or carried tools only, with a lit fire
    /// faced a flame.
    fn away(&self, mut now: ShopNow) -> ShopNow {
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        if let Some(kind) = poi {
            let shops: Vec<_> = self.dungeon.buildings.iter().map(|b| b.kind).collect();
            now.town = town_jewellers_bench(kind, &shops);
            now.lapidary = town_lapidary_wheel(kind, &shops);
        }
        now.heat = Heat {
            furnace: now.town,
            flame: now.town || self.fire_faced(),
        };
        now
    }

    /// Whether a lit hearth, fireplace or campfire is faced.
    fn fire_faced(&self) -> bool {
        let Ok((at, facing)) = self.player.single() else {
            return false;
        };
        let level = &self.dungeon.level;
        let lit = |cell: (i64, i64)| self.benches.1.contains(&cell);
        if let Some(piece) = fireplace_faced(level, at.0, facing.0) {
            return lit(piece.at);
        }
        if let Some((piece, Some(tools))) = self.here.0.as_ref()
            && tools.craft.is_hearth()
        {
            return tools.always_lit || lit(piece.at);
        }
        let burning = |x: i64, y: i64| level.campfire_at(x, y).is_some();
        campfire_faced(level, at.0, facing.0, burning).is_some()
    }
}
