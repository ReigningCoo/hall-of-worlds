//! Where the player is working, found the way the server finds it
//! (`connections/glass_pottery/shop.rs`): facing a Potter's Wheel told of,
//! with its tools (used before carried ones) and its wheel; facing a Kiln,
//! with its firing, lit when told so; else, in a town with a Potter, its
//! virtual wheel and kiln (every tool at Common, always lit); else only
//! what is carried, with nothing to throw or fire at.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::crafting_bench::{Craft, town_kiln, town_potters_wheel};
use shared::item::Item;
use shared::pottery::Potshop;

use crate::common::{BenchHere, Benches, CurrentDungeon, GameView};

/// The workshop found, owning what `Potshop` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShopNow {
    /// The Potter's Wheel or Kiln faced: its north-west cell, sent with the
    /// order.
    pub(super) bench: Option<(i64, i64)>,
    /// The Potter's Wheel's tools.
    pub(super) tools: Option<Vec<Item>>,
    /// At a Potter's Wheel, real or a town's.
    pub(super) wheel: bool,
    /// At a Kiln, real or a town's.
    pub(super) kiln: bool,
    /// Whether the Kiln is lit (a town's always is).
    pub(super) lit: bool,
    /// In a town with a Potter.
    pub(super) town: bool,
}

impl ShopNow {
    /// As the rules take it.
    pub(super) fn potshop(&self) -> Potshop<'_> {
        Potshop {
            bench: self.tools.as_deref(),
            wheel: self.wheel,
            kiln: self.kiln,
            lit: self.lit,
            town: self.town,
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
    benches: Res<'w, Benches>,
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
                Craft::PottersWheel => {
                    now.wheel = true;
                    now.tools = Some(tools.tools().to_vec());
                }
                Craft::Kiln => {
                    now.kiln = true;
                    now.lit = tools.always_lit || self.benches.1.contains(&piece.at);
                }
                _ => return self.town(now),
            }
            now.bench = Some(piece.at);
            return now;
        }
        self.town(now)
    }

    /// A town's virtual wheel and kiln, by its Potter.
    fn town(&self, mut now: ShopNow) -> ShopNow {
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        if let Some(kind) = poi {
            let shops: Vec<_> = self.dungeon.buildings.iter().map(|b| b.kind).collect();
            now.town = town_potters_wheel(kind, &shops);
            now.wheel = now.town;
            now.kiln = town_kiln(kind, &shops);
            // A town's kiln is always lit, as the server has it.
            now.lit = now.town;
        }
        now
    }
}
