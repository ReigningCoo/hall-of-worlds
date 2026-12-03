//! Where the player is working, found the way the server finds it
//! (`connections/leatherwork/shop.rs`): facing a Leatherworker's Bench told
//! of, with its tools (used before carried ones); facing a Tannery, with its
//! Vat; else, in a town, its virtual bench (every tool at Common) and
//! Tannery; else only what is carried.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::crafting_bench::{Craft, town_leather_bench, town_tannery};
use shared::item::Item;
use shared::leatherwork::Leathershop;

use crate::common::{BenchHere, CurrentDungeon, GameView};

/// The workshop found, owning what `Leathershop` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShopNow {
    /// The Leatherworker's Bench faced: its north-west cell, sent with a
    /// making's order, and its tools.
    pub(super) bench: Option<((i64, i64), Vec<Item>)>,
    /// The Tannery faced: its cell, sent with a tanning's order.
    pub(super) tannery: Option<(i64, i64)>,
    /// In a town with a virtual bench and Tannery.
    pub(super) town: bool,
}

impl ShopNow {
    /// As the rules take it for a making.
    pub(super) fn making(&self) -> Leathershop<'_> {
        Leathershop {
            bench: self.bench.as_ref().map(|(_, tools)| &tools[..]),
            // A town's bench counts only when no real one is faced.
            town: self.town && self.bench.is_none(),
            tannery: false,
            vat_room: false,
        }
    }

    /// As the rules take it for a tanning, with room in the Vat or not.
    pub(super) fn tanning(&self, vat_room: bool) -> Leathershop<'_> {
        Leathershop {
            bench: None,
            town: false,
            tannery: self.has_vat(),
            vat_room,
        }
    }

    /// Whether a Vat is to hand: a Tannery faced, or a town's.
    pub(super) fn has_vat(&self) -> bool {
        self.tannery.is_some() || self.town
    }

    /// The bench's cell for an order: the Tannery's to tan, the
    /// Leatherworker's Bench's to make; none for a town's or carried tools.
    pub(super) fn bench_at(&self, tans: bool) -> Option<(i64, i64)> {
        match tans {
            true => self.tannery,
            false => self.bench.as_ref().map(|(at, _)| *at),
        }
    }
}

/// The workshop, kept up to date while the panel is open (changed only
/// when it changes, for the rest to redraw).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(super) struct Shop(pub(super) ShopNow);

/// What finding the workshop reads.
#[derive(SystemParam)]
pub(super) struct ShopHere<'w> {
    view: Res<'w, State<GameView>>,
    dungeon: Res<'w, CurrentDungeon>,
    here: Res<'w, BenchHere>,
}

/// Keeps `Shop` as the player moves and turns, while the panel is open.
pub(super) fn keep_shop(bench: Res<super::bench::Bench>, here: ShopHere, mut shop: ResMut<Shop>) {
    if bench.is_open() {
        shop.set_if_neq(Shop(here.now()));
    }
}

impl ShopHere<'_> {
    /// The workshop the player is at now.
    fn now(&self) -> ShopNow {
        let mut now = ShopNow::default();
        if *self.view.get() != GameView::Dungeon {
            return now;
        }
        if let Some((piece, Some(tools))) = self.here.0.as_ref() {
            match tools.craft {
                Craft::LeatherBench => now.bench = Some((piece.at, tools.tools().to_vec())),
                Craft::Tannery => now.tannery = Some(piece.at),
                _ => {}
            }
        }
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        now.town = poi.is_some_and(|kind| town_leather_bench(kind) && town_tannery(kind));
        now
    }
}
