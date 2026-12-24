//! Where the player is working, found the way the server finds it
//! (`connections/woodwork/shop.rs`): facing a Workbench told of, with its
//! tools and Lathe; else, in a town, its virtual Workbench, its hearth a
//! fire too; else what they carry, at a fire if they face a lit hearth,
//! fireplace or campfire. What lies in reach may be worked too (logs are
//! heavy), and whether wood is still green goes by the world's game day.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::campfire::campfire_faced;
use shared::crafting_bench::{Craft, town_workbench};
use shared::fireplace::fireplace_faced;
use shared::item::Item;
use shared::woodwork::{Workshop, game_day};

use crate::common::{
    BenchHere, Benches, CurrentDungeon, Facing, GameView, ServerClock, SpotPosition,
};
use crate::inventory::GroundInReach;
use crate::player::Player;

/// The workshop found, owning what `Workshop` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShopNow {
    /// The Workbench faced: its north-west cell, sent with the order, and
    /// its tools.
    pub(super) bench: Option<((i64, i64), Vec<Item>)>,
    pub(super) town: bool,
    pub(super) fire: bool,
    pub(super) today: u64,
    /// Everything lying in reach.
    pub(super) lying: Vec<Item>,
}

impl ShopNow {
    /// As the rules take it.
    pub(super) fn workshop(&self) -> Workshop<'_> {
        Workshop {
            bench: self.bench.as_ref().map(|(_, tools)| &tools[..]),
            town: self.town,
            fire: self.fire,
            today: self.today,
            lying: &self.lying,
        }
    }

    /// The Workbench's cell, for the order.
    pub(super) fn bench_at(&self) -> Option<(i64, i64)> {
        self.bench.as_ref().map(|(at, _)| *at)
    }

    /// Whether it is at a Workbench, real or a town's.
    pub(super) fn workbench(&self) -> bool {
        self.workshop().workbench()
    }

    /// An item lying in reach, by id.
    pub(super) fn lying(&self, id: shared::id::Id) -> Option<&Item> {
        self.lying.iter().find(|item| item.id == id)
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
    clock: Res<'w, ServerClock>,
    ground: Res<'w, GroundInReach>,
    player: Query<'w, 's, (&'static SpotPosition, &'static Facing), With<Player>>,
}

/// Keeps `Shop` as the player moves and turns, while the panel is open.
pub(super) fn keep_shop(bench: Res<super::bench::Bench>, here: ShopHere, mut shop: ResMut<Shop>) {
    if bench.is_open() {
        shop.set_if_neq(Shop(here.now()));
    }
}

/// How far from the player, in cells, a campfire heats a Workbench's work:
/// facing the bench, they can't face the fire too.
const NEAR: i64 = 2;

impl ShopHere<'_, '_> {
    /// Whether a lit campfire burns within `NEAR` cells of `at`.
    fn fire_near(&self, at: shared::spot::Spot) -> bool {
        let level = &self.dungeon.level;
        let (px, py) = at.cell();
        (py - NEAR..=py + NEAR)
            .any(|y| (px - NEAR..=px + NEAR).any(|x| level.campfire_at(x, y).is_some()))
    }

    /// The workshop the player is at now.
    fn now(&self) -> ShopNow {
        let mut now = ShopNow {
            today: game_day(self.clock.minutes.max(0.0) as u64),
            lying: self.ground.0.clone(),
            ..ShopNow::default()
        };
        if *self.view.get() != GameView::Dungeon {
            return now;
        }
        let Ok((at, facing)) = self.player.single() else {
            return now;
        };
        let faced = self.here.0.as_ref();
        if let Some((piece, Some(tools))) = faced
            && tools.craft == Craft::Workbench
        {
            now.bench = Some((piece.at, tools.tools().to_vec()));
            now.fire = self.fire_near(at.0);
            return now;
        }
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        if poi.is_some_and(town_workbench) {
            now.town = true;
            now.fire = true;
            return now;
        }
        let level = &self.dungeon.level;
        let lit = |cell: (i64, i64)| self.benches.1.contains(&cell);
        now.fire = if let Some(piece) = fireplace_faced(level, at.0, facing.0) {
            lit(piece.at)
        } else if let Some((piece, Some(tools))) = faced
            && tools.craft.is_hearth()
        {
            lit(piece.at)
        } else {
            let burning = |x: i64, y: i64| level.campfire_at(x, y).is_some();
            campfire_faced(level, at.0, facing.0, burning).is_some()
        };
        now
    }
}
