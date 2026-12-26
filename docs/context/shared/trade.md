# shared: trade

The rules every trade goes by (trading plan PR 3, `docs/context/design/items.md`), shared so the client can say beforehand what the server will do: a shop's rates for a character, what it pays and asks, what is due, tips and haggling, and completing a shop trade all at once; trades between characters (PR 5): sides, offers, locking in, and the receive box. Not the trade window (client `trade`).

## Files

- `crates/shared/src/trade.rs`: the module list and re-exports; `REACH_CELLS` (5), `REACH` (units), `shop_in_reach(at, door)`. Tests in `trade/tests.rs`.
- `trade/rates.rs`: `Rates { buys, sells }` (percent of value), `Rates::for_shop(standing, trading)`, `BUYS_AT` 50, `SELLS_AT` 150, `MOST_STANDING` and `MOST_SKILL` (25 each), `standing_percent`, `skill_percent`, `KEEPS_PERCENT` (5), `Rates::BEST` (95 and 105).
- `trade/price.rs`: `shop_pays(value, rates, normally_sold)`, `shop_pays_for(item, rates, shop kind)`, `shop_asks(value, rates)`, `NOT_SOLD_PERCENT` (50), `normally_sold(shop kind, item kind)` (`shop::sells`).
- `trade/settle.rs`: `due(asks, pays)`, `haggle_room(due, trading)`, `judge(due, least, paying, trading)`, `Payment` (`Exact`, `Tip { copper, generous }`, `Haggled { copper }`), `HAGGLE_PERCENT`, `TIP_PERCENT`, `TRADE_PRACTICE`.
- `trade/share.rs` (owner, 2026-12-17): `Share { item, count }` (one item by its own id, even from inside a stack, never what is above it; or `count` of a counted stack; `one`, `whole`), `Inventory::member` (`find`, also inside stacks), `share_of` (as it would be handed over), `take_share`, `lift_share` (made a thing of its own where its stack lies), `follow_shares(shares, before, after)`. Tests in `trade/share_tests.rs`.
- `trade/follow.rs`: `ShopTrade::follow` and `Side::follow` (unlocking when changed), after what is carried changed.
- `trade/unchanged.rs`: `unchanged(then, now)`: whether something offered is still as it was shown: the same things, as many, holding the same (where in a bag doesn't matter); clocks, a lantern burning and wear under a whole percent aren't changes. Tests in `unchanged_tests.rs`.
- `trade/shop_trade.rs`: `ShopTrade { with, buying, selling, paying, bar }` (`new`, `cleared`, `buys(item)`, `has`, `totals`; `bar`: with the inn's folk, who buy only vessels with a deposit, for exactly it; `buying` as `Offer`s in the Buying box, `selling` as `Share`s), `Totals { asks, pays, due }` (`affordable`), `Refusal`, `for_sale(item)` (never anything locked or The Way Inn's own, or holding either).
- `trade/between.rs` (PR 5): `SIDE_CELLS` (8), `Offer { item, count, x, y, rotation }` (`share`; `count` 1 for anything not counted, and in the Buying box), `Side { offers, locked }` (`drop_inside`: what was put inside something else offered comes off; `has`, `offer`, `ask` and `first_free_asked` for what one's own hireling holds, `take_back`, `still_carried`, `still_held`, `hand_over`), `Between { with, mine, theirs, version, hireling }` (a trade as one side is told it; `hireling`: with one's own hireling, its things as stock asked for, companions' home plan PR 3), `for_trade(item)` (anything but quest items, locked items or what holds either; coins can; offering a locked one is `Refusal::Locked`). Tests in `trade/between_tests.rs`.
- `trade/buying.rs` (trading tweaks PR 2): the Buying box, `BUYING_COLUMNS` (8), `BUYING_ROWS` (4), `BoxPlace { x, y, rotation }`, `ShopTrade::buy(item, at, stock)`, `unbuy`, `buying_rows(stock)`. Tests in `trade/buying_tests.rs`.
- `trade/received.rs` (PR 5): `Place { item, to, x, y, rotation }` (where in the inventory a thing is taken out to), `Received { items }` (the receive box: `is_empty`, `take(place, carried)`, `take_all`), `TradingSetting` (`Allow`, `Ask` the default, `Never`).
- `trade/complete.rs`: `complete(...) -> Completed { inventory, received, pets, stock, sold, totals, paid, payment }` (`sold`: the ids in the stock of what was sold, a part of a counted stack's new).
- `trade/bar.rs` (tutorial plan PR 4): The Way Inn's bar, `BAR_SHOP` (it trades as a `Tavern`), `bar_menu(new_id)`: a full oak tankard of ale, a cup of cider and a cup of wine (Common, fermented with a Common yeast), new ids each time; about a silver each at a shop's rates (mostly the vessel's own worth). `deposit_of`: what a vessel bought there was alone, kept on it by `complete` (`Item::inn`), dropped when it is sold on to any shop. Tests in `trade/bar_tests.rs`.
- Coins carried and paid: `item/inventory/pay.rs` (`Inventory::coins_carried`, `coins_to_spend`, `pay_coins`, `receive_coins`, `PayRefused`; see `shared/item.md`).

## Public API

- `Rates::for_shop(Standing, trading %)`: 50% and 150% moved towards 100% by standing (Stranger 0 to Champion 25, evenly) and Trading (25 at 100%), added, never past `Rates::BEST`: a shop keeps at least 5% each way (owner).
- `shop_pays`, `shop_asks`: fine units (`shared::value`) from a stack's `value::total`; not normally sold pays half again less, after everything. `shop_pays_for` is what a trade pays by: a stack or a container, each thing in it by its own kind, never the bag's; resold at the normal price.
- `due(asks, pays)`: copper the player pays (negative: is paid), rounded up when paying and **down** when paid.
- `judge(due, least, paying, trading)`: what is paid and how: more than due a tip (`generous` past 5% of due), less a haggle allowed up to `haggle_room` (5% of due at 100% Trading, in step with the skill) and never below `least`, what would be due at `Rates::BEST` (so never past the items' own value, owner), else `Refusal::TooShort`.
- `ShopTrade::totals(stock, carried, rates, shop kind)`: worked out on a copy, refusing what has gone or isn't for sale (coins, quest items, anything holding either); something sold inside something sold is refused.
- `ShopTrade::buy(item, at, stock)`: into the Buying box (8 wide, `buying_rows` = 4 or down to its lowest thing): at a free place within the rows it has, or moved there if in it already; a place taken or outside while there is room elsewhere is `NoRoom`; with no place, or when it fits nowhere in the box as it is, the first free place below, growing it (turned a quarter if too wide). `AlreadyIn` if being sold, `NotStocked` if not the shop's.
- `complete(trade, stock, carried, (rates, kind), trading, limits, made_at, new_id)`: all or nothing, on copies: sold things into the stock, unlocked coins paid highest first with change, the shop's coins, then what is bought wherever it fits (`Inventory::give`), in the order bought, the rest in `Completed::received` for the receive box; pets bought (`ItemKind::Pet`) are never carried but listed in `Completed::pets` for the server to make companions (companions plan PR 7).
- `Refusal`: `Changed` (the server's: locking in to a version of the trade since changed), `NotStocked`, `NotCarried`, `NotForSale`, `AlreadyIn`, `TooShort`, `CantAfford`, `NoRoom`, `NotHere`, `Nothing` (nothing bought or sold and nothing given: a gift alone, a tip with nothing traded, completes), `NoRoomForPet` (the server's: a pet bought wouldn't fit with you or in a Pet Basket), `NotBetter` (the server's: one's own hireling has no room for what is offered, companions plan PR 13), `TooUnhappy` (the server's: taking that from one's own hireling would leave its morale under 30, companions' home plan PR 3), `Locked` (locked by its owner or holding something locked, companions' home plan PR 2), and for trades with characters `Never`, `Busy`, `Unclaimed` (the receive box isn't empty), `Denied`.
- `in_reach(a, b)`: two characters within `REACH`.
- Locking in (`TradeAsk::Lock { version }`) names `Between::version`, which moves on with any change to either side or to anything offered; both are then unlocked, so nobody is held to what they haven't seen. `Share::among(items)` is a share of things told of by the server.
- What is sold or offered is a `Share`, so it stays in the trade while the inventory is moved, stacked or sorted: `follow_shares` keeps each on its item (members keep their ids in a stack; a counted stack merged into a look-alike is followed there), cuts counts to what is carried, and drops what has gone or been locked. Priced and handed over alone (`share_of`, `take_share`).
- `Side::offer(offer, carried)`: carried, tradeable, not inside (or holding) something else offered, fitting in 8 × 8 beside the rest; moving one already there; any change unlocks the side (and the server then unlocks both). `Side::first_free(share, carried)`: the first place along the rows it would be offered at, turned a quarter if only so (the client's right-click, trading tweaks PR 3). `Side::hand_over(carried, new_id)`: all of it taken out of a copy of the inventory (`take_share`), or nothing.
- `Received::take` puts one thing where asked (`Inventory::add`); `take_all` gives everything that fits (`Inventory::give`), the rest staying.

## Depends on

- `shared::value` (`total`, `copper_shown`, `FINE_PER_COPPER`), `item` (inventory, coins), `quest` (`Standing`), `shop` (`sells`), `site` (`BuildingKind`), `spot`; for the bar `vessel`, `fermentation`, `fruit`, `vegetable`, `potion`, `material`.

## Used by

- `shared::protocol` (`TradeAsk`, `TradeNews`, `ClientMessage::SetTrading`), `server` (`connections/trade.rs` and its `deal_*.rs` and `bar.rs`, `sites` reach, `storage::TradeSave`).

## Notes

- Nothing moves until completed: what is bought stays in the shop's stock (where it lies in the Buying box), what is sold stays carried. Closing, walking out of reach, another level or disconnecting just forgets the trade.
- Rounding a shop's payment down (Claude's, against the owner's "rounded up"): otherwise a pinch of anything sells for a whole copper again and again.
- Tips, practice and standing are the server's (`connections/trade/settle.rs`): a tip up to 5% practises Trading, more unpractises it (`Skills::unpractise`); every 1,000 copper tipped is a point of standing (`quests::tipped`).
- All figures Claude's first guesses, to balance, but the owner's 50/150/25/25/5%.
