# shared: spell_scroll

Spell scrolls (companions' home plan PR 6): `ItemKind::SpellScroll`, holding one spell's design; scribing one from the spellbook with Parchment, Ink and the spell's Mana; learning one into a spellbook; the scrolls herbalists sell. Not the Ink itself (a `potion::Liquid`, made by `alchemy`) nor the server's handling (`connections/scroll.rs`).

## Files

- `crates/shared/src/spell_scroll.rs`: the module and its re-exports.
- `spell_scroll/form.rs`: `SpellScrollForm { spell }` (`ItemForm::SpellScroll`), its name ("Scroll of " and the automatic name, English), 1 × 1, `SCROLL_GRAMS` (20), `new_item`, `Item::spell_scroll`.
- `spell_scroll/learn.rs`: `ScrollRefused` (with `words`), `Spellbook::learn` (a design at the front under the automatic name; a where not unlocked yet allowed, anything else broken refused, known or full refused) and `learn_scroll`. PR 7 calls `learn` for a hireling.
- `spell_scroll/scribe.rs`: `PARCHMENT_GRAMS` (20), `INK_SCROLLS` (10 a bottle), `ScribeRefused` (with `words`), `Supplies`, `Item::is_scroll_parchment`, `Item::ink_left`, `Inventory::scroll_supplies` (the smallest Parchment, the emptiest Ink), `ink_after`.
- `spell_scroll/shop.rs`: `beginner_spells` (one effect on oneself: Heal, Light, Warding, Blessing, Haste, Levitate, Stoneskin), `rolled_scroll` (herbalists' stock and Give Item).

## Public API

- `SpellScrollForm`, `new_item`, `SCROLL_GRAMS`, `Item::spell_scroll`.
- `ScrollRefused`, `Spellbook::learn`, `Spellbook::learn_scroll`.
- `ScribeRefused`, `Supplies`, `PARCHMENT_GRAMS`, `INK_SCROLLS`, `ink_after`, `Inventory::scroll_supplies`, `Item::is_scroll_parchment`, `Item::ink_left`.
- `beginner_spells`, `rolled_scroll`.

## Depends on

- `spell` (designs, `check`, `Spellbook::put_first`, `auto_name`), `item`, `item_form`, `potion` (`Liquid::Ink`), `stock` (Parchment), `lang`, `rng`.

## Used by

- `item_form` (forms, Give Item), `shop` (herbalists), the server's `connections/scroll.rs` and `connections/alchemy.rs`, the client's `item_art`, `item_popup`, `inventory` (reading) and `abilities` (Scribe).

## Notes

- A scroll keeps no name of its own: stacks key on the design alone.
- Claude's choices to confirm: Ink from oak galls (not Ash and oil); 20 g of Parchment and a tenth of a bottle a scroll; learning ignores locked wheres (casting still needs Magic), scribing needs a spell the scribe can cast; the beginners' list.
