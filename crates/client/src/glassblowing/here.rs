//! Where the player is glassblowing, found the way the server finds it
//! (`connections/glass_pottery/shop.rs`): facing a Glass Furnace told of,
//! with its tools (used before carried ones), its lehr and its fire (lit
//! when told so, or always lit); else, in a town with a Glassworks, its
//! virtual furnace (every tool at Common, always lit); else only what is
//! carried, with no furnace to work at.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::crafting_bench::{Craft, town_glass_furnace};
use shared::glassblowing::Glassworks;
use shared::item::Item;

use crate::common::{BenchHere, Benches, CurrentDungeon, GameView};

/// The workshop found, owning what `Glassworks` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct WorksNow {
    /// The Glass Furnace faced: its north-west cell, sent with the order,
    /// and its tools.
    pub(super) bench: Option<((i64, i64), Vec<Item>)>,
    /// Whether the furnace faced is lit.
    pub(super) lit: bool,
    /// In a town with a Glassworks.
    pub(super) town: bool,
}

impl WorksNow {
    /// As the rules take it.
    pub(super) fn glassworks(&self) -> Glassworks<'_> {
        Glassworks {
            bench: self.bench.as_ref().map(|(_, tools)| &tools[..]),
            town: self.town,
            lit: self.lit,
        }
    }

    /// Whether the lehr is to hand: a furnace faced, or a town's.
    pub(super) fn has_lehr(&self) -> bool {
        self.bench.is_some() || self.town
    }

    /// The furnace's cell, for the order; none for a town's.
    pub(super) fn bench_at(&self) -> Option<(i64, i64)> {
        self.bench.as_ref().map(|(at, _)| *at)
    }
}

/// The workshop, kept up to date while the panel is open (changed only
/// when it changes, for the rest to redraw).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(super) struct Works(pub(super) WorksNow);

/// What finding the workshop reads.
#[derive(SystemParam)]
pub(super) struct WorksHere<'w> {
    view: Res<'w, State<GameView>>,
    dungeon: Res<'w, CurrentDungeon>,
    benches: Res<'w, Benches>,
    here: Res<'w, BenchHere>,
}

/// Keeps `Works` as the player moves and turns, while the panel is open.
pub(super) fn keep_works(
    bench: Res<super::bench::Bench>,
    here: WorksHere,
    mut works: ResMut<Works>,
) {
    if bench.is_open() {
        works.set_if_neq(Works(here.now()));
    }
}

impl WorksHere<'_> {
    /// The workshop the player is at now.
    fn now(&self) -> WorksNow {
        let mut now = WorksNow::default();
        if *self.view.get() != GameView::Dungeon {
            return now;
        }
        if let Some((piece, Some(tools))) = self.here.0.as_ref()
            && tools.craft == Craft::GlassFurnace
        {
            now.lit = tools.always_lit || self.benches.1.contains(&piece.at);
            now.bench = Some((piece.at, tools.tools().to_vec()));
            return now;
        }
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        if let Some(kind) = poi {
            let shops: Vec<_> = self.dungeon.buildings.iter().map(|b| b.kind).collect();
            now.town = town_glass_furnace(kind, &shops);
        }
        now
    }
}
