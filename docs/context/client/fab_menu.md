# client: fab_menu

The menu of choices (a radial "FAB" menu, FAB menu plan PRs 1 and 2 of 5): a right click, a right press held still, or a finger held still on the play area opens a ring of round buttons round the point, each an action for what is there, grouped ones in a submenu ring, ones that can't be done now greyed with the reason. It opens the menu, lets the player point and pick, and draws it; it doesn't know any action but its own (Examine, "Also here"): feature modules offer theirs for the target's categories and act on what is picked (`common::fab`). Plan and owner's choices: `~/.claude/plans/i-want-to-create-stateless-seal-of-95898d8f-…md`, `decisions.md` (2026-12-15).

## Files

- `crates/client/src/fab_menu/mod.rs`: `FabMenuPlugin`; the `common::FabSystems` chain in `Update` (`Clear`, `Find`, `Settle`, `Answer`, `Show`); input in `PreUpdate` after `dom::DomInput::Send`, before `Front` (so Esc is the menu's before the system menu's); `clear_items`.
- `geometry.rs`: the ring's shape apart from Bevy (interface pixels, radians clockwise from 12): `BUTTON` 48, `RING` 110 (30° apart, `STEP`, at most `MOST` 12), `OUTER_RING` (a submenu, the same pixels apart: `outer_step`, `submenu_angles` from the group's angle clockwise), `DEAD` round the centre, `INNER_LIMIT`, `OUTER_LIMIT`; `place`, `bearing`, `nearest` (each item's whole wedge), `zone` (`Zone`: centre, a first-ring or submenu wedge, outside; with no submenu the first ring's wedges reach all the way out, for flicks), `extent`, `clamp_centre` (pushed in from the window's edges).
- `layout.rs`: `Ring` (items and angles), `first_ring` (no group, by `FabItem::slot`), `submenu`, `is_group`, `has_groups`.
- `state.rs`: `Using` (resource: `Mode::Held` while the right button or finger is down, letting go picks; `Mode::Clicked` stays open; the point and centre, item pointed at and for how long, the open submenu, time open, the level it opened on), `rings`, `under`, `keyed_ring`.
- `things.rs`: `Under` (system parameter: `view3d::HoveredToken`, `Other`, `HoverName`, `HoveredBag`, `HoveredOnMap`, `HoveredInSky`, the level), `things_here` (topmost first as the hover box orders them: sky, token (a creature by `Other`), bag, the map's place; the ground always last with no categories), `settle` (things nothing was found for go; none left closes).
- `open.rs`: `Pending`, `open_menu` (a right press not on the interface and not while holding something: moved past `CLICK_SLOP` 5 px it turns the camera and is dropped; let go it opens `Clicked`; held `HOLD_OPENS` 0.25 s it opens `Held` at the press; a finger still `LONG_PRESS` 0.5 s opens `Held` under it; writes `FabOpened` and `PointedAtMap`), `eat_tap` (the tap lifting the finger that opened it is taken away).
- `pick.rs`: `use_menu` (while open, takes every left and right press, Esc and 1–0 from the input: pointing follows wedges, a rest of `SUBMENU_REST` 0.2 s on a group opens its submenu and another first-ring item closes it; letting a held press go on an item picks it, near where it opened or in the centre leaves it open, elsewhere closes; in `Clicked` a click or tap picks or closes, a right press closes), `close`.
- `also_here.rs`: `offer_also_here` (the other things at the point as "Also here" ▸, `also.<index>`), `switch` (the menu about that one instead).
- `examine.rs`: `offer_examine` (anything `Named`), `examine` (its name as a `notices::Notify`).
- `close.rs`: `close_when_gone` (a creature no longer seen, a token gone, the view or level changed), `close_when_empty` (nothing offered).
- `shown.rs`: `Shown` (`Button`, `Tip`: the menu as data this frame; the tooltip after `TIP_REST` 0.4 s, outside the ring along the item's direction, with a greyed item's reason).
- `draw.rs`: `draw_menu` (a layer across the window, `dom::OwnPointer` at `layer_z(0) - 1`, drawn again only when `Shown` changes; grows in over `GROW` from its centre, not with Reduce Motion), `MenuLayer`; `draw/parts.rs`: `Hub` (a node of no size at the centre the ring is placed round and that grows), the buttons (round, raised or grey, the hover edge, faded behind a submenu), the centre's label, the tooltip, the line back to the point.

## Public API

- `FabMenuPlugin`. What other modules use is in `common` (`fab.rs`, `fab/`): `FabMenu` (resource: `open`, `items`; `target()`, `offer()`, `fresh_mut()`), `FabOpen` (`things`, `chosen`, `fresh`), `FabTarget` (`thing`, `name`, `categories`, `at`, `cell`), `FabThing`, `FabCategory` (`Named`, `Walkable`, `Creature`, `Hostile`, `Player`, `Talks`, `Trades`, `Corpse`), `FabCategories`, `FabItem` (`key`, `icon`, `label`, `slot`, `group`, `state`), `FabIcon` (`Icon` by asset name, `Picture` by `dom::Pictures` name), `FabState` (`Ready`, `OutOfReach` (picking walks first), `Unable`), `fab_slot`, `FabSystems`, `FabChosen { key, target, walk }`, `FabOpened(Vec2)`.

## Depends on

- `common` (the `fab` types, `PointerPosition`, `UiPointer`, `TouchGesture`, `PointedAtMap`, `Other`, `HoverName`, `HoveredBag`, `HoveredOnMap`, `HoveredInSky`, `CurrentDungeon`, `GameView`, `Preferences`, `NO_QUALITY_NAME`), `dom` (`Hit`, `HeldObject`, `OwnPointer`, `Pictures`, `DomInput`), `view3d` (`HoveredToken`), `widgets` (`layer_z`, theme colours, `TextSize`), `notices` (`Notify`).

## Used by

- Through `common`: `target` (`FabOpened`: targets a creature at once, or clears the target), `dungeon_map` (`face_point/fab.rs`: finds the cell, names and makes the ground `Walkable`, offers and does Walk here), `map_marks` (`fab.rs`: Mark ▸ with the ten icons, wilderness only), `view3d` (no camera turning while open).
- Creatures (PR 2): `entities` (`fab.rs`: `Player`, `Hostile`, `Talks`), `abilities` (`fab/`: Attack, Ranged Attack on `Hostile`; Cast ▸ with the bar's spells on `Creature`), `trade` (`fab.rs`: finds `Trades`, offers Trade), `talk` (`inn/fab.rs`: Talk on `Talks`), `chat` (`fab.rs`: Tell on `Player`), `group` (`fab.rs`: Group ▸ Invite, Promote, Remove on `Player`), `butcher` (`fab.rs`: finds `Corpse`, offers Butcher and Open).

## Notes

- How an owner adds actions: in `FabSystems::Answer`, if `menu.target()` has a category it serves, `menu.offer(FabItem)` every frame while open (so greying follows reach live); read `FabChosen` by its keys and act through the module's usual path, walking first when `walk`. A finder that knows more of a new menu fills in `FabTarget` (cell, categories, name) in `FabSystems::Find` through `fresh_mut()`.
- Items keep their place by `slot` (lower first, clockwise from the top), greyed rather than left out when they can't be done, so the same kind of target always has the same layout. The first ring holds 12; groups are for lists.
- Several things at one point: the topmost is the target, the rest (the ground too, when it can be walked to) are "Also here".
- The menu stays where it opened while the game goes on (movement keys still work); a right drag doesn't turn the camera while it is open. Nothing behind it is pointed at or named while open (its layer is the `dom::Hit` target).
- Its pieces are UI nodes made in code, not markup: a ring at angles, round, needs placing markup doesn't do. Sizes are in interface pixels, so `UiScale` scales it.
- What each kind shows, by slot (`fab_slot`): a mob Attack, Ranged Attack, Cast ▸, Talk (inn folk), Trade (those who trade), Examine; a player Cast ▸, Trade, Tell, Group ▸, Examine; a body Butcher, Open, Examine. Out of reach is walked to by each owner's usual way: `abilities`' queue and `player::Approach` (Ranged Attack into its range), `talk`'s `ask_folk`, `trade`'s approach then `OpenTradeWith`, `butcher`'s walk to the body's cell.
- Not built yet: highlighting doors, benches and plants a menu is about (PR 3; a creature gets the target's reticule, and a menu pushed from an edge draws a line and ring back to the point), keys' numbers shown on the buttons, gamepad.
