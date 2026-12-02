# shared: shop

What town shops have in stock, and working it out when one is opened. Only the server will call it, as the seed is secret. It makes no items, since ids are the server's: it says which old stock to keep and what to add. The server calls it when a shop is opened (`sites::open_trade`).

## Files

- `crates/shared/src/shop.rs`: `Shop`, `sells`, `NewStock`, `Restocked`, `catch_up`, `REPLACED_AFTER`, `TOP_UP_AFTER`, `DOOR_REACH` (360 units from the door's middle: any cell beside it), `beside_door(spot, door)` (the one rule both sides use for talking at doors; trading goes by `trade::shop_in_reach`, 5 cells), `SOLD_KEPT_FOR` (7 game days) and `sold_gone(sold_at, now)`: what players sold a shop goes sooner than its own stock (trading plan PR 3; the server marks it in `BuildingSave::sold`). Tests. In `shop/`: `shop.rs` (`Shop`), `sells.rs`, `armoursmith.rs` (the armoursmith's long list: every armour piece and set, and shields), `bottled.rs` (what shops' bottles hold), `catch_up.rs`, `herb_stock.rs` (`could_stock_herb`), `stock_form.rs` (`give_stock_form`).

## Public API

- `sells(BuildingKind)`: what it sells, with weights; empty if it isn't a shop. Herbalists and potion shops sell Sulphur and Mercury (Retort solids, one at a time). Vessels (drinks PR 2) at carpenters (with taps), leatherworkers, jewellers and herbalists. Blacksmiths sell the Keyring, herbalists the Herb Pouch, eggs (`shared::farmyard`, until towns have farm shops or general stores; the animal by the town's land, `shared::produce`) and yeast (until towns have bakers; `shared::yeast`, nearly always Common by `yeast::shop_quality` in `catch_up`), fruit and vegetables (potion shops some fruit: which ones, by the town's climate, is `shared::produce`, chosen by the server); herbalists and potion shops sell bottles. Brewing's tools: carpenters sell the Oil Press and casks (`shared::cask`, the small sizes far more often), herbalists and potion shops the Mortar and Pestle, the Retort, the Alembic, the Filter and the Pelican (Alchemy's apparatus), blacksmiths the Crucible, the Cauldron and the Pan, carpenters the Bowl and the Sieve (cooking's kitchen tools). Scroll shops sell recipe scrolls (`shared::recipe`, any real dish, rolled from the item's seed by `give_form_to`), as do inns and taverns (only those, so they are shops). Ranged weapons (ranged weapons plan PR 1, `shared::ranged`): fletchers bows (mostly), crossbows, throwing darts and boomerangs; weaponsmiths crossbows and throwing darts beside swords and boomerangs; carpenters throwing clubs, spear-throwers and blowguns; leatherworkers slings, bolas, lassos and throwing nets. Ammunition (PR 2): fletchers arrows, quivers, bolts and bolt cases; weaponsmiths bolts and the four spanning tools; leatherworkers sling shot, shot pouches and quivers; carpenters blowgun darts, clay pellets and spear-thrower darts; the server stocks ammunition by its bundle (`ranged::Ammo::bundle`: a sheaf of 24 arrows or bolts, 20 shot or darts, 4 spear-thrower darts) as one stack. Blunt weapons (blunt weapons plan PR 6, `shared::blunt`): blacksmiths hammers, a club, a staff and a flail, all tools (hammers, mallets, sledgehammers, pickaxes, splitting mauls, the crowbar, the shovel, the threshing flail); weaponsmiths maces, war hammers, flails, chain weapons and knuckledusters; carpenters clubs, staves and fighting sticks (no general stores yet); leatherworkers whips; the black market knuckledusters. Carpenters' Throwing Stick is the old `ThrowingClub` kind (the kylie, the valari). Millers sell only flour (which grain, by the town's climate, is `shared::produce`'s `flour_grain_for`).
- `give_stock_form(shop, item, new_id)`: a new stock item's form from its own seed, as `stock_request` asks (the server calls it): a blacksmith's blunt weapon is one of its family's work tools (`blunt::tool_names`, each as likely, made by `give_commission`), any other shop's blunt weapon is rolled again (up to 16 times) while it comes out a tool.
- `could_stock_herb(BuildingKind, herb key)`: whether a shop could have that herb in stock, so quests never send players to gather it (`shared::quest`); any herb for a shop selling herb items, as no shop chooses its herbs yet, and none sells them today.
- `bottled(BuildingKind)`: the liquids its bottles hold (herbalists and potion shops: Water, Cave Water, Moon Water and the four oils, never Salt Water or Rain Water; herbalists milk and honey too); `stock_request(shop, item kind, seed)`: the `RollRequest` a new stock item is given its form by, a bottle's liquid picked from its seed, a vessel one the shop makes (`vessel::vessel_for_shop`), anything else `NONE`.
- `Shop { kind, quality, trades, of_kind }`: `target`, `minimum` (80% of it), `tops_up`, `make_minutes(quality, kind_percent)`, `replaced_after`.
- `catch_up(seed, shop, stock qualities, last_made, last_visit, now) -> Restocked { keep, new, last_made }`.

## Depends on

- `shared::item` (the server suits fruit and vegetables with `shared::produce`), `shared::item_form` (`RollRequest`, `give_form_to`, `give_commission`), `shared::potion` (`LiquidKind`), `shared::blunt` (`tool_names`), `shared::rng`, `shared::site` (`BuildingKind`).

## Used by

- `server` (`sites`), client `talk`, `shared::quest` (`could_stock_herb`), `shared::trade` (`sells`, for what a shop normally sells).

## Notes

- Make time: the quality's base × the kind's `ItemDef::make_percent` × 150% to 50% by shop quality ÷ √(shops of the kind in town). While time is filled the kind isn't known, so it uses the average for what the shop sells.
- Quality odds are `Quality::odds` weighted up with shop quality and trades, stopping at Legendary: artifacts only come from a questline.
- One thing is made at a time. At its count, each one finished pushes one out, by `sell_weight` (Common 100 to Legendary 50), so selling keeps pace with making, rivals included, and stock stands still during a slow make.
- A roll is hashed from the minute making began, so what is part made stays the same however often a shop is looked at.
- Past `replaced_after` (90 days ÷ √rivals) old stock is gone and only that much time is run, so a long absence costs no more.
- Reopening after `TOP_UP_AFTER` (a game day) below `minimum` adds extras up to a random count between it and the target, using none of the shop's time.
- A miller has his own setting (owner, 2026-11-18; `MILLER_MOST` and `MILLER_SACKS_AT_*` in `shop.rs`): at most 10 sacks, made at 2 a game day for the worst miller to 3 for the best (not by rivals or the flour, which has no quality), and never topped up on reopening (`tops_up`). Players' sheaves milled for them, when paid trade exists, are apart from this (`docs/context/milling.md`).
- All numbers are first guesses. Design: `decisions.md`, 2026-11-02, item quality.
