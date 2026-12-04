//! Where the player is working, found the way the server finds it
//! (`connections/tailor/shop.rs`): facing a Spinning Wheel, Loom or
//! Tailor's Table told of, with its tools (used before carried ones), a
//! campfire burning within 2 cells heating a Vat; else, in a town, its
//! virtual workshop (all three benches, every tool at Common, its hearth
//! heating a Vat); else only what is carried, a Vat heated by a lit hearth,
//! fireplace or campfire faced.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::campfire::campfire_faced;
use shared::crafting_bench::{Craft, town_tailor};
use shared::fireplace::fireplace_faced;
use shared::item::Item;
use shared::tailoring::Tailorshop;

use crate::common::{BenchHere, Benches, CurrentDungeon, Facing, GameView, SpotPosition};
use crate::player::Player;

/// The tailoring benches.
pub(super) const BENCHES: [Craft; 3] = [Craft::SpinningWheel, Craft::Loom, Craft::TailorTable];

/// How far from the player, in cells, a campfire heats a bench's Vat (the
/// server's `fire_faced::NEAR`).
const NEAR: i64 = 2;

/// The workshop found, owning what `Tailorshop` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShopNow {
    /// The bench faced: its north-west cell, sent with the order, its tools
    /// and which bench.
    pub(super) bench: Option<((i64, i64), Vec<Item>, Craft)>,
    /// In a town with a virtual tailor's workshop.
    pub(super) town: bool,
    /// A Vat would be heated.
    pub(super) heat: bool,
}

impl ShopNow {
    /// As the rules take it.
    pub(super) fn tailorshop(&self) -> Tailorshop<'_> {
        Tailorshop {
            bench: self.bench.as_ref().map(|(_, tools, _)| &tools[..]),
            craft: self.bench.as_ref().map(|&(_, _, craft)| craft),
            // A town's workshop counts only when no real bench is faced.
            town: self.town && self.bench.is_none(),
            heat: self.heat,
        }
    }

    /// The bench's cell, for the order; none for a town's or carried tools.
    pub(super) fn bench_at(&self) -> Option<(i64, i64)> {
        self.bench.as_ref().map(|(at, _, _)| *at)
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
        let Ok((at, facing)) = self.player.single() else {
            return now;
        };
        let level = &self.dungeon.level;
        let faced = self.here.0.as_ref();
        if let Some((piece, Some(tools))) = faced
            && BENCHES.contains(&tools.craft)
        {
            now.bench = Some((piece.at, tools.tools().to_vec(), tools.craft));
            let (px, py) = at.0.cell();
            now.heat = (py - NEAR..=py + NEAR)
                .any(|y| (px - NEAR..=px + NEAR).any(|x| level.campfire_at(x, y).is_some()));
            return now;
        }
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        if poi.is_some_and(town_tailor) {
            now.town = true;
            now.heat = true;
            return now;
        }
        let lit = |cell: (i64, i64)| self.benches.1.contains(&cell);
        now.heat = if let Some(piece) = fireplace_faced(level, at.0, facing.0) {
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
