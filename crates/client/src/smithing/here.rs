//! Where the player is smithing, found the way the server finds it
//! (`connections/smith/smithy.rs`): facing a Forge told of, with its
//! tools (used before carried ones) and its fire (lit when told so, or
//! always lit); else, in a town, its virtual Forge, always lit, lending its
//! anvil, slack tub and grindstone; else only what is carried, with no
//! forge's heat.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::crafting_bench::{Craft, town_forge};
use shared::item::Item;
use shared::smithing::{ForgeHeat, Smithy};

use crate::common::{BenchHere, Benches, CurrentDungeon, GameView};

/// The smithy found, owning what `Smithy` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SmithyNow {
    /// The Forge faced: its north-west cell, sent with the order, and its
    /// tools.
    pub(super) bench: Option<((i64, i64), Vec<Item>)>,
    pub(super) town: bool,
    pub(super) heat: ForgeHeat,
}

impl SmithyNow {
    /// As the rules take it.
    pub(super) fn smithy(&self) -> Smithy<'_> {
        Smithy {
            bench: self.bench.as_ref().map(|(_, tools)| &tools[..]),
            town: self.town,
            heat: self.heat,
        }
    }

    /// The Forge's cell, for the order.
    pub(super) fn bench_at(&self) -> Option<(i64, i64)> {
        self.bench.as_ref().map(|(at, _)| *at)
    }
}

/// The smithy, kept up to date while the panel is open (changed only when
/// it changes, for the rest to redraw).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(super) struct Forge(pub(super) SmithyNow);

/// What finding the smithy reads.
#[derive(SystemParam)]
pub(super) struct ForgeHere<'w> {
    view: Res<'w, State<GameView>>,
    dungeon: Res<'w, CurrentDungeon>,
    benches: Res<'w, Benches>,
    here: Res<'w, BenchHere>,
}

/// Keeps `Forge` as the player moves and turns, while the panel is open.
pub(super) fn keep_forge(
    bench: Res<super::bench::Bench>,
    here: ForgeHere,
    mut forge: ResMut<Forge>,
) {
    if bench.is_open() {
        forge.set_if_neq(Forge(here.now()));
    }
}

impl ForgeHere<'_> {
    /// The smithy the player is at now.
    fn now(&self) -> SmithyNow {
        let mut now = SmithyNow::default();
        if *self.view.get() != GameView::Dungeon {
            return now;
        }
        if let Some((piece, Some(tools))) = self.here.0.as_ref()
            && tools.craft == Craft::Forge
        {
            let lit = tools.always_lit || self.benches.1.contains(&piece.at);
            now.heat = ForgeHeat {
                forge: true,
                lit,
                always_lit: tools.always_lit,
            };
            now.bench = Some((piece.at, tools.tools().to_vec()));
            return now;
        }
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        if poi.is_some_and(town_forge) {
            now.town = true;
            // A town's forge is always lit, as the server has it.
            now.heat = ForgeHeat {
                forge: true,
                lit: true,
                always_lit: true,
            };
        }
        now
    }
}
