# shared: coating

Poison coatings (ranged weapons plan PR 8, `docs/context/ranged-weapons.md`): a poison paste from Alchemy spread on what harms by an edge or a point, the poison it carries on an item for a few hits, and what it does in a wound. Not the hit itself (`combat`) nor laying effects on mobs (the server's `entities/wound.rs`).

## Files

- `crates/shared/src/coating.rs`: the module, re-exports.
- `coating/form.rs`: `Coating`, `WEAPON_HITS`, `AMMO_HITS`, `Item::coating`, `Item::spend_coating`, `Inventory::spend_coating`.
- `coating/coatable.rs`: `harming_split`, `coatable`, `pieces_a_coating`, `HANDFUL`, `hits_for`.
- `coating/coat.rs`: `CoatRefused`, `Coated`, `poison_of`, `Inventory::check_coat`, `Inventory::coat`.
- `coating/wound.rs`: `Wound`, `DRAIN_SECONDS`, `enters`, `wound`.
- `coating/venom.rs`: `Venom` (Bestiary plan PR 10): natural venom's kinds, `doses`, `quality`, `coating`.

## Public API

- `Coating { contents, quality, hits }` on `Item::coating` (saved, sent, compared when stacking, so coated and uncoated pieces never stack): the paste's harmful doses only (`potion::Contents`), the paste's quality, hits left. `Item::coating()` (a stack's top's), `Item::spend_coating()` (one hit used: the coating as it was, gone at 0), `Inventory::spend_coating(id)` for a carried item.
- What takes one (owner, 2026-11-30: "within reason"): `harming_split(item)` (a blade's split, ammunition's by its head, a thrown ranged weapon's `Launcher::thrown_split`; bows, slings and other launchers none) and `coatable` (some cut or stab). Bodkins, broadheads, fire heads, blowgun and spear-thrower darts, thrown darts and chakrams, every blade, blunt weapons whose split stabs or cuts (spikes, beaks, picks, lashes; `Split::of_blunt`, a blade's hits): yes. Sling shot, clay pellets, blunt heads, plain clubs and staves, boomerangs, bolas, nets, lassos: no.
- How much one paste covers: `pieces_a_coating` (ammunition a sheaf, `ranged::SHEAF` 24; any other stack a handful, `HANDFUL` 6; a weapon 1); a larger stack is refused (`CoatRefused::TooMany`: split it first). Hits (Claude's proposal): a blade `WEAPON_HITS` (3), anything else (ammunition, thrown darts) `AMMO_HITS` (1), the one it lands with.
- `poison_of(paste)`: a Paste's harmful doses and quality (`NotPaste`, `NotPoison`). `Inventory::check_coat(paste, target)` (both carried anywhere, worn or held too) and `coat(paste, target, new_id)`: one paste off its stack used up, every piece of the target's stack coated, an old coating replaced. `CoatRefused::words` is the player's line.
- `enters(damage, harm)`: a hit lets it in only if it harmed and wasn't blunt (`None`, a body struck whole, counts). `wound(coating, now)`: the effects in a wound, each its own `bonus::Source::Coated(Wound)`: `Draining` drains Health and Mana by drinking's 5 a step (`brewing::VITAL_PER_STEP`) over `DRAIN_SECONDS` (10), `Weakening` lowers attributes a point a step (`brewing::ATTRIBUTE_PER_STEP`) for as long as a potion of the paste's quality (`brewing::duration_ticks`); Darkvision's harmful doses do nothing.
- Natural venom (Bestiary plan PR 10, owner 2026-12-13: reuse the coating wound rules): `Venom` (`Formic`, a red giant ant's sting: Health -2, Strength -1, Agility -1, Common; `Spider` (PR 11), giant spiders' and driders' bites: Health -2, Agility -2, Perception -1, Uncommon; `Scorpion`, giant scorpions' and scorpion men's stings: Health -3, Strength -1, Toughness -1, Uncommon; `Centipede` (PR 12), giant centipedes' bites: Health -2, Agility -1, Toughness -1, Common; `Viper` (PR 13), vipers' bites: Health -3, Strength -1, Toughness -1, Uncommon; first guesses), `Venom::coating()` its fixed poison as a `Coating` (never used up). Which kinds' weapons carry which is `CreatureKind::venom(natural)`, asked through `combat::Natural::venom(kind)`. It gets in by `enters` and lies as `wound`, exactly as a coating: the server's `connections/combat/venom.rs` (mob on a player: on the sheet, a player's drain never to 0) and `entities/mob_blows.rs` (mob on a mob, `wound_mob`).

## Depends on

- `alchemy` (`Item::paste`), `brewing` (step sizes, durations), `combat` (`Split`, `DamageType`), `ranged` (`SHEAF`, `HeldLauncher`, `AmmoForm::split`), `item` (`Inventory`, `Item`, `Quality`; `find_mut`, `take_one`), `potion` (`Contents`), `bonus` (`Effect`, `Source::Coated`, `Stat::Drain`), `herb` (`Stat`), `vitals`.

## Used by

- `combat` (`Natural::venom`), `creature` (`CreatureKind::venom`), `trap` (`SetTrap::poison`: a coated trap's wound), `item` (`Item::coating`), `bonus` (`Source::Coated`), `combat` (`Wielded::item_of`, for the coated hand), server `connections/combat/coat.rs` (`ClientMessage::Coat`), `connections/combat/coated.rs` (a blow), `connections/combat/shoot/stop.rs` (a shot), `entities/wound.rs` and `entities/spells.rs` (on mobs); client `inventory` (`hold/coat.rs`, `hold_items/coat.rs`), `item_popup` (`coating.rs`), `effect_bar` (`Wound`'s icons and names).

## Notes

- A missed shot keeps its coating on the ground; one that hits a creature has its hit used whether or not the poison got in. An arrow drawn off a coated sheaf carries the coating (stacks split as clones).
- Coatings wound only mobs for now: no player fights players, and mobs' weapons aren't items yet (mobs with weapons, PR 9, may coat theirs later). Natural venom wounds players and mobs alike.
