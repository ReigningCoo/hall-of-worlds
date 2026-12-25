# client: repair

The Repair panel (durability plan PR 6, `shared::durability`'s `repair/`; the server's side is PR 5's `connections/bench/repair.rs`): opened by the Repair ability, a moving panel with four tabs (owner's: Everything, Wearing, Carrying, Nearby) listing every item that can be repaired or cleaned, each row on a background coloured red to green by how well the item works (effectiveness, `1 − (1 − c)²`, not the raw condition: owner), with its condition and ceiling. Choosing one by its name (a click or a tap) shows the tools it needs as `craft_panel`'s octagons (red-edged when none is to hand, else in the quality of the one found), what it uses, the time, and how much comes back; Repair or Clean asks the server (`UseAbility { Repair, target }`), whose wind-up shows `abilities`' progress bar. Not the rules (`shared::durability`) nor the bar (`abilities`' `wind_up_bar.rs`). Native and web.

## Files

- `crates/client/src/repair/mod.rs`: `RepairPlugin`, `OpenRepair { item }`.
- `fab.rs` (FAB menu on items PR 1): `offer_repair` (Repair, or Clean for `Method::Clean`, on an item `OwnItem` or `GroundItem` when `Ability::Repair` is known and the item has a `durability::method`; greyed "Out of reach" or "Nothing to repair" by `needs_repair`), `repair_chosen` (`OpenRepair` with the item's top).
- `markup.rs`: `REPAIR` (`repair/panel` moveable; `tabs`; `empty`; `scroll` holding the `items` table; `pick`; `details` with `chosen`, `tools_row` (`needs_words`, the `tools` canvas), `uses`, `time`, `back`, `refused`, `go`; the `row` template: `row.N` (the strip), `picture.N` (an `object-slot`: the item shrunk to one place), `choose.N` (a quiet button with its name), `condition.N`), `NOTHING_NEAR`.
- `panel.rs`: `Tab` (Everything, Wearing, Carrying, Nearby), `RepairPanel` (document, tab, chosen, rows and details as shown, the choice marked, a repair asked for (`asked_until`, `ASK_WAIT` 2 s) or winding up (`busy`)).
- `here.rs`: `NearNow` (the bench faced's tools, a town's Forge, what lies in reach (`inventory::GroundInReach`); `place()` as `durability::RepairPlace`), `Near` (system parameter: found as the server finds it).
- `rows.rs`: `Row`, `on_tab` (Wearing: worn, held or at the belt itself; Carrying: the rest carried, bags' insides too; Nearby: the bench's tools and what lies in reach), `percent`, `condition_words` ("Broken", "40% (repairs to 90%)"), `show_rows` (`durability::repairable` filtered by tab, looked at only when the panel, what is carried or what is near changes, and drawn again only when the rows do; choosing only moves the pressed-in look; a chosen item gone from the list is forgotten).
- `colours.rs`: `fill_slots` (each row's `SlotShown`), `row_colour` (`common::condition_colour` of effectiveness, washed to 45%), `colour_rows` (`PostUpdate` after `dom::BuildDocuments`: each row's strip's background, only changes written).
- `details.rs`: `Details`, `details_of` (`find_repairable`, `Method::needs` with each found tool's quality (a town's at Common), `repaired_to`, `material_grams`, `repair_seconds`, `plan_repair`'s refusal). `worker_details`: the same for a hireling as the Worker, by its own pack, skills and a town's Forge (`work_repair::WorkBench::to_hand`), `Details::worker` its name.
- `show.rs`: `ToolsCanvas`, `HammerIcon` (a smith's hammer has no picture without its form), `show_details` (worked out when something it reads changes (`Near::is_changed` for what is near) or a wait ends, and drawn again when the details change: words, the tools' octagons, Repair or Clean greyed while refused or waiting).
- `open.rs`: `TAB_NAMES`, `open_panel` (opens on the tab last chosen, or closes; with an item, opens or stays open on Everything with it chosen), `bind_panel`, `notice_closed`, `tell_open` (`common::OpenPanels`).
- `answer.rs`: `answer_panel` (tabs, choosing, Repair sending `UseAbility`; with a hireling as the Worker, Repair and Its own things send `CompanionAsk::Work` with `Task::Repair`),
- `worker.rs` (companions' home plan PR 11): `show_workers` (the Worker dropdown filled by `craft_panel::Workers`, Its own things shown with a hireling chosen, and whether Repair is `offered`: to a hireling always, to You when it can be done now). `follow_repair` (Repair begun holds the button until it lands). With a hireling chosen it wants their sheet (`common::companions::CompanionSheets`), which the details go by; Repair stays offered while refused, as the server may find more (the room's chest at the inn, the bench they face). A `Welcome` or `Killed` lets the button go too. Another character closes the panel.
- `debug_api.rs` (debug API only): `client.repair {open?}`.

## Public API

- `RepairPlugin`, `OpenRepair` (message: `abilities` sends it, `item: None`, when Repair is used from the bar or the Abilities page; `fab.rs` with the item).

## Depends on

- `common` (the `fab` types, `BenchHere`, `CurrentDungeon`, `GameView`, `OpenPanels`, `Session`, `condition_colour`), `inventory` (`Carried`, `GroundInReach`), `character` (`CharacterSheet`), `connection` (`FromServer`, `ToServer`), `craft_panel` (`ToolLook`, `spawn_tool`), `dom`, `widgets` (`UiId`, `ToolEdge`, `GRID_COLOUR`), `shared::durability`, `shared::crafting_bench::town_forge`, `shared::protocol`.

## Used by

- `abilities` (`use_slots.rs` opens it); the menu of choices on an item (`fab.rs`).

## Notes

- Everything is worked out by the same rules the server checks (`RepairPlace`), so what the panel says can be done is what the server does. Items lying in reach are listed alone, never stacks.
- A row's name is a button so choosing works by touch as by mouse; the picture's popup opens on resting a pointer or a finger on it.
