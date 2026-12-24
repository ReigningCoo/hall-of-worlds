# shared: tree

Trees that can be felled (woodcutting plan, `docs/context/design/food-gathering.md`): the 27 wild kinds and which one a `Cell::Tree` is, every tree's wood and logs (fruit trees' by their fruit), and a felled tree's stages as it grows back with their walking costs. Not felling itself, logs as items or the abilities: `shared::woodcutting`. The server saves felled trees and sets their stages on levels (`dungeon::Level::felled_at`); the client draws them (`plants`, `dungeon_map`). Research: `docs/context/research-trees.md`.

## Files

- `crates/shared/src/tree.rs`: the module list and re-exports. Tests in `tree/tests.rs`.
- `tree/kind.rs`: `TreeKind`, `Group`, `Commonness`.
- `tree/table.rs`: `TreeDef`, `TREES` (one row per kind), `TreeKind::{all, def, name}`.
- `tree/roll.rs`: `Setting`, `TreeKind::roll`.
- `tree/stage.rs`: `TreeStage` and its times and costs.
- `tree/fruit_wood.rs`: `fruit_wood`, `fruit_kindling`, the fruit trees' woods and logs (or kindling) by key.
- `tree/standing.rs`: `Tree`, `Tree::fruit_stage`.
- `tree/trunk.rs`: `trunk_spot`, `TRUNK_JITTER`.

## Public API

- `TreeKind` (27, saved by name): Scots pine to ebony. `TreeDef { kind, name, group, biomes, celsius, commonness, wet, wood, logs }` in `TREES`: where it grows (biomes, yearly °C range), `Group::{Conifer, Broadleaf}`, `Commonness::{Common, Uncommon, Rare}` (`weight` 4, 2, 1), `wet` (willow, alder), its wood (`material::Material`) and the logs a grown one gives (1 to 12, the research's formula from height and trunk).
- `Setting { biome, celsius, narrow, lush, near_water }` (per mille; `of(ClimateSample, Cover, near_water)`), `TreeKind::roll(setting, hash)`: a cell's wild tree from its place and a hash of the cell: conifer with chance `narrow`, else broadleaf (the other group if none suits); suiting kinds weighted twice their commonness within their range, once within 3 °C of it; `lush` over 500 keeps to rainforest kinds (tropical from 20 °C); willow and alder common near water, rare elsewhere; the kind nearest by temperature where nothing suits.
- `fruit_wood(key) -> Option<(Material, u8)>`: a trunked fruit plant's wood and grown logs (57 of them); `fruit_kindling(key)`: banana, papaya and saguaro, without true wood, give kindling instead (10, 5 and 15 grown, of their own `Banana`, `Papaya`, `Saguaro` woods).
- `Tree::{Wild(TreeKind), Fruit(String)}`: `wood()` (for logs or kindling), `logs(stage)`, `kindling(stage)` (scaled as logs); `Tree::fruit_stage(FruitStage)`: a standing fruit tree is young in its first round, else grown.
- `TreeStage::{Stump, Cleared, Sapling, Young, HalfGrown, Grown}`: `after_felling(minutes)` (a stump for `STUMP_MINUTES`, a day; `Cleared`, nothing, until `REGROW_MINUTES`, 5 days; then a stage every `STAGE_MINUTES`, a week; `Grown` when the saved entry can go), `cost_per_mille()` (1000 a sapling or cleared, `STUMP_COST_PER_MILLE` 1500 a stump or young tree, `HALF_GROWN_COST_PER_MILLE` 3000, `None` grown: it blocks), `can_fell()` (young and up), `logs(grown)` (a quarter young, half half-grown, at least 1; none from a stump or sapling).

- `trunk_spot(x, y) -> Spot` (grass and wind plan PR 1): where a wild tree's trunk stands, its cell's middle moved by a hash of the cell up to `TRUNK_JITTER` (48 units) east or west and north or south, so woods aren't a grid; nothing saved. `dungeon::Level::trunk_at` gives it for a wild tree (`Cell::Tree` with no fruit plant), the middle for a fruit trunk; `clearance`'s trunk blocker, `woodcutting::tree_faced` and the client's tree models, picking and fungi on stumps all go by it.

## Depends on

- `climate` (`Biome`, `ClimateSample`), `vegetation` (`Cover`), `rng` and `spot` (`trunk_spot`), `material` (`Material`, `Material::wood`), `herb` (`MINUTES_PER_DAY`), `serde`; tests `fruit`.

## Used by

- `dungeon` (`Level::felled_at`, `Level::tree_kind_at`), `protocol` (`SeenFelled`, `SeenTree`), `woodcutting` (`holds_tree`), `wilderness` (`tree_kind_at`, `site_tree_kind`); the server's felling and saves; the client's tree models (`plants::TreeModels`, `dungeon_map::trees`).

## Notes

- A wild tree's kind is never saved: it is rolled again from the cell (`Wilderness::tree_kind_at`), so changing the table or the roll changes standing trees; a felled one's logs are given as it falls.
- The roll's weights and the 3 °C border are Claude's, from the research's suggestion; fruit trees don't join the wild roll (plan).
- World time is game minutes, as plants' growth (`fruit`, `herb`).
- `TRUNK_JITTER` 48 (the plan's first guess was 60): two trunks side by side are never under 84 units apart, so a Medium creature (80 needed) always squeezes between them (clearance's test `between_two_trunks_side_by_side`).
