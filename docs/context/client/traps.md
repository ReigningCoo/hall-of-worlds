# client: traps

Traps on the client (traps plan PR 7): the traps the player knows on their level as the server tells them, Disarm Trap and Set Trap from the bar (choosing a known trap, or a carried trap or trigger and a place, on the map), linking a new trap into a sequence after one of the player's own, and working a found safety by a click or tap. Drawing traps and naming them on hover is `dungeon_map`'s (`traps.rs`, `traps/`); the timed bars for setting and disarming are `abilities`' wind-up bar (the server's `AbilityStarted`); what the server answers is worded by `notices`.

## Files

- `crates/client/src/traps/mod.rs`: `TrapsPlugin`; resources and messages; `choosing::add`; the Update systems chained.
- `known.rs`: `KnownTraps` (the traps and, trap puzzles plan PR 4, the puzzle parts known on the level; `at`, `safety_at`, `part_at` by a lever's or wheel's wall cell or a floor stone's own, `by_id`), `take_traps` (set from `ServerMessage::Traps`, forgotten on `Welcome`, `EnterLevel`, `EnterHall`, `OnWorldMap`).
- `asks.rs`: the public messages and `TrapAim`.
- `choosing.rs`: `Choosing` (Off, Disarm, Set with the item and the trap it follows); `show_choosing` (the ability's green edge through `common::OpenPanels`, Set Trap's while its panel is up too; `TrapAim` in step; a bar "Click or tap ..." through `common::ProgressAsk`), `follow_aim` (off once `dungeon_map` took the click), `add` and `stop_choosing` (Esc, a step or a journey; `PreUpdate`, after `InputSystems` and before `dom::DomInput::Front`, so Esc is read and the system menu doesn't see it).
- `use_ability.rs`: `use_trap_abilities`: Disarm Trap asks at once for a known trap within a cell, else starts choosing; Set Trap opens or closes its panel; used again while choosing, either stops.
- `set_panel.rs`, `set_panel/`: Set Trap's requester (`set_trap`): what to set (`Inventory::carried_traps`), "Set off after" (Nothing, or one of the player's own known traps by name and direction, "(far)" past linking reach), Choose Place, Cancel; `SetPanel::toggle` (Set Trap from the bar) and closing forget the place or trap the menu of choices gave it (`markup.rs`, `show.rs`, `answer.rs`).
- `picked.rs`: `take_picked`: a cell chosen while choosing: Disarm takes the known trap nearest it within a cell; Set works out where (`place.rs`), then asks (`pending.rs`); `notices::Notify` when nothing fits.
- `place.rs`: `trap_at`: where a piece would be set for a cell chosen (a chest or door it goes on, the ground, else a wall beside: the wall and the open cell in front nearest the player), as the server checks. Tests.
- `disarm.rs`: `REACH` (1 cell), `in_reach`, `nearest`.
- `pending.rs`: `Pending`, `Asking`: an ask sent at once within reach, else after walking beside the cell (never onto a known trap; `player::TravelTo`), forgotten if the player stops elsewhere.
- `safety.rs`: `by_hand` (lever pulled, lock turned, hole pushed; a heat catch, sky or puzzle safety only a notice), `take_safety_clicks` (`TrapAsk::Work` through `pending.rs`; a puzzle part's `SafetyClicked` with `part` asks `ByHand::Flip` at its wall or cell).
- `crates/client/src/traps/fab/` (FAB menu plan PR 3): `find_traps` (a known trap at the cell makes it `Trappable`; an own trap, safety or puzzle part `Safety`), `disarm.rs` (Disarm Trap, greyed with no known trap there, asked as from the bar), `safety.rs` (Work, as a click on the safety, `SafetyClicked`, greyed with `by_hand`'s reason), `set.rs` (Set Trap here and Link: Set Trap's panel opened with `SetPanel::here` placing at that cell, or `link` choosing the own trap to follow).

## Public API

- `TrapsPlugin`.
- `KnownTraps` (resource): every trap the player knows on their level (`shared::trap::KnownTrap`, `.0`) and every puzzle part they see or remember there (`shared::trap::KnownPart`, `.1`), for `dungeon_map` to draw and name.
- `TrapAim` (resource): choosing a cell for a trap; `dungeon_map`'s next left click or tap is then `TrapPicked`, and it turns this off.
- `TrapPicked { x, y }`, `SafetyClicked { x, y, part }` (messages from `dungeon_map`), `UseTrapAbility(Ability)` (from `abilities`' bar and Abilities page).

## Depends on

- `common` (`OpenPanels`, `ProgressAsk`, `MapPosition`, `CurrentDungeon`), `connection`, `dom`, `inventory` (`Carried`), `player` (`Player`, `PlayerMoving`, `TravelTo`, `TakeStep`), `notices` (`Notify`), `shared::trap`.

## Used by

- `abilities` (`UseTrapAbility`), `dungeon_map` (`KnownTraps`, `TrapAim`, `TrapPicked`, `SafetyClicked`).

## Notes

- Walking up first: Disarm, Set and working a safety all need the cell within one of the player, as the server checks; walking never ends on a known trap.
- Linking (`TrapAsk::Set`'s `after`) offers only the player's own traps (`KnownTrap::own`); the server refuses one too far (`LINK_CELLS`) or that can't be linked, worded by `notices`.
- Set Trap's requester, choosing on the map and an ask waiting for the player to walk there are forgotten for another character (`connection::ForgetOn`).
