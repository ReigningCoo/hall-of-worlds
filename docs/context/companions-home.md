# Companions' home plan

The follow-up to the companions plan (`companions.md`, all built): The Way Inn as where companions live and are managed, trading anything with hirelings, locked items, hirelings' own skills and spellbooks, spell scrolls, dropping items on companions, pets' packs, repairs and crafts done by hirelings. 13 PRs; PRs 1 to 10 built.

It changes one decision of the companions plan: knocking a hireling out is no longer the only way to take gear back (trade can, from PR 3; `decisions.md`, 2026-12-17).

What it builds on: `companions.md` (companions as owned mobs, kept at the inn by beds and baskets, trade with one's own hirelings, looting the knocked out), `shared/companion.md`, `shared/inn.md` (own rooms, `KeptSpots`), `server/server.md` (`companions/`, `entities/companion/`), `client/companions.md`, `client/trade.md`, `client/inventory.md`, `shared/durability.md`, `shared/spell.md`, `shared/recipe.md`.

## Owner's decisions (2026-12-17)

- **Hall and inn:** stepping into the Hall or the inn sends everyone with you to your room. This needs no bed and doesn't count as being kept there (no retainer wage). They rejoin you when you step out onto a planet. Anyone you Leave stays. Escortees still wait at the gate.
- **Trading at any time** (the trade window, within its 5 cells):
  - They carry anything you give them, and wear what you ask them to.
  - Anything they hold can be asked for. Giving raises morale by its worth (capped as now) and taking lowers it (as `gear_taken_fall`).
  - They refuse a taking that would cost them too much morale.
  - Knocked out, you can take anything, and morale never falls below 1 from it (as now).
- **Locked items:** anything you make a companion wear is locked, so they never swap it out for something better by themselves. The item FAB menu gets Lock / Unlock. On a player's own items, locked means it can't be traded.
- **Inn view:** at the inn, a companion opens a Character panel like your own: worn slots, pack, sheet, skills. Changing their items moves morale by the same rules. You can repair or replace their things there.
- **Auto-repair:** hirelings kept at the inn repair their own things with repair tools from your room chest or their pack. It runs on your playtime, even while you're elsewhere.
- **Skills:** hirelings get a real skill sheet, rolled from job and quality, saved, and practised by doing. Crafting, repairing and casting all use it, and their own spellbook replaces the rolled magic.
- **Dropping items on them** works as it does on yourself: eat food, drink potions, read recipe scrolls, learn spell scrolls.
- **Spell scrolls are items:** you write one from your spellbook with parchment, ink and the spell's Mana cost. Herbalists sell parchment, ink and some scrolls. Buying a scroll and giving it to a hireling is the main way they learn spells.
- **Asking them to work:** every craft can be run by a hireling, with what they carry or have in reach, at a bench or with tools they carry.
- **Pets:** a sheet, feeding by dropping food on them, and a small pack. Pets wear a collar or belt that holds a small pouch. Horses take a saddle and saddlebags, with far more room (horses need more work later).

## Claude's suggestions for "anything else missing?" (to confirm)

1. **Wages from the room chest:** kept hirelings take their retainer from coins in your room chest, so it isn't missed while you're away.
2. **Resting at the inn:** companions waiting or kept there heal to full and stop being shaken. Morale drifts back towards 60 while they're paid.
3. **Dismissing:** a dismissed hireling hands back the items you locked on them (they were yours to choose), and keeps the rest.
4. **Read-only sheet anywhere:** the Companions panel's Sheet button shows the inn view read-only away from the inn. Items still move only through trade there.
5. **The refusal threshold** (Claude's guess): they refuse a taking that would leave their morale under 30.

## PRs (each needs the one before unless said)

1. **The plan, and waiting at the inn** (built). Write the plan file and its CLAUDE.md row. Add a waiting state on `CompanionSave` beside `at_inn`: set on entering the Hall or inn, cleared on stepping onto a planet. Waiting companions stand in free cells of your room (`shared::inn`'s `keeping.rs`, `KeptSpots`), and the room counts them without beds. Kept companions rest there (suggestion 2). Server: `companions/inn.rs`, `room.rs`, the Hall and inn entries.
2. **Locked items** (built). Add `Item::locked` (serde default). Lock / Unlock goes in the item FAB menu. Trades refuse locked items (`shared::trade` refusal). Companions' looting never swaps out a locked worn item (`entities/desire`).
3. **Trading anything with hirelings** (built). The trade window shows their pack and worn items as a character's side. Offers go into their pack, and better unlocked gear still gets changed into. Asking for any item lowers morale, refused under the threshold. The knocked-out bag stays as it is. Server: `companions/gear.rs`, `trade/deal_settle.rs`, `entities/companion/gear.rs` (`hireling_wants` becomes "will carry"). Client: `trade`'s sides. Wages from the chest (suggestion 1) and the dismissal handback (suggestion 3) go here too.
4. **Hireling skill sheets** (built). Add `shared::companion`'s `skills.rs`: a sheet rolled from job and quality, saved on `CompanionSave`. Old saves roll one once. Companions practise through the same `skill` practice as players (blows, casts, crafts). The scorer and `Kit` read skills where they read attributes as stand-ins today.
5. **Hireling spellbooks** (built). Each hireling gets its own spellbook. Old saves get their rolled spells (`MobMagic::of_job`) written into it once, and casting by role reads from it (`entities/companion/magic.rs`). Gated by its Magic skills, as players are.
6. **Spell scrolls** (built). Add `ItemKind::SpellScroll` (a spell's design; stacks by design) and Ink as a liquid made in Alchemy from oak galls and water (or Ash and oil). Writing needs parchment, an ink bottle and the Mana cost, from the Grimoire's Scribe button. Reading a scroll teaches the spell to players too. Herbalists sell parchment, ink and a few scrolls. Item art, `item_popup` and wiki go here.
7. **Dropping items on companions** (built). Drop onto their picture down the left or in their panel, within reach: food is eaten (Well Fed on mob bonuses), potions drunk, recipe scrolls read into their own recipe book, spell scrolls learnt. Pets only eat.
8. **The inn's companion panel.** Click a waiting or kept companion, or use the Companions panel's button, to open a Character panel on them: Character, Inventory (worn slots and pack), Skills, Spells. You drag between your inventory, the room chest and theirs (new `CompanionAsk` moves, checked by `Inventory`). Anything you put on them is locked, and morale follows the trade rules. Away from the inn the panel is read-only (suggestion 4). Client: `inventory` panels made to take another owner. Server: `companions/` moves.
9. **Pet tack and packs** (built). Pet bodies get wear slots for a collar or belt with a pouch, and a saddle with saddlebags for horses. New items (`shared::tack`), made by Leatherwork and sold by Inns' stables. A pet's pack shows in its panel and trade.
10. **Auto-repair at the inn** (built). Kept and waiting hirelings repair what they hold, on their owner's playtime, by their skills (`durability`'s `choose_repair`, `plan_repair`, `apply_repair`). They use tools and materials from the room chest or their pack, and tools wear as usual.
11. **Hirelings at work: the pattern, with Repair and Cooking.** Each craft panel gets a "Worker" dropdown (you, or a hireling with you or at the inn). The order is checked against the hireling's pack, what lies in reach, a bench or the hearth, and its skills. It walks to the bench, works (activity animation), and practises. Repair also works on your items when you ask.
12. **Hirelings at work: the other crafts.** Alchemy, Woodwork, Smithing, Leatherwork, Tailoring, Jewellery, Glassblowing and Pottery on the same pattern. Independent of PR 13, so it may be split if large.
13. **The wiki page:** `docs/companions.md`, adding the inn, trading, locking, skills, scrolls, pets' packs and work.

## What PR 1 built

- `CompanionSave::waiting` (serde default): set by the server's `companions/waiting.rs` (`wait_or_rejoin`, each tick from `keep`) on everyone with a character but escortees while they are in the Hall or the inn, cleared anywhere else, when they are made again beside them. `Leave` clears it; `Call` sets it.
- Waiting companions stand on `shared::inn::waiting_spots` (free floor of the own rooms the character has, none by a door, spread out first; any room layout, as the Inn rooms task relays the rooms), placed by `companions/room.rs`, seen by their owner alone while upstairs. No bed, not counted as kept (full wage, not the retainer), not down the left, not along for morale, coin shares, Leading or training. `Owned::waiting`, and the Companions panel says "waiting in your room".
- Resting (suggestion 2, its first half): every kept or waiting companion in the room heals to full, gets up and stops being shaken (`ServerWorld::rest_companion`). Morale drifting towards 60 came with PR 3.

## What PR 2 built

- `Item::locked` (serde default false), `Item::holds_locked` (itself, inside or stacked on), `Item::set_locked` and `Inventory::set_locked` (a whole stack together, so a locked stack never joins an unlocked one: `looks_like` compares the flag) in `shared::item`'s `locked.rs`.
- `ClientMessage::LockItem { item, locked }` for something carried or worn, answered with `Inventory` (the server's `answer_items.rs`, taking no time).
- Lock / Unlock in the menu of choices on one's own carried or worn item (`client: inventory`'s `fab_lock.rs`, `fab_slot::LOCK`, the padlock icons), shown at once; the item popup's notes say it is locked (`item.ftl`'s `item-locked`). In `inventory` rather than `abilities`' `fab/item.rs`, as it is about carried things, beside Quick move.
- Trades: `trade::Refusal::Locked` (selling to a shop, offering to a character), `for_sale` and `for_trade` false for anything holding something locked, `follow_shares` dropping what is locked while in a trade, Quick move into a trade greyed "It is locked."
- Companions: `entities/desire/have.rs`'s `put_on` refuses a swap that would take off something locked, so neither looting nor gear given through trade ever changes it out.

## What PR 3 built

- Asking: with one's own hireling the trade window shows its pack and worn items (each with all in it) as stock and a Buying box, and `TradeAsk::Buy` / `Unbuy` ask for them (the server's `connections/trade/deal_hireling.rs`, `Dealing::asked` and `held` followed each tick; `shared::trade`'s `Side::ask`, `first_free_asked`, `still_held`; `Between::hireling`). Locked things can be asked for (unlocked on their way to the receive box); quest items can't.
- Giving: anything there is room for goes into its pack; what it changes into is locked on it (`entities/companion/gear_trade.rs`'s `give_companion`, `hireling_will_carry`); what came off, or had no room, comes back in the receive box. `Refusal::NotBetter` now means no room.
- Morale: given and taken worth settle together (`morale_rules::after_trade`, gift first); a taking leaving it under `TAKING_FLOOR` (30) is refused, `Refusal::TooUnhappy` (`may_take`, checked on asking and on completing). The server's `companions/gear.rs`: `may_trade`, `give_gear`, `take_asked`, `traded`.
- Wages: a kept hireling's retainer comes first from coins lying in the room chest (`shared::chest`'s `Stored::pay_coins`, the server's `companions/chest_pay.rs`); paid while kept or waiting, morale drifts `DRIFT_A_DAY` (10) towards 60 (`Morale::drift`).
- Dismissing: the hireling hands back what is locked on it, unlocked, into the receive box (`companions/dismiss.rs`, `connections::hand_to_receive_box`), keeping the rest.
- Still to confirm: the floor of 30 and the drift of 10 a day are Claude's guesses.

## What PR 4 built

- `shared::companion::skills`: `roll_skills(kind, job, quality, seed)` (the kind's starting skills; everyone's Dodging and Observation; the job's skills by `job_skills`, weapon types rather than single weapons, as a check counts each level; every sub-skill of one craft from `CRAFTS` at 10%; each scaled by quality, Poor 80% to Legendary 140%, and 85–115% by the seed), `take_in` (raised to at least the rolled magic's skills, so its spells still pass).
- Saved as `CompanionSave::skills`, rolled the first time the hireling is made (new hires and old saves alike) and kept (the server's `entities/companion/skills.rs`, `companions/keep.rs`).
- Used: blows, defence and wind-ups (`Mob::fighter`, `MobBlow::Landed::skills`), shots' aim and harm (`MobShot`, `MobFlight`), casting (`Mob::magic` casts with the sheet, `magic_percent` its Magic), and the kit's thinker (`Kit::with_skills`: Magic above Combat).
- Practised as a player's, one practice per skill every 5 seconds: its blows and its defending against mobs, its shots that meet someone, its casts' effects and wheres. Crafts' practice comes with PRs 10 to 12.
- `server.companion` lists each hireling's sheet. Nothing new on the client: PR 8 shows it.
- Claude's choices to confirm: pets and escortees have no sheet (pets fight by their race; escortees are never saved; pets may want one for tricks later); no rust on a hireling's sheet (it has no playtime of its own); no lower practice from fighting one kind often (no foes record); the jobs' numbers and the craft list are first guesses.

## What PR 5 built

- `CompanionSave::spellbook` (serde default) and `Tie::spellbook`: a player's `spell::Spellbook`, written the first time a hireling is made, new hires and old saves alike (`shared::grimoire::book_of` from the magic its job and id roll; empty when it rolls none), then its own (the server's `entities/companion/magic.rs`' `hireling_book`, `companions/keep.rs`). Pets and escortees have none.
- Casting by role reads it: `Mob::magic` builds the hireling's magic from the book by `MobMagic::from_book` with its own sheet, so only spells its Magic skills unlock, as a player's (`spell::check`), in the book's order. Its style stays the rolled one's (else its job's, else Generalist), so `entities/choice/cast/` weighs roles as before.
- Roles: a design the grimoire holds keeps the grimoire's roles; any other (a player's spell, from PR 6's scrolls) is read from what it does (`shared::grimoire::roles_of`, `design_roles`).
- `Kit::with_spells`: a hireling's kit, and so its default script and the Companions panel's greying, follows what its book lets it cast (`book_roles`, in `entities/companion/made.rs` and `companions/tell.rs`).
- `server.companion` lists each hireling's spells.
- Claude's choices to confirm: the roles read from a design (Poison and fear as Weaken, lifting curses as Dispel); the spellbook isn't changed by anything yet (scrolls teach it from PR 7).

## What PR 6 built

- `shared::spell_scroll`: `ItemKind::SpellScroll` holding a design (`SpellScrollForm`, 1 × 1, counted, no quality, stacking by design, named "Scroll of" and the automatic name), `Spellbook::learn` (for PR 7's hirelings too) and `learn_scroll`, scribing's rules (`Inventory::scroll_supplies`, `ScribeRefused`), the beginners' spells.
- Ink: `Liquid::Ink(scrolls left)`, made in Alchemy by grinding oak galls alone with water and extracting it in a Retort (`Product::Ink`); 10 scrolls a bottle; never poured.
- The server's `connections/scroll.rs`: `SpellbookAsk::Scribe` (20 g of Parchment, one scroll of Ink, the spell's Mana) and `SpellbookAsk::Learn` (a scroll carried or lying in reach, used up; kept if known).
- The client: Scribe on each Grimoire row, greyed with why; spell scrolls read by letting go on the clothes; the scroll's picture (blue ribbon and star), Ink's bottle, the popup's lines and the spell's tip.
- Herbalists sell Parchment, Ink and a scroll of a beginner's spell; Give Item rolls one too.
- Claude's choices to confirm: Ink from oak galls (rather than Ash and oil), 20 g a scroll, 10 scrolls a bottle, Ink at 12 coppers a litre, learning a scroll whose wheres aren't unlocked yet (casting still needs the Magic), the beginners' list (Heal, Light, Warding, Blessing, Haste, Levitate, Stoneskin).

## What PR 7 built

- `shared::companion`'s `fed.rs`: `given_use` (what a companion does with the top one of a stack: a pet eats only what it eats, `tame::eats`, never herbs; a hireling or escortee eats fruit, vegetables, dishes, fungi that aren't poisonous and its kind's food, and drinks potions; only a hireling reads recipe scrolls and learns spell scrolls, others `NotHireling`), `eaten_effects` (the player's food rules: fruit, vegetables, fungi, dishes' Well Fed; meat and eggs as raw meat heals), `GIVE_REACH` (2 cells). `CompanionAsk::Give { who, item }` and refusals `WontEat`, `TooFar`, `Unconscious`, `KnowsRecipe`, `KnowsSpell`, `SpellbookFull`, `CantCastYet`, `StillCooling`; protocol 267.
- The server's `companions/given.rs`: the item carried (not worn, no quest item), the companion within reach and awake, then eaten (a cut fruit's or vegetable's rest back), drunk (the bottle back empty), read into `CompanionSave::recipes` (new, serde default) or learnt into its spellbook (`spell::check` against its sheet, `Spellbook::learn`, its kit following, `Mob::learnt`); nothing moves on a refusal, told as a notice with the inventory put right.
- `entities/companion/fed.rs`: eaten effects laid with the mob's spells (`MobSpells::lay` replacing alike food as a player's), their healing added to `Mob::limits` (`fed_restore`), potions drunk by the mob's own cooldowns (`drink_given`).
- The client: let go of on one's own companion's entry down the left (`common::companions::TakesGiven`, `group`'s `entries.rs`), `inventory`'s `hold_items/given.rs` (`Target::Companion`), one taken at once; what it won't take snaps back with why under the clothes.
- Claude's choices to confirm: the 2-cell reach; pets never taking herbs; meat and eggs healing as raw meat; hirelings refusing poisonous fungi; escortees eating and drinking but not reading; only from what is carried (not the ground, not the Companions panel's rows; PR 8's panel may take drops); moving and being hurt not ending a companion's eating healing; learning gated by `spell::check` (a scroll it can't cast yet is refused, unlike a player's).

## What PR 8 built

- `shared::companion`'s `sheet.rs`: `CompanionSheet { who, creature, gender, quality, attributes, vitals: Option<SheetVitals>, gear, skills, spellbook, editable }` (attributes and vitals only while it is a mob, gear only for a hireling), `GearPlace` (`Carried(Option<GridSpot>)`, `Chest(cell)`, `Pack`, `Worn`), `GridSpot`. `CompanionAsk::Look`, `Unlook`, `Move { who, item, from, to }`; `CompanionNews::Sheet`; refusals `NotInRoom`, `TooUnhappy`, `NoRoomThere`, `CantWear`; protocol 268.
- The server's `companions/sheet.rs`: the panels open per client (`Companions::looking`), each told its sheet on opening and again whenever it changes (vitals at most once a second, `tell_sheets` from `keep_theirs`); `room_place` (one's own, awake, waiting or kept, a mob in the room while its owner is upstairs at the inn) decides `editable`. `companions/gear_move.rs`: `Move` for hirelings only: carried or from a chest or wardrobe in one's own room in reach into its pack or worn (worn locked on, what was in the way into its pack), back to what is carried (at the grid spot asked, else wherever it fits) or the chest, unlocked, and between its pack and body; morale by `after_trade` on the worth, a taking refused by `may_take` (`TooUnhappy`); quest items never; its gear saved through `take_gear_change`. `entities/companion/panel.rs`: `companion_view` (attributes, vitals, live gear), `change_companion_gear` (on a copy, set only on success).
- The client: `companions`' `sheet/`: the panel (Character with what it is, morale, Health and Mana, attributes; Inventory with Wearing and Pack as grids like a bench's, under stand-in ids `common::companions::TheirGear::{worn_id, pack_id}`; Skills, known skills indented with their values; Spells), opened by Character in the menu of choices on one's own companion (`fab_slot::SHEET`) or the Companions panel's Character button; the name heading takes PR 7's drops (`TakesGiven`); grids still away from the room (`StockCell::stays`). `inventory`'s `hold_items/theirs.rs` sends `Move` for drags between what is carried, a chest's grid and the two grids, whole things only. `skills_page` exports `known_rows`.
- Claude's choices to confirm: worn things shown as a Wearing grid, not the clothes table's slots by layer (a follow-up could make `inventory`'s clothes take another owner); no left click on a companion in the room to open it (the menu of choices' Character does); a pet's sheet without its pack until PR 9; only hirelings' things move (escortees' not); a chest's things moved only while the chest's panel is open beside it; no green landing shown for something from a chest held over their grid.

## What PR 9 built

- `shared::tack`: `Tack` (Collar, Belt, Saddle) for the new kinds `PetCollar`, `PackBelt` and `Saddle` (Containers, worn: a collar on the neck, a belt on the torso's skin, a saddle over it), `TackForm` (its piece and its leather: Leather, Buff Leather or Suede), sized by beast size (Small to Huge); its pack's grid and weight limits by piece and size (`PACK_LIMITS`, `pack_grid`, through `Item::container`), from a collar's 2 × 1 to a Huge saddle's 8 × 8 and 60 kg. Only beasts of Small size or larger wear it (never people, taurs or swimmers), a saddle only on `SADDLED` (horses, donkeys, mules, camels, llamas, reindeer, yaks); one piece at a time (`wear`'s `clash`). `Inventory::route_for` puts what is given into a worn piece's pack; `as_pet` takes a pet's own grid away once it is empty (owner: pets carry only in tack); `put_on_tack` puts one on whole, the old one coming back with its pack full.
- Leatherwork makes all three (`leatherwork::PRODUCTS`: buckled, a saddle moulded on the Last), Inns sell them beside their pets (`shop::sells`).
- The server: pets made with no grid of their own (`entities/companion/made.rs`); a pet's sheet carries its gear (`companions/sheet.rs`); `gear_move` moves a pet's things as a hireling's, without morale; trading with one's own pet (`deal_open::npc_in_reach`, `deal_hireling::held_by` by `own_carrier`, `deal_settle` to `to_own_hireling`): tack it can wear put on in place of the old piece (`gear_trade.rs`'s `pet_wears`, `tack_on_pet`), anything else into its pack, coins too, never a gift and never morale (`companions::own_pet`). New item kinds and `ItemForm::Tack`: protocol 269.
- The client: the panel's Pack grid shows what a pet's worn tack holds (`companions`' `sheet/read.rs`); own pets are listed in the trade window (`trade`'s `people.rs`, `Seen::own_pet`); tack is drawn on a beast's model over its trunk's rings (`item_art`'s `body/tack.rs`, `Look::Body::tack`), and its picture (`item_art`'s `tack.rs`, `Look::Tack`).
- Claude's choices to confirm: pack sizes and weight limits, tack's weights, which animals take a saddle, leathers rolled, the Inn selling one of each, a pet's coins carried rather than gifted, old pets keeping their own grid until it is emptied; riding and Carry left for later (owner).

## What PR 10 built

- `shared::companion::mending`: `next_mending` and `mend` (`Mended`): a hireling's worst thing that can be mended now, by `durability::plan_repair` and `apply_repair` with its own sheet, with tools and materials from its pack or borrowed from the room chest (`durability::helps_repair`: whetstones, smiths' hammers, small anvils, mail pliers, awls, chisels and drawknives, rings, thread, planks, each alone), the chest's things back worn or used up; never mending the chest's own things.
- The server's `companions/mending.rs`: every hireling kept or waiting at the inn and up, wherever its owner is, only while they play (`keep_theirs`), works its owner's playtime onto its next repair, looked at every 5 seconds and at most a minute counted at once; once a repair's time is worked, its gear changes (on its mob while it stands in the room, else in its save), the chest's borrowed things go back, and the sub-skill is practised (20, as a player's repair). An open Character panel is told the new condition by `tell_sheets`. `chest_pay.rs`' `with_own_chest` now reaches the room chest for wages and repairs alike.
- Claude's choices to confirm: escortees and pets never mend (pets' tack still wears); the inn has no Forge, so only carried tools (Grindstone and Anvil only as a whetstone and a Small Anvil); nothing is told when a repair is done but the panel's new condition; time worked on a repair is lost when the hireling leaves the inn or the owner logs out.
